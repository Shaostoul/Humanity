//! EVERYBODY'S MOVEMENTS, BETWEEN ALL THE CORES (2027-01-01, docs/design/character-animation.md section 21).
//!
//! Until now `draw_people` moved one person after the other on the main thread: with a town out of doors 10 to 17 ms of every picture, nearly
//! half of it the hair of the sixteen people nearest. What moves one person asks for nobody else's movement, so here each is a piece of
//! work of their own (`humanity_core::cores::share`), and the picture waits only for the last.
//!
//! THREE STEPS (engine/animation.rs `draw_people`). One after the other, everybody is made ready: their own mesh, their clothes, their
//! shoes (`Ready`), which share the wardrobe and the room on the graphics card. Then `pose_everybody` moves them, each with their own
//! `Figure` and nothing else to write to. Then, in their order again, they are handed to the renderer from what that left (`Posed`).
//!
//! So the picture is the same with one core and with all: nothing here goes by who was done first, and whatever is counted or noted for the
//! whole frame is in `Posed` and added up afterwards.

use std::sync::Mutex;

use super::*;
use crate::engine::shared_clothes::{Dressed, Haired};
use crate::renderer::local_shadows;

/// What everybody's movement goes by this frame, the same for each and only read.
pub(super) struct Now<'n, 's, 'a, 'b> {
    pub lib: &'n CharacterLibrary,
    pub people: &'n [Person],
    pub tier: &'n [DrawTier],
    pub near_rank: &'n [usize],
    /// How many of the nearest get their feet wholly worked out.
    pub max_full: usize,
    pub dt: f32,
    pub clock: f32,
    pub reuse: bool,
    pub rides: &'n crate::engine::trams::Rides,
    pub home: &'n humanity_ship::home_frame::HomeFrame,
    pub ground: &'n WorldGround<'s, 'a, 'b>,
    pub me_in_render_space: bool,
    pub went: Vec3,
    pub feet_on: bool,
    pub simplified: bool,
    pub poses: &'n HashMap<FigureKey, humanity_animation::PoseDef>,
    pub ghost: &'n crate::engine::ghost::Ghosts,
    /// The clip somebody on Edit look's page is seen in.
    pub study: Option<&'static str>,
    /// Whether anybody may wait for their next movement; the sides of what the eye sees, None while something else looks as well (a mirror);
    /// and the tangent of half of what it sees from top to bottom.
    pub seldom: bool,
    pub sides: Option<[glam::Vec4; 6]>,
    pub half: f32,
    /// The eye, and which way it looks.
    pub cam: Vec3,
    pub looks: Vec3,
    pub alarm: bool,
    pub hour: f32,
    pub talks_with: Option<u64>,
    pub friends: &'n std::collections::HashSet<u32>,
    pub astral: bool,
    pub smile: Option<f32>,
    pub warp_on: bool,
    pub hand_ik_on: bool,
    pub rung2b_on: bool,
    pub seat_plant: bool,
    pub fp_head_hidden: bool,
    /// Whether the player's whole body is wanted beside the one without a head: for the shadows, and for a mirror.
    pub shadow_twin: bool,
    pub mirror_me: bool,
}

/// Somebody made ready: which body, in what shape, and what they wear.
pub(super) struct Ready {
    pub bi: usize,
    pub weights: Vec<(usize, f32)>,
    pub scale: f32,
    /// The look their own mesh has to have, where they get one.
    pub own_key: Option<u64>,
    /// What they wear on the shared body, as garments of the look; nothing where their own mesh wears it.
    pub worn: Vec<usize>,
    pub dressed: Option<std::sync::Arc<Dressed>>,
    pub haired: Option<((usize, Haired), (usize, usize))>,
    /// Their legs, ending in the soles of shoes out of the wardrobe.
    pub in_shoes: Option<humanity_animation::FootRig>,
    /// What they are in the middle of, as it stood at the last frame.
    pub gesture: Option<Gesture>,
}

impl Ready {
    /// Their own mesh, when it was built for the look they have now; with reuse on, also the last one built for them on this body while the
    /// next is made (a few frames), so a slider dragged on the character page never flickers to the shared body. With the reuse switch
    /// off every mesh drawn is this frame's.
    pub(super) fn mine<'f>(&self, own: &'f Option<OwnBody>, reuse: bool) -> Option<&'f OwnBody> {
        own.as_ref().filter(|o| self.own_key == Some(o.mesh.key) || (reuse && self.own_key.is_some() && o.body == self.bi))
    }

    /// The shape the graphics card adds: none for an own mesh, whose shape is in its points.
    pub(super) fn gpu_weights(&self, mine: bool) -> &[(usize, f32)] {
        if mine {
            &[]
        } else {
            &self.weights
        }
    }
}

