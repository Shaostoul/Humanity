//! HOW MUCH GOES THROUGH EACH PIPE of a home, and which way (docs/design/clear-pipes-and-tanks.md): the simulation knows
//! what every machine gives and takes, this shares it out over the pipes between them, so that what is seen
//! moving in a clear pipe is what really goes through it.
//!
//! THE RULE. In a slow, even stream the flow through a pipe follows the pressure between its ends, and falls with its
//! length (Hagen and Poiseuille's law, for pipes of one bore). So a net of pipes is worked out as a net of wires is:
//! what goes into every joint comes out of it, and where there are two ways round the shorter takes more. With one
//! way only, which most homes have, the answer needs no law at all.
//!
//! Only for the eye: the water itself is moved by the plumbing (crates/humanity-systems/src/plumbing.rs), a circuit at a
//! time, and this changes nothing there.

/// A pipe between two of the things it joins, by their places in the list of [`End`]s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pipe {
    pub from: usize,
    pub to: usize,
    pub metres: f32,
}

/// What a pipe ends at.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct End {
    /// What it puts into the pipes, in any one unit of flow; less than nothing for what it takes out of them.
    pub gives: f64,
    /// A tank or a hopper with room in it: it takes what is left over.
    pub has_room: bool,
    /// One with something in it: it gives what is short.
    pub holds_some: bool,
}

/// The flow through each of `pipes`, from its `from` to its `to` (less than nothing: the other way), when each of
/// `ends` gives and takes as it says. What is left over goes into the first tank with room, as the plumbing fills
/// them, and what is short comes out of the first that holds some. With no such tank whoever gives gives less, or
/// whoever takes gets less, each by the same share.
pub fn flows(pipes: &[Pipe], ends: &[End]) -> Vec<f64> {
    let mut through = vec![0.0; pipes.len()];
    let pipes_ok = |p: &Pipe| p.from < ends.len() && p.to < ends.len() && p.from != p.to;
    let net_of = nets(pipes, ends.len(), &pipes_ok);
    let mut done = vec![false; ends.len()];
    for first in 0..ends.len() {
        if done[net_of[first]] {
            continue;
        }
        done[net_of[first]] = true;
        let mine: Vec<usize> = (0..ends.len()).filter(|&i| net_of[i] == net_of[first]).collect();
        if mine.len() < 2 {
            continue;
        }
        let gives = settled(&mine.iter().map(|&i| ends[i]).collect::<Vec<_>>());
        let place = |i: usize| mine.iter().position(|&m| m == i).unwrap_or(0);
        let laid: Vec<(usize, usize, usize, f64)> = pipes
            .iter()
            .enumerate()
            .filter(|(_, p)| pipes_ok(p) && net_of[p.from] == net_of[first])
            .map(|(k, p)| (k, place(p.from), place(p.to), 1.0 / f64::from(p.metres.max(0.01))))
            .collect();
        let pressure = pressures(&gives, &laid);
        for (k, a, b, eases) in laid {
            through[k] = (pressure[a] - pressure[b]) * eases;
        }
    }
    through
}

/// Which net each end belongs to: the lowest place among those its pipes join it with.
fn nets(pipes: &[Pipe], ends: usize, ok: &dyn Fn(&Pipe) -> bool) -> Vec<usize> {
    let mut net: Vec<usize> = (0..ends).collect();
    loop {
        let mut moved = false;
        for p in pipes.iter().filter(|p| ok(p)) {
            let least = net[p.from].min(net[p.to]);
            moved |= net[p.from] != least || net[p.to] != least;
            (net[p.from], net[p.to]) = (least, least);
        }
        if !moved {
            return net;
        }
    }
}

/// What each of one net's ends gives once as much goes in as comes out ([`flows`]).
fn settled(ends: &[End]) -> Vec<f64> {
    let mut gives: Vec<f64> = ends.iter().map(|e| e.gives).collect();
    let over: f64 = gives.iter().sum();
    if over == 0.0 {
        return gives;
    }
    let tank = ends.iter().position(|e| if over > 0.0 { e.has_room } else { e.holds_some });
    if let Some(tank) = tank {
        gives[tank] -= over;
        return gives;
    }
    let (given, taken): (f64, f64) = gives.iter().fold((0.0, 0.0), |(g, t), &v| if v > 0.0 { (g + v, t) } else { (g, t - v) });
    let share = if over > 0.0 { taken / given } else { given / taken };
    for g in gives.iter_mut().filter(|g| (**g > 0.0) == (over > 0.0)) {
        *g *= share;
    }
    gives
}

