//! WHAT A PICTURE USUALLY COSTS (2026-12-25). The averages beside this follow the last six or seven pictures, which is right for a
//! number somebody watches and wrong for one a rig reads once: on 2026-12-25 the picture in which the rig saved its screenshot made
//! Main Street read 53.6 ms a picture where it took about 41, and one freeze of another program did the same to the garden.
//!
//! So the last `PICTURES` values of every id are remembered as well, and what is reported is their average without the largest and
//! the smallest tenth: up to twelve disturbed pictures of 120 change nothing. An id that ran in only some of them counts as 0 in
//! the others, so one that runs every second picture reads as half; one that runs less than every tenth reads as 0 here, and its
//! cost shows in the worst frames and the spikes instead.

use std::collections::HashMap;

/// How many pictures are remembered: 6 s at 20 a second, 2 s at 60.
pub const PICTURES: usize = 120;
/// The share left out at each end.
const LEFT_OUT: usize = 10;

/// The last values of one id, the oldest replaced first.
#[derive(Default)]
struct Last {
    next: usize,
    values: Vec<f32>,
}

impl Last {
    fn keep(&mut self, v: f32) {
        if self.values.len() < PICTURES {
            self.values.push(v);
        } else {
            self.values[self.next] = v;
            self.next = (self.next + 1) % PICTURES;
        }
    }

    fn sorted(&self) -> Vec<f32> {
        let mut all = self.values.clone();
        all.sort_by(f32::total_cmp);
        all
    }

    /// Their average without the largest and the smallest tenth.
    fn usual(&self) -> f64 {
        let all = self.sorted();
        let out = all.len() / LEFT_OUT;
        let kept = &all[out..all.len() - out];
        kept.iter().map(|v| f64::from(*v)).sum::<f64>() / kept.len().max(1) as f64
    }

    /// One in twenty was slower than this.
    fn slow(&self) -> f64 {
        let all = self.sorted();
        all.get(all.len() * 19 / 20).copied().map_or(0.0, f64::from)
    }

    /// The longest single one, which is what somebody feels.
    fn longest(&self) -> f64 {
        self.values.iter().copied().max_by(f32::total_cmp).map_or(0.0, f64::from)
    }
}

/// Which of the store's columns a value belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Column {
    Cpu,
    /// A span's own time on the processor.
    Thread,
    Gpu,
}

/// The last pictures' values.
#[derive(Default)]
pub(super) struct Recent {
    picture: Last,
    of: HashMap<(Column, &'static str), Last>,
}

impl Recent {
    /// How long the last picture took, start to start, ms.
    pub(super) fn picture(&mut self, ms: f32) {
        self.picture.keep(ms);
    }

    pub(super) fn keep(&mut self, column: Column, id: &'static str, ms: f64) {
        self.of.entry((column, id)).or_default().keep(ms as f32);
    }

    pub(super) fn json(&self) -> serde_json::Value {
        let column = |c: Column| -> serde_json::Map<String, serde_json::Value> {
            self.of.iter().filter(|((of, _), _)| *of == c).map(|((_, id), last)| (id.to_string(), serde_json::json!(last.usual()))).collect()
        };
        serde_json::json!({
            "pictures": self.picture.values.len(),
            "frame_ms": self.picture.usual(),
            "frame_ms_one_in_twenty_over": self.picture.slow(),
            "frame_ms_longest": self.picture.longest(),
            "cpu_ms": column(Column::Cpu),
            "thread_ms": column(Column::Thread),
            "gpu_ms": column(Column::Gpu),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A FREEZE OR A SCREENSHOT DOES NOT MOVE IT. Twelve of 120 pictures held up for 240 ms leave the usual one at 40, where the
    /// running average said 72; and a slower scene shows in full once it has been there for all of them.
    #[test]
    fn a_dozen_pictures_held_up_change_nothing() {
        let mut last = Last::default();
        for i in 0..PICTURES {
            last.keep(if i % 10 == 9 { 240.0 } else { 40.0 });
        }
        assert!((last.usual() - 40.0).abs() < 1.0e-3, "{}", last.usual());
        assert!((last.slow() - 240.0).abs() < 1.0e-3, "but one in twenty was slow: {}", last.slow());
        last.keep(500.0);
        assert!((last.longest() - 500.0).abs() < 1.0e-3 && (last.slow() - 240.0).abs() < 1.0e-3, "and one was the longest: {}", last.longest());
        for _ in 0..PICTURES {
            last.keep(55.0);
        }
        assert_eq!(last.values.len(), PICTURES, "no more are remembered");
        assert!((last.usual() - 55.0).abs() < 1.0e-3 && (last.slow() - 55.0).abs() < 1.0e-3, "the old ones are forgotten: {}", last.usual());
    }

    /// What runs every second picture costs half of itself a picture; the first picture of all already has an answer, none has 0.
    #[test]
    fn every_second_picture_is_half() {
        let mut last = Last::default();
        assert_eq!(last.usual(), 0.0);
        last.keep(7.0);
        assert!((last.usual() - 7.0).abs() < 1.0e-6);
        let mut every_second = Last::default();
        for i in 0..PICTURES {
            every_second.keep(if i % 2 == 0 { 6.0 } else { 0.0 });
        }
        assert!((every_second.usual() - 3.0).abs() < 1.0e-3, "{}", every_second.usual());
    }

    /// The columns stay apart, though a span has the same name in two of them: each holds its own and nothing else.
    #[test]
    fn a_span_has_its_clock_and_its_own_time() {
        let mut recent = Recent::default();
        for _ in 0..30 {
            recent.picture(50.0);
            recent.keep(Column::Cpu, "cpu.span.test", 12.0);
            recent.keep(Column::Thread, "cpu.span.test", 5.0);
            recent.keep(Column::Gpu, "gpu.test", 8.0);
        }
        let j = recent.json();
        assert_eq!((j["pictures"].as_u64(), j["frame_ms"].as_f64()), (Some(30), Some(50.0)));
        assert_eq!(j["cpu_ms"], serde_json::json!({ "cpu.span.test": 12.0 }));
        assert_eq!(j["thread_ms"], serde_json::json!({ "cpu.span.test": 5.0 }));
        assert_eq!(j["gpu_ms"], serde_json::json!({ "gpu.test": 8.0 }));
    }
}