/// How somebody stands this frame, for the renderer and for whoever counts.
#[derive(Default)]
pub(super) struct Posed {
    /// Where they stand, and where they are drawn: on their own plate of the ring's floor.
    pub world: Mat4,
    pub drawn: Mat4,
    pub origin: Vec3,
    pub rotation: Quat,
    /// Their joints, face, hair and loose cloth, as the graphics card takes them; and the player's with the head on.
    pub rows: Vec<[f32; 4]>,
    pub shadow_rows: Option<Vec<[f32; 4]>>,
    pub model: Vec<Mat4>,
    pub face: humanity_animation::face::Moves,
    pub head_at: Option<Vec3>,
    pub feet: humanity_animation::FeetReport,
    pub mode: FootMode,
    pub feet_over_budget: bool,
    /// What working out their feet wholly took, microseconds.
    pub full_us: Option<f32>,
    pub steps: Vec<crate::engine::marks::Step>,
    /// What they are doing with a thing, how far into it, and which hands hold on.
    pub act: Option<Track>,
    pub engage_w: f32,
    pub hands_on: [bool; 2],
    pub me_act: Option<(String, humanity_animation::Phase)>,
    pub my_eye: Option<Vec3>,
    /// Their palms, while they are posed for a photograph.
    pub palms: Option<[Vec3; 2]>,
    pub ghost: Option<(Option<[humanity_animation::ghost::ArmSeen; 2]>, Vec3)>,
}

/// Somebody's last movement, kept while they may wait for the next (`Now::waits`), and the mesh it was made for.
pub(super) struct Kept {
    mesh_of: (usize, Option<u64>),
    rows: Vec<[f32; 4]>,
    model: Vec<Mat4>,
    face: humanity_animation::face::Moves,
}

impl Now<'_, '_, '_, '_> {
    /// How long somebody drawn at `drawn` may wait for their next movement, seconds; 0 for whoever is moved in every frame.
    fn waits(&self, p: &Person, drawn: &Mat4) -> f32 {
        if !self.seldom || p.first_person || matches!(p.key, FigureKey::Me | FigureKey::Showroom | FigureKey::Ghost | FigureKey::Posed(_)) {
            return 0.0;
        }
        let middle = drawn.transform_point3(Vec3::from(local_shadows::BODY_CENTRE));
        let seen = self.sides.as_ref().is_none_or(|sides| local_shadows::sphere_in(sides, middle, local_shadows::BODY_RADIUS_M));
        let tall = 1.75 * p.height / (2.0 * self.half * middle.distance(self.cam).max(0.1));
        // (Each a little longer or shorter than the next, so that a crowd does not move in the same frame.)
        self.lib.characters.tiers.waits(tall, seen) * (0.8 + 0.4 * stagger(p.key))
    }
}

/// Where somebody stands: their place and turn, and where they are DRAWN, on their own plate of the ring's floor, which leans to the eye's.
/// The body near you is put there with the scene list; the palette's place, which their hair, everybody further off and every twin go by,
/// is put there here.
fn stand(now: &Now<'_, '_, '_, '_>, p: &Person, lift: f32, scale: f32) -> (Mat4, Mat4, Vec3, Quat) {
    let rotation = body_rotation(p.up, p.facing);
    // (Under the homes, a little farther round the ring near a joint of its floor, as the eye: `Floor::over_a_joint`.)
    let over = if p.act.is_some() || now.me_in_render_space { 0.0 } else { now.home.on.map_or(0.0, |(floor, _)| floor.over_a_joint(p.feet.as_dvec3())) };
    let origin = p.feet + p.up * (lift * scale) + Vec3::Z * over as f32;
    let world = Mat4::from_scale_rotation_translation(Vec3::splat(scale), rotation, origin);
    let mine = now.me_in_render_space && matches!(p.key, FigureKey::Me | FigureKey::Posed(_));
    let drawn = if mine { world } else { crate::engine::frame_floor::person(now.home, origin, rotation, scale) };
    (world, drawn, origin, rotation)
}

/// Room to work in, a core's own. Everything in it is written before it is read, so nothing is carried from one person to the next.
#[derive(Default)]
struct Scratch {
    pose: Pose,
    pose2: Pose,
    scratch: Pose,
    model: Vec<Mat4>,
    rows: Vec<[f32; 4]>,
}

thread_local! {
    static SCRATCH: std::cell::RefCell<Scratch> = Default::default();
}

