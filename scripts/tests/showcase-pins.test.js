// The sticky showcase pins the rigs release between vantages
// (scripts/lib/showcase-pins.js). Pure node, no game: runs in `just rig-tests`.
//
// Review finding 9 (2026-10-04): the pipe marking pin ({"pipe_marking":"full"})
// stays until "auto", and no rig released it, so in a full sweep the vantages
// after home-pipes-full ran in Full mode instead of the player default.

const { test } = require("node:test");
const assert = require("node:assert");
const fs = require("node:fs");
const path = require("node:path");
const { STICKY_PIN_RESETS, DIAG_RESETS, holdsStickyPin, stickyResets } = require("../lib/showcase-pins.js");

test("every sticky pin the sweep released before is still released", () => {
  for (const [k, v] of Object.entries({ wind: "auto", anim_clock: "auto", aurora: "1", room_gi: "1", present_dither: "1", sun_shadows: "auto", near_levels: "auto", fov: "auto" })) {
    assert.strictEqual(STICKY_PIN_RESETS[k], v, `${k} resets to ${v}`);
  }
  assert.strictEqual(DIAG_RESETS.map_diag, "0");
});

test("the pipe marking pin is released, and pinning it marks the pins as held", () => {
  assert.strictEqual(STICKY_PIN_RESETS.pipe_marking, "auto", "pipe_marking resets to auto (hands the mode back to Settings)");
  assert.strictEqual(holdsStickyPin({ pipe_marking: "full" }), true, "a vantage pinning Full holds a sticky pin");
  assert.strictEqual(holdsStickyPin({ pipe_marking: "auto" }), false, "auto is the release, not a pin");
  assert.strictEqual(holdsStickyPin({ time: "12" }), false, "a non-sticky key holds nothing");
  assert.strictEqual(holdsStickyPin(undefined), false);
});

test("both rigs take the shared list rather than a copy of their own", () => {
  for (const rig of ["probe-sweep.js", "probe-hot-ab.js"]) {
    const src = fs.readFileSync(path.join(__dirname, "..", rig), "utf8");
    assert.ok(/STICKY_PIN_RESETS|stickyResets\(/.test(src), `${rig} uses the shared STICKY_PIN_RESETS`);
    assert.ok(!/wind:\s*"auto",\s*anim_clock:\s*"auto"/.test(src), `${rig} keeps no copy of the list`);
  }
});

// The Bounced light detail pin (2026-10-20): {"bounced_light_detail":"low"} sets the setting, so a
// vantage photographing one level would leave every vantage after it on that level. "high" is the
// default, and the release.
test("the bounced light detail pin is released to High", () => {
  assert.strictEqual(STICKY_PIN_RESETS.bounced_light_detail, "high", `bounced_light_detail resets to high: ${STICKY_PIN_RESETS.bounced_light_detail}`);
  assert.strictEqual(holdsStickyPin({ bounced_light_detail: "low" }), true, "a vantage on Low holds a sticky pin");
  assert.strictEqual(holdsStickyPin({ bounced_light_detail: "high" }), false, "high is the release, not a pin");
});

// Whoever one view puts in its picture (2026-12-24) must not stand in the next one's; and a pose nobody wrote down
// would leave that view a person short, with one line in the game's log to say so.
test("a view's people leave with it, and stand in poses there are", () => {
  assert.strictEqual(STICKY_PIN_RESETS.people, "", "nobody is left");
  assert.strictEqual(STICKY_PIN_RESETS.townspeople, "busy", "and an empty square fills again");
  assert.strictEqual(holdsStickyPin({ people: "wave 4 0 3 0" }), true);
  const root = path.join(__dirname, "..", "..");
  const poses = [...fs.readFileSync(path.join(root, "data/characters/poses.ron"), "utf8").matchAll(/^\s*\(id: "(\w+)"/gm)].map((m) => m[1]);
  const views = JSON.parse(fs.readFileSync(path.join(root, "tests/visual/vantages.json"), "utf8")).vantages.filter((v) => v.showcase && v.showcase.people);
  assert.ok(poses.length && views.length, "there are poses, and views that use them");
  for (const v of views) {
    for (const one of v.showcase.people.split(";").map((s) => s.trim()).filter(Boolean)) {
      assert.ok(poses.includes(one.split(/\s+/)[0]), `${v.id}: ${one}`);
    }
  }
});

// The clouds' pins (2026-12-23): orbit-terminator-3000km holds Ultra at the full size, and the seventeen
// views after it in one sweep ran on it: rain clouds "cost" 304 ms a frame.
test("a view on Ultra clouds hands the clouds back", () => {
  for (const [k, v] of Object.entries({ cloud_quality: "high", cloud_res: "4", cloud_profile: "0", cloud_cover: "auto", cloud_type: "auto", cloud_clock: "-1" })) {
    assert.strictEqual(STICKY_PIN_RESETS[k], v, `${k} goes back to ${v}: ${STICKY_PIN_RESETS[k]}`);
  }
  assert.strictEqual(holdsStickyPin({ cloud_quality: "ultra" }), true);
});

// A sweep on the operator's own settings must stay on them past the first pin.
test("a sweep on copied settings goes back to those, not to the defaults", () => {
  const own = stickyResets({ cloud_quality: "ultra", cloud_res_div: 2, bounced_light_detail: "low", fov: 90 });
  assert.deepStrictEqual([own.cloud_quality, own.cloud_res, own.bounced_light_detail], ["ultra", "2", "low"]);
  assert.strictEqual(own.fov, "auto", "a pin that is no setting goes back as ever");
  assert.deepStrictEqual({ ...stickyResets(null) }, { ...STICKY_PIN_RESETS });
});

// The sky's date (2026-12-22, BUG-666): {"sky_date":"2026-12-08"} holds the Moon where it stood that day.
// Unreleased, every view after it in a sweep would be taken under that day's Sun.
// Since 2026-12-24 it goes back to one fixed day, an equinox, and not to today's: a view of the ground
// would else be lit by a high Sun in June and a low one in December.
test("the sky's date is released to the views' own day", () => {
  assert.strictEqual(STICKY_PIN_RESETS.sky_date, "2026-03-21", `sky_date resets to the equinox: ${STICKY_PIN_RESETS.sky_date}`);
  assert.strictEqual(holdsStickyPin({ sky_date: "2026-12-08" }), true, "a view that names a date holds a sticky pin");
});
// The HUD pin (2026-10-21): {"hud":"0"} hides the HUD and its crosshair dot for a sky capture
// (the dot sat on the Moon in BUG-212's night frame and read as a point drawn on its face).
// Unreleased, every vantage after it in a sweep would be captured with no HUD. Seen red
// 2026-10-21 before the list had it: "hud resets to 1 (the HUD shown again): undefined".
test("the hud pin is released, and hiding the HUD marks the pins as held", () => {
  assert.strictEqual(STICKY_PIN_RESETS.hud, "1", `hud resets to 1 (the HUD shown again): ${STICKY_PIN_RESETS.hud}`);
  assert.strictEqual(holdsStickyPin({ hud: "0" }), true, "a vantage hiding the HUD holds a sticky pin");
  assert.strictEqual(holdsStickyPin({ hud: "1" }), false, "1 is the release, not a pin");
});