/// The pressure at each joint of one net, the first joint's 0: every joint passes on what comes in. `laid` is each
/// pipe's two joints and how easily it lets through. Worked out by elimination, the largest left first.
fn pressures(gives: &[f64], laid: &[(usize, usize, usize, f64)]) -> Vec<f64> {
    let n = gives.len();
    // One row a joint: what its pipes let through for each joint's pressure, and what it gives.
    let mut rows = vec![vec![0.0; n + 1]; n];
    for &(_, a, b, eases) in laid {
        rows[a][a] += eases;
        rows[b][b] += eases;
        rows[a][b] -= eases;
        rows[b][a] -= eases;
    }
    for (row, g) in rows.iter_mut().zip(gives) {
        row[n] = *g;
    }
    rows[0] = vec![0.0; n + 1];
    rows[0][0] = 1.0;
    for c in 0..n {
        let best = (c..n).max_by(|&a, &b| rows[a][c].abs().total_cmp(&rows[b][c].abs())).unwrap_or(c);
        rows.swap(c, best);
        if rows[c][c].abs() < 1e-12 {
            continue;
        }
        let top = rows[c].clone();
        for (r, row) in rows.iter_mut().enumerate() {
            let times = row[c] / top[c];
            if r != c && times != 0.0 {
                for (v, t) in row.iter_mut().zip(&top) {
                    *v -= times * t;
                }
            }
        }
    }
    (0..n).map(|i| if rows[i][i].abs() < 1e-12 { 0.0 } else { rows[i][n] / rows[i][i] }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gives(gives: f64) -> End {
        End { gives, ..End::default() }
    }

    fn pipe(from: usize, to: usize, metres: f32) -> Pipe {
        Pipe { from, to, metres }
    }

    fn near(got: &[f64], want: &[f64]) {
        assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9), "{got:?}, wanted {want:?}");
    }

    /// The home's own water: the ship's main fills the tank, and once the tank is full nothing moves but what is used.
    #[test]
    fn the_ships_main_fills_the_tank_and_then_rests() {
        let tank = End { gives: 0.0, has_room: true, holds_some: true };
        let line = [pipe(0, 1, 18.0), pipe(1, 2, 6.0)];
        near(&flows(&line, &[gives(98.0), tank, gives(-2.0)]), &[98.0, 2.0]);
        let full = End { has_room: false, ..tank };
        near(&flows(&line, &[gives(98.0), full, gives(-2.0)]), &[2.0, 2.0]);
        near(&flows(&line, &[gives(98.0), full, gives(0.0)]), &[0.0, 0.0]);
        // The ship's line shut: what is used comes out of the tank, and out of an empty one nothing does.
        near(&flows(&line, &[gives(0.0), full, gives(-2.0)]), &[0.0, 2.0]);
        near(&flows(&line, &[gives(0.0), End { has_room: true, ..End::default() }, gives(-2.0)]), &[0.0, 0.0]);
    }

    /// Beads go from the hopper to the printer that prints, whichever way its pipe was drawn, and past the one that does not.
    #[test]
    fn beads_go_only_to_the_printer_that_prints() {
        let hopper = End { gives: 0.0, has_room: true, holds_some: true };
        // The hopper, a mill, the recycler, two printers on one line, and one on a branch drawn toward the hopper.
        let line = [pipe(0, 1, 5.0), pipe(1, 2, 3.0), pipe(2, 3, 1.0), pipe(3, 4, 1.0), pipe(5, 0, 5.0)];
        let still = gives(0.0);
        near(&flows(&line, &[hopper, still, still, gives(-3.0), still, still]), &[3.0, 3.0, 3.0, 0.0, 0.0]);
        near(&flows(&line, &[hopper, still, still, still, still, gives(-3.0)]), &[0.0, 0.0, 0.0, 0.0, -3.0]);
        // The recycler's own go to the printer first, and what is over goes back to the hopper.
        near(&flows(&line, &[hopper, still, gives(5.0), gives(-3.0), still, still]), &[-2.0, -2.0, 3.0, 0.0, 0.0]);
    }

    /// Two ways round share the flow, the shorter taking more: 6 m beside 3 m, one part to two.
    #[test]
    fn two_ways_round_share_it() {
        let ring = [pipe(0, 1, 6.0), pipe(0, 2, 1.0), pipe(2, 1, 2.0)];
        near(&flows(&ring, &[gives(3.0), gives(-3.0), gives(0.0)]), &[1.0, 2.0, 2.0]);
    }

    /// With no tank on the line what is short is short for everybody alike, and two lines have nothing to do with each other.
    #[test]
    fn what_is_short_is_shared_and_lines_keep_to_themselves() {
        let line = [pipe(0, 1, 1.0), pipe(0, 2, 1.0), pipe(3, 4, 1.0)];
        near(&flows(&line, &[gives(3.0), gives(-4.0), gives(-2.0), gives(7.0), gives(-7.0)]), &[2.0, 1.0, 7.0]);
        // A pipe to nowhere, or from a thing to itself, carries nothing and upsets nothing.
        near(&flows(&[pipe(0, 1, 1.0), pipe(1, 9, 1.0), pipe(0, 0, 1.0)], &[gives(1.0), gives(-1.0)]), &[1.0, 0.0, 0.0]);
    }
}