/// Move everybody, each a piece of work of their own, between `hands` cores. `figures` stand in the people's order; the answer does too.
pub(super) fn pose_everybody(now: &Now<'_, '_, '_, '_>, ready: &[Ready], figures: Vec<Figure>, hands: usize) -> Vec<(Figure, Posed)> {
    let _cost = humanity_core::frame_costs::stage("cpu.people_moved");
    let places: Vec<Mutex<Option<(Figure, Posed)>>> = figures.into_iter().map(|f| Mutex::new(Some((f, Posed::default())))).collect();
    humanity_core::cores::share(places.len(), hands, &|i| {
        let mut place = places[i].lock().unwrap_or_else(|e| e.into_inner());
        if let Some((fig, out)) = place.as_mut() {
            SCRATCH.with(|s| pose_one(now, i, &ready[i], fig, &mut s.borrow_mut(), out));
        }
    });
    places.into_iter().filter_map(|p| p.into_inner().unwrap_or_else(|e| e.into_inner())).collect()
}

/// Move one person: the walk, what they do, their feet on the ground, their hands on things, their face, hair and loose cloth.
fn pose_one(now: &Now<'_, '_, '_, '_>, i: usize, ready: &Ready, fig: &mut Figure, s: &mut Scratch, out: &mut Posed) {
    let Now { lib, people, tier, reuse, ground, .. } = *now;
    let (p, bi, weights, scale) = (&people[i], ready.bi, &ready.weights, ready.scale);
    let body = &lib.bodies[bi];
    let Figure { own, animator, motion, lean, shape, hair, cloth, feet, feels, air_s, track, look, seat_drop, struck, owed_s, owed_took, kept, .. } = fig;
    let mine = ready.mine(own, reuse);
    // The person's own skeleton and legs: from their own mesh, else reshaped for their shape, else the body's as made.
    let (skel, rig) = match (mine, shape.as_ref()) {
        (Some(o), _) => (&o.mesh.skeleton, o.mesh.feet.as_ref()),
        (None, Some((_, _, s, r))) => (s, ready.in_shoes.as_ref().or(r.as_ref())),
        (None, None) => (&body.skeleton, ready.in_shoes.as_ref().or(body.feet.as_ref())),
    };
    // A shoe's sole stands the person this much higher (their own mesh's lift, or the shared shoes', model metres).
    let lift = mine.map_or(ready.dressed.as_ref().map_or(0.0, |d| d.lift), |o| o.mesh.lift);
    let gpu_weights = ready.gpu_weights(mine.is_some());
    let (world, drawn, origin, rotation) = stand(now, p, lift, scale);
    let went = if now.me_in_render_space && matches!(p.key, FigureKey::Me | FigureKey::Posed(_)) { now.went } else { Vec3::ZERO };
    // How far what they stand on went: that ground, or the floor of the tram they are in. Their feet, hair and loose cloth go along.
    *owed_s += now.dt;
    *owed_took += now.rides.took(p.feet) + went;
    // WHO IS FAR OFF OR OUT OF THE PICTURE MOVES LESS OFTEN (`Tiers::waits`): they go on with their body in the same movement, and the next
    // one makes up for the whole time since the last.
    let waits = now.waits(p, &drawn);
    let mesh_of = (bi, mine.map(|o| o.mesh.key));
    // reuse: site: the movement of somebody far off or out of the picture, for a tenth of a second or so; with reuse off everybody moves in every frame.
    if let Some(k) = kept.as_ref().filter(|k| reuse && k.mesh_of == mesh_of && *owed_s < waits) {
        out.rows.clone_from(&k.rows);
        out.model.clone_from(&k.model);
        (out.world, out.drawn, out.origin, out.rotation, out.face) = (world, drawn, origin, rotation, k.face);
        out.head_at = body.hands.as_ref().and_then(|h| h.head).map(|j| drawn.transform_point3(k.model[j].w_axis.truncate()));
        return;
    }
    let (dt, took) = (std::mem::take(owed_s), std::mem::take(owed_took));
    *air_s = if p.airborne { *air_s + dt } else { 0.0 };
    let input = own_motion(motion, feet, p, took, dt, &lib.graph);
    // The graph and its stride warping read speed in the body's own size: a body scaled or
    // reshaped longer in the leg covers more ground a stride, so its clips (whose speeds are for
    // the unshaped body) play slower for the same speed and the feet keep still. Crouching and
    // time off the ground are its stance (rung 2a).
    let stride = stride_scale(skel, &body.skeleton, &lib.humanoid, scale);
    let input = humanity_animation::LocomotionInput {
        speed: input.speed / stride,
        side: input.side / stride,
        crouch: if p.crouch { 1.0 } else { 0.0 },
        airborne: *air_s,
        ..input
    };
    // (On Edit look's page they walk or sit on the spot where somebody wants to see that: as the clip has it, turned or not, and no foot is
    // held to the floor, which would hold the legs.)
    let study = (p.key == FigureKey::Showroom).then_some(now.study).flatten().and_then(|c| Some((body.clips.index(c)?, 0.4)));
    let input = if study.is_some() { Default::default() } else { input };
    if let Some((clip, over_s)) = study.or_else(|| stands(lib, &body.clips, p, people, now.clock, ready.gesture.map(|g| g.t))) {
        animator.stand_as(clip, over_s);
    }
    animator.update(&lib.graph, &body.clips, skel, &lib.humanoid, &input, dt, &mut s.pose);
    // INTERACTIONS (rung 2b, humanity_animation::interact, engine::interact): the figure's track
    // follows the person's act; its phase's clip or target pose is blended in from the walk, the
    // hips warped onto THIS seat (motion warping, from the enter clip's contact frame), and the
    // hands and feet put on their contacts below, after the feet.
    // An anchor index from a library read before this one is not this library's (a hot reload).
    if track.is_some_and(|t| t.anchor >= lib.anchors.anchors.len()) {
        *track = None;
    }
    let act_in = p.act.filter(|a| a.anchor < lib.anchors.anchors.len());
    update_track(track, act_in.as_ref(), lib, &body.clips, dt);
    let hand_rig = body.hands.as_ref();
    let mut engage_w = 0.0_f32;
    let mut act_contacts: Option<[f32; 2]> = None;
    let act = track.and_then(|tr| hand_rig.map(|h| (tr, h)));
    if let Some((tr, h)) = act {
        let def = &lib.anchors.anchors[tr.anchor];
        let idle = body.clips.index(humanity_animation::standing::STAND);
        let contact_s = humanity_animation::interact::contact_time(def, &body.clips, skel, h.hips);
        let release_s = humanity_animation::interact::release_time(def, &body.clips, skel, h.hips);
        // THE SEAT'S DROP: how far under the hips joint this person's seat flesh (trousers on)
        // stands in the anchor's own pose, measured on the mesh they are drawn with, so the warp
        // rests the flesh, not the joint, on the seat. Measured when the anchor or their mesh
        // changes, and every frame with the reuse switch off.
        let hips_c = def.contact(humanity_animation::interact::ContactPart::Hips);
        let mesh_key = mine.map_or_else(|| weights_key(bi, weights), |o| o.mesh.key);
        let drop = match (*seat_drop, hips_c) {
            (_, None) => 0.0,
            (Some((a, k, d)), Some(_)) if reuse && a == tr.anchor && k == mesh_key => d,
            (_, Some(_)) => {
                let probe = humanity_animation::Engagement { def, phase: humanity_animation::Phase::Hold, t: 0.0, hips_target: Some(Vec3::new(0.0, 1.0, 0.0)), warp: false, contact_s, release_s };
                humanity_animation::interact::pose(&probe, &body.clips, skel, &lib.humanoid, h, idle, &s.pose, &mut s.pose2, &mut s.scratch);
                pose::model_matrices(skel, &s.pose2, &mut s.model);
                s.rows.clear();
                pose::palette_rows(skel, &s.model, &mut s.rows);
                let hips_at = s.model[h.hips].w_axis.truncate();
                let (model, seat) = mine.map_or((&body.model, &body.seat_vertices), |o| (&o.mesh.model, &o.mesh.seat_vertices));
                let forward = (def.kind == humanity_animation::AnchorKind::Sit).then_some(Vec3::Z);
                let d = crate::engine::anchor_probe::seat_drop(model, seat, gpu_weights, &s.rows, hips_at, forward).unwrap_or(humanity_animation::interact::default_back_drop());
                *seat_drop = Some((tr.anchor, mesh_key, d));
                d
            }
        };
        // Where the hips joint goes (model space, the person standing at the anchor's root): over
        // the seat's contact by the drop. Model space stands on the shoes' soles (`lift`), so the
        // seat's height over the floor is that much less in it.
        let hips_target = hips_c.map(|c| {
            let local = def.in_person_frame(c.at) / scale;
            Vec3::new(local.x, local.y - lift + drop, local.z)
        });
        let e = humanity_animation::Engagement { def, phase: tr.phase, t: tr.t, hips_target, warp: now.warp_on, contact_s, release_s };
        let w = humanity_animation::interact::pose(&e, &body.clips, skel, &lib.humanoid, h, idle, &s.pose, &mut s.pose2, &mut s.scratch);
        std::mem::swap(&mut s.pose, &mut s.pose2);
        engage_w = w.engage;
        // The feet's contacts: the phase clip's labels, blended in with the pose.
        if let Some(ci) = def.phase(tr.phase).clip.as_deref().and_then(|c| body.clips.index(c)) {
            let c = body.clips.get(ci).contacts_at(tr.t);
            let a = animator.contacts();
            act_contacts = Some([a[0] + (c[0] - a[0]) * engage_w, a[1] + (c[1] - a[1]) * engage_w]);
        }
        if p.key == FigureKey::Me {
            out.me_act = Some((def.id.clone(), tr.phase));
        }
    }
    // A GESTURE (how a hit feels, 2026-12-23): a punch, a swing or being hit, over the rest. In first
    // person only the arms, because the head carries the view; being hit is then the picture's shift.
    // Hands that are on something stay on it.
    if let Some(g) = ready.gesture {
        let t = g.t + dt;
        let part = if p.first_person { humanity_animation::gesture::Part::Arms } else { humanity_animation::gesture::Part::Upper };
        let free = engage_w <= 0.0 && !(p.first_person && g.id == "struck");
        if let Some((now, clip)) = lib.gestures.at(g.id, g.nth, t, g.lands_in_s).filter(|_| free).and_then(|n| Some((n, body.clips.index(n.clip)?))) {
            body.clips.get(clip).sample(skel, now.at_s, &mut s.pose2);
            humanity_animation::gesture::lay_over(part, skel, &lib.humanoid, &s.pose2, now.weight, &mut s.pose);
        }
    }
    // It leans into gathering speed and against a stop. (Not in first person: the head carries the view.)
    lean.step(&lib.graph.lean, &input, dt);
    if !p.first_person {
        lean.lay(&lib.graph.lean, skel, &lib.humanoid, 1.0 - engage_w, &mut s.pose);
    }
    // POSED FOR A PHOTOGRAPH (engine/photo_people.rs): that pose, and nothing they were doing.
    let posed = now.poses.get(&p.key).filter(|_| hand_rig.is_some());
    if let (Some(def), Some(hands)) = (posed, hand_rig) {
        let mesh_key = mine.map_or_else(|| weights_key(bi, weights), |o| o.mesh.key);
        // reuse: site: it is struck again when the pose, the person or their clothes change; with reuse off, every frame.
        match struck.as_ref().filter(|(d, k, _)| reuse && d == def && *k == mesh_key) {
            Some((_, _, still)) => s.pose.clone_from(still),
            None => {
                let who = humanity_animation::poses::Figure { skel, humanoid: &lib.humanoid, hands, feet: rig, clips: &body.clips, grips: &lib.grips, scale, lift };
                let (model, seat) = mine.map_or((&body.model, &body.seat_vertices), |o| (&o.mesh.model, &o.mesh.seat_vertices));
                crate::engine::photo_people::strike(def, &who, model, seat, gpu_weights, &mut s.rows, &mut s.pose, &mut s.model);
                *struck = Some((def.clone(), mesh_key, s.pose.clone()));
            }
        }
    }
    // ONE'S GHOST (engine/ghost.rs): its arms from its own eyes, the whole of it from outside.
    let ghost = match (p.key, lib.ghost.as_ref(), hand_rig) {
        (FigureKey::Ghost, Some(def), Some(hands)) => {
            let who = humanity_animation::poses::Figure { skel, humanoid: &lib.humanoid, hands, feet: rig, clips: &body.clips, grips: &lib.grips, scale, lift };
            Some(crate::engine::ghost::pose(now.ghost, def, &who, &mut s.pose, &mut s.model))
        }
        _ => None,
    };
    pose::model_matrices(skel, &s.pose, &mut s.model);
    let act_kind = act.map(|(tr, _)| lib.anchors.anchors[tr.anchor].kind);
    // FEET ON THE WORLD (rung 2a, humanity_animation::feet): the near bodies in the realistic
    // animation mode get the full solve (leg IK, the foot turned to the slope about its toe,
    // foot locking, stair footsteps), every other body the pelvis offset alone.
    let mode = match rig {
        Some(_) if posed.is_some() || ghost.is_some() || study.is_some() => FootMode::Off,
        // Lying, or on a ladder (rung 2b): no ground under the feet; the climb's own limbs put
        // them on its rungs.
        Some(_) if matches!(act_kind, Some(humanity_animation::AnchorKind::Lie | humanity_animation::AnchorKind::Climb)) && engage_w > 0.0 => FootMode::Off,
        Some(_) if now.feet_on && ground.is_some() => {
            if !now.simplified && tier[i] == DrawTier::Near && now.near_rank[i] < now.max_full {
                FootMode::Full
            } else {
                out.feet_over_budget = !now.simplified && tier[i] == DrawTier::Near;
                FootMode::Pelvis
            }
        }
        _ => FootMode::Off,
    };
    let person_ground = PersonGround { world: ground, reference: p.feet.y };
    let feet_report = match rig {
        Some(rig) => {
            // Seated (rung 2b), the hips are the seat's: the pelvis is not moved for the feet.
            let pelvis_fixed = act_kind == Some(humanity_animation::AnchorKind::Sit) && engage_w > 0.0;
            let frame = humanity_animation::FootFrame { world, contacts: act_contacts.unwrap_or_else(|| animator.contacts()), airborne: p.airborne, dt, pelvis_fixed, seat_plant: now.seat_plant };
            let t0 = (mode == FootMode::Full).then(std::time::Instant::now);
            let r = feet.place(rig, skel, &lib.humanoid, &mut s.pose, &mut s.model, &frame, &person_ground, mode, &lib.characters.feet);
            if let Some(t0) = t0 {
                out.full_us = Some(t0.elapsed().as_secs_f32() * 1.0e6);
            }
            r
        }
        None => humanity_animation::FeetReport::default(),
    };
    // Every step by the stride, while they go by one; else a foot that came to rest.
    let strides = animator.steps().filter(|_| act_contacts.is_none() && !p.airborne && mode == FootMode::Full);
    for (f, foot) in feet_report.feet.iter().enumerate().filter(|(f, foot)| strides.map_or(foot.landed, |s| s[*f] && foot.ground.is_some())) {
        // On the ground under the foot; on a floor someone built over it, on that floor.
        let ground = |at| humanity_animation::Ground::ground(&person_ground, at);
        let over = ground(p.feet).map_or(0.0, |g| (p.feet - g.point).dot(p.up));
        let floor = (foot.sole + p.up * (p.feet - foot.sole).dot(p.up), p.up);
        let (at, up) = ground(foot.sole).filter(|_| over < crate::engine::marks::ON_THE_GROUND_M).map_or(floor, |g| (g.point, g.normal));
        out.steps.push(crate::engine::marks::Step { who: p.key, left: f == 0, at, up, ahead: foot.ahead, over_ground_m: over });
    }
    // HANDS AND FEET ON THEIR CONTACTS (rung 2b): the ladder's rungs, a workbench's surface, a
    // door's handle, by two-bone arm (and, on the ladder, leg) IK with the grips' fingers.
    let to_model = world.inverse();
    let mut climb_hands_on: [bool; 2] = [false; 2];
    // The targets are worked out with the IK off too (the red twin), so the probe still knows
    // which hands the climb has on a rung and measures them where they hang.
    if let Some((tr, h)) = act {
        let def = &lib.anchors.anchors[tr.anchor];
        let reach = humanity_animation::interact::climb_reach(h, &s.model);
        let limbs = contact_limbs(lib, def, tr.placed.as_ref(), &to_model, p, scale, rig, Some(h), reach, &mut climb_hands_on);
        if let (Some(mut limbs), true) = (limbs, now.hand_ik_on) {
            limbs.weight *= engage_w;
            humanity_animation::interact::apply_limbs(h, rig, skel, &lib.humanoid, &lib.grips, &mut s.pose, &mut s.model, &limbs);
        }
    }
    // WHAT THEY HOLD (rung 2b): each held thing's grip on its hand's fingers; a thing that takes both
    // hands puts both on its shaft, carried in front (the prop itself is not drawn yet).
    if let (None, Some(h), true) = (act, hand_rig, p.held.iter().any(Option::is_some)) {
        match p.second_hand {
            Some(second) if now.hand_ik_on => {
                let limbs = humanity_animation::interact::two_handed_limbs(h, &s.model, p.held[1], second);
                humanity_animation::interact::apply_limbs(h, rig, skel, &lib.humanoid, &lib.grips, &mut s.pose, &mut s.model, &limbs);
            }
            _ => {
                for side in 0..2 {
                    if let Some(g) = p.held[side].and_then(|g| lib.grips.grips.get(g)) {
                        humanity_animation::interact::apply_grip(&h.arms[side], skel, &mut s.pose, g, 1.0);
                    }
                }
                pose::model_matrices(skel, &s.pose, &mut s.model);
            }
        }
    }
    // LOOK-AT (rung 2b): the head, then the eyes, toward what they look at, at a person's turn rate
    // within the head's limits (near bodies and the player).
    if let (Some(h), true) = (hand_rig, now.rung2b_on && (tier[i] == DrawTier::Near || p.key == FigureKey::Me)) {
        let target = p.look.map(|w| to_model.transform_point3(w));
        // A photograph waits for nobody to turn their head.
        let dt = if posed.is_some() || ghost.is_some() { POSED_LOOK_S } else { dt };
        humanity_animation::interact::look_at(h, skel, &mut s.pose, &mut s.model, look, target, 1.0, dt);
    }
    // A FACE THAT LIVES (2026-12-25, humanity_animation::face): the lids blink and go with the eyes, the eyes look
    // about and now and then meet those of whoever looks at this screen. A near person's own mesh has the joints for it.
    let face = mine.and_then(|o| o.mesh.face.as_ref());
    let mut face_now = humanity_animation::face::Moves::default();
    if let (Some(h), Some(_), true) = (hand_rig, face, now.rung2b_on && (tier[i] == DrawTier::Near || p.key == FigureKey::Me)) {
        use humanity_animation::face::{About, Feeling, Met};
        let (def, who) = (&lib.characters.face, figure_seed(p.key));
        let mood = def.mood(who, now.clock, About { alarm: now.alarm, works: act_kind == Some(humanity_animation::AnchorKind::Station), hour: now.hour });
        if let (Some(mood), true) = (mood, posed.is_some()) {
            // For a photograph they look content, as they do; every third smiles wholly.
            Feeling::still(mood, who, if who % 3 == 0 { 1.0 } else { 0.35 }).shows(def, who, &mut face_now);
        }
        if posed.is_none() {
            let turn = |j: usize| (s.model[j].to_scale_rotation_translation().1 * skel.rest_world_rotation(j).inverse()).normalize();
            // You do not meet your own eye; nor does whoever is looking at something.
            let mut met = Met::Nobody;
            let viewer = match (h.head, h.eyes) {
                (Some(head), [Some(l), Some(r)]) if p.key != FigureKey::Me && p.look.is_none() => {
                    let between = (s.model[l].w_axis + s.model[r].w_axis).truncate() * 0.5;
                    let seen = |at: Vec3| turn(head).inverse() * (to_model.transform_point3(at) - between) * scale;
                    // Whoever looks at this screen, if they stand before them; else somebody near who does.
                    let before = |v: &Vec3| v.length() < def.meets_m && v.normalize_or_zero().z > def.meets_deg.to_radians().cos();
                    let you = seen(now.cam);
                    let beside = || {
                        (people.iter().enumerate())
                            .filter(|(j, o)| *j != i && tier[*j] == DrawTier::Near && !matches!(o.key, FigureKey::Me | FigureKey::Ghost | FigureKey::Showroom) && (o.feet - p.feet).length_squared() < 6.0)
                            .map(|(_, o)| seen(o.feet + o.up * (1.6 * o.height)))
                            .filter(before)
                            .min_by(|a, b| a.length().total_cmp(&b.length()))
                    };
                    let friend = matches!(p.key, FigureKey::Player(id) if now.friends.contains(&id)) || matches!(p.key, FigureKey::Crew(id) if now.talks_with == Some(id));
                    let looked_at = now.looks.dot((p.feet + p.up * (1.6 * p.height) - now.cam).normalize_or_zero()) > 0.98;
                    if before(&you) {
                        met = if friend { Met::Friend } else if looked_at || you.length() < 2.5 { Met::Seen } else { Met::Nobody };
                        Some(you)
                    } else {
                        let other = beside();
                        met = if other.is_some() { Met::Seen } else { Met::Nobody };
                        other.or(Some(you))
                    }
                }
                _ => None,
            };
            if let Some(mood) = mood {
                feels.step(&def.warms, mood, who, met, dt);
                // (The showcase's smile: so far into a whole smile, and no other.)
                if let Some(much) = now.smile {
                    *feels = Feeling::still(mood, who, much);
                }
            }
            face_now = humanity_animation::face::moves(def, who, now.clock.rem_euclid(4096.0), viewer, mood, feels);
            if p.look.is_some() {
                face_now.gaze = face_now.gaze.map(|g| g * 0.3);
            }
            // Asleep; or out of their body, which waits with its eyes shut.
            if act_kind == Some(humanity_animation::AnchorKind::Lie) {
                face_now.shut = face_now.shut.max(engage_w);
            }
            if p.key == FigureKey::Me && now.astral {
                face_now.shut = 1.0;
            }
        }
        face_now.gaze = humanity_animation::face::turn_eyes(h, skel, &mut s.pose, &mut s.model, face_now.gaze);
    }
    // Their face's joints, after the body's, on the head as it is in `model`.
    let with_face = |model: &[Mat4], rows: &mut Vec<[f32; 4]>| {
        if let Some(f) = face {
            f.rows(&(model[f.head()] * skel.inverse_bind[f.head()]), &face_now, &lib.characters.face, rows);
        }
    };
    // And their hair's after those, moved on by this frame.
    let hair_rig = mine.and_then(|o| o.mesh.hair.as_ref().map(|rig| (rig, o.mesh.key)));
    let skins = |model: &[Mat4]| -> Vec<Mat4> { model.iter().zip(&skel.inverse_bind).map(|(m, b)| *m * *b).collect() };
    let moves = mine.is_some_and(|o| o.mesh.hair.is_some() || o.mesh.cloth.is_some());
    let skins_now = if moves { skins(&s.model) } else { Vec::new() };
    // (As far off as they look through the lens, by the plain view's half angle of 32.5 degrees.)
    let off_m = drawn.transform_point3(Vec3::from(local_shadows::BODY_CENTRE)).distance(now.cam) * now.half / 0.637;
    let hair_frame = hair_rig.map(|(rig, key)| {
        let frame = humanity_animation::hair_moves::HairFrame { key, world, by: rig.joints.map(|j| skins_now[j]), skins: &skins_now, wind: Vec3::ZERO, dt, off_m };
        if let Some(look) = lib.look.as_ref() {
            hair.carried(took);
            hair.step(rig, &look.hair.moves, &frame);
        }
        frame
    });
    let hair_state = &*hair;
    let with_hair = |rows: &mut Vec<[f32; 4]>| {
        if let (Some((rig, _)), Some(frame)) = (hair_rig, &hair_frame) {
            hair_state.rows(rig, frame, rows);
        }
    };
    // And their clothes', last.
    let cloth_rig = mine.and_then(|o| o.mesh.cloth.as_ref().map(|rig| (rig, o.mesh.key)));
    if let (Some((rig, key)), Some(look)) = (cloth_rig, lib.look.as_ref()) {
        cloth.carried(took);
        cloth.step(rig, &look.cloth, key, &world, &skins_now, dt);
    }
    let cloth_state = &*cloth;
    let with_cloth = |model: &[Mat4], rows: &mut Vec<[f32; 4]>| {
        if let Some((rig, _)) = cloth_rig {
            cloth_state.rows(rig, &skins(model), rows);
        }
    };
    if let (Some(h), true) = (hand_rig, posed.is_some()) {
        out.palms = Some(humanity_animation::poses::palms(h, skel, &s.model).map(|at| world.transform_point3(at)));
    }
    // Where their head is, and its hair where it is drawn hair by hair.
    let head_at = hand_rig.and_then(|h| h.head).map(|j| drawn.transform_point3(s.model[j].w_axis.truncate()));
    // TRUE FIRST PERSON (rung 2b): the eye rides the drawn head (its eyes' midpoint), low-passed, and
    // the head and neck are folded away for the eye camera.
    // THE SHADOW KEEPS THE HEAD (2026-11-10, the shadow atlas, docs/design/local-light-shadows.md):
    // the unfolded pose's rows are kept before the fold and pushed again below for the shadow maps
    // only (renderer `skin_shadow_only`), so your shadow is a whole person's.
    // A MIRROR KEEPS THE HEAD TOO (2026-11-21, engine/mirrors.rs): while one reflects, the same
    // unfolded rows are pushed for the glass (`skin_mirror_twin`), whether or not the shadow
    // maps want them, and the eye's folded copy is left out of the reflection (`eye_only`).
    if p.first_person {
        if let Some(h) = hand_rig {
            let eye_model = humanity_animation::interact::first_person_eye(skel, &s.model, h)
                .unwrap_or_else(|| h.head.map_or(Vec3::new(0.0, 1.6, 0.1), |j| s.model[j].w_axis.truncate() + Vec3::new(0.0, 0.08, 0.1)));
            out.my_eye = Some(world.transform_point3(eye_model));
            if now.fp_head_hidden {
                if let Some(neck) = first_person_fold(h) {
                    if now.shadow_twin || now.mirror_me {
                        let mut whole = Vec::new();
                        pose::palette_rows(skel, &s.model, &mut whole);
                        with_face(&s.model, &mut whole);
                        with_hair(&mut whole);
                        with_cloth(&s.model, &mut whole);
                        out.shadow_rows = Some(whole);
                    }
                    humanity_animation::interact::collapse_subtree(skel, &mut s.model, neck);
                }
            }
        }
    }
    s.rows.clear();
    pose::palette_rows(skel, &s.model, &mut s.rows);
    with_face(&s.model, &mut s.rows);
    match hair_rig {
        // (Folded away with the head for the eye that looks out of it.)
        Some((rig, key)) if p.first_person && now.fp_head_hidden => {
            let folded = humanity_animation::hair_moves::HairFrame { key, world, by: rig.joints.map(|j| s.model[j] * skel.inverse_bind[j]), skins: &[], wind: Vec3::ZERO, dt, off_m };
            rig.still(&folded, &mut s.rows)
        }
        _ => with_hair(&mut s.rows),
    }
    with_cloth(&s.model, &mut s.rows);
    out.rows.clone_from(&s.rows);
    out.model.clone_from(&s.model);
    *kept = (reuse && waits > 0.0).then(|| Kept { mesh_of, rows: s.rows.clone(), model: s.model.clone(), face: face_now });
    (out.world, out.drawn, out.origin, out.rotation) = (world, drawn, origin, rotation);
    (out.face, out.head_at, out.feet, out.mode) = (face_now, head_at, feet_report, mode);
    (out.act, out.engage_w, out.hands_on, out.ghost) = (act.map(|(tr, _)| tr), engage_w, climb_hands_on, ghost);
}

#[cfg(test)]
#[path = "people_pose_tests.rs"]
mod tests;
