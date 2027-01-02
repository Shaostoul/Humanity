//! Who asks for memory, and how much: for a few pictures, on request, every request the drawing thread makes, by the places in the
//! code that made it (2027-01-02).
//!
//! WHY. On 2027-01-02 two fifths of the drawing thread's time went into Windows' memory manager, and no row of the Performance page
//! could say for whom. A profile (scripts/where-time-goes.js) tells where the time goes, not how often something is asked for, nor how
//! much: a list that grows from nothing in every picture looks there like the last of the ten steps it grew in.
//!
//! HOW. `Noting` is the program's allocator (src/program.rs). It hands every request on to the system's. Only while somebody asked
//! (`begin`) and only on the thread that did, it notes each one under the chain of calls it came from. `picture` is called once a
//! picture and gives the notes back as text when all of them have passed. Otherwise a request costs one look at a thread's own pointer.
//!
//! The chain is addresses, not names: scripts/who-asks-for-memory.js has them named from the program's .pdb by the tool that names the
//! stacks (scripts/stackdump/hos-stackdump.rs, `--name`), and makes the list. Only Windows can be asked for the chain: elsewhere all
//! requests stand under none, so that the number and the bytes are still told.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// The system's allocator, noting who asks while somebody wants to know.
pub struct Noting;

/// How deep a chain of calls is kept: from the library's own growing of a list to the engine's part that owns it is rarely more than 30.
const DEEP: usize = 48;
/// Room for this many different chains, a power of two. What no longer fits is counted as `lost`, never left out in silence.
const ROOM: usize = 1 << 14;
/// A request of this much is `big`: Windows' older manager has no sorted lists from here on and looks through one long one.
const BIG: usize = 32 * 1024;

/// One chain of calls and what it asked for.
#[derive(Clone, Copy)]
struct Site {
    hash: u64,
    times: u64,
    bytes: u64,
    big: u64,
    grown: bool,
    deep: usize,
    chain: [usize; DEEP],
}

/// The notes of the thread that asked for them.
struct Notes {
    left: u32,
    pictures: u32,
    lost: u64,
    sites: [Site; ROOM],
}

thread_local! {
    /// This thread's notes while it takes some. Their memory is asked from the system directly, so that noting notes nothing of itself.
    static NOTES: Cell<*mut Notes> = const { Cell::new(std::ptr::null_mut()) };
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn RtlCaptureStackBackTrace(skip: u32, count: u32, into: *mut usize, hash: *mut u32) -> u16;
}

/// The calls this one came from, the nearest first, without the allocator's own two; how many.
fn chain(into: &mut [usize; DEEP]) -> usize {
    #[cfg(windows)]
    {
        // SAFETY: `into` has room for the DEEP addresses it is told of; no hash is asked for.
        usize::from(unsafe { RtlCaptureStackBackTrace(2, DEEP as u32, into.as_mut_ptr(), std::ptr::null_mut()) })
    }
    #[cfg(not(windows))]
    {
        let _ = into;
        0
    }
}

impl Notes {
    fn add(&mut self, grown: bool, bytes: usize, chain: &[usize]) {
        // FNV-1a over the addresses; 0 stands for an empty place, so the lowest bit is always set and tells nothing.
        let hash = chain.iter().fold(0xcbf2_9ce4_8422_2325 ^ (u64::from(grown) << 1), |h, a| (h ^ *a as u64).wrapping_mul(0x100_0000_01b3)) | 1;
        for step in 0..64 {
            let site = &mut self.sites[(hash as usize >> 1).wrapping_add(step) % ROOM];
            if site.hash == 0 {
                site.hash = hash;
                site.grown = grown;
                site.deep = chain.len();
                site.chain[..chain.len()].copy_from_slice(chain);
            }
            if site.hash == hash {
                site.times += 1;
                site.bytes += bytes as u64;
                site.big += u64::from(bytes >= BIG);
                return;
            }
        }
        self.lost += 1;
    }

    /// The notes as text: a first line, then a line a chain, `<new|grown> <times> <bytes> <big ones> <address>;<address>...`.
    fn text(&self) -> String {
        use std::fmt::Write;
        let mut out = format!("pictures {} lost {}\n", self.pictures, self.lost);
        for s in self.sites.iter().filter(|s| s.hash != 0) {
            let _ = write!(out, "{} {} {} {} ", if s.grown { "grown" } else { "new" }, s.times, s.bytes, s.big);
            for (i, a) in s.chain[..s.deep].iter().enumerate() {
                let _ = write!(out, "{}{a:x}", if i == 0 { "" } else { ";" });
            }
            out.push('\n');
        }
        out
    }
}

#[inline]
fn note(grown: bool, bytes: usize) {
    NOTES.with(|n| {
        let notes = n.get();
        if !notes.is_null() {
            let mut calls = [0; DEEP];
            let deep = chain(&mut calls);
            // SAFETY: `begin` made it for this thread alone, and `picture` takes the pointer away before it gives the memory back.
            unsafe { (*notes).add(grown, bytes, &calls[..deep]) }
        }
    })
}

// SAFETY: every call goes to the system's allocator as it came.
unsafe impl GlobalAlloc for Noting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note(false, layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note(false, layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        unsafe { System.dealloc(at, layout) }
    }
    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        note(true, size);
        unsafe { System.realloc(at, layout, size) }
    }
}

/// From now on, note every request of this thread for `pictures` pictures. Asked again meanwhile, it changes nothing.
pub fn begin(pictures: u32) {
    if pictures == 0 || NOTES.with(|n| !n.get().is_null()) {
        return;
    }
    // SAFETY: all zeros are valid notes: empty places, and nothing lost.
    let notes = unsafe { System.alloc_zeroed(Layout::new::<Notes>()) }.cast::<Notes>();
    if !notes.is_null() {
        // SAFETY: just made, and nobody else has it yet.
        unsafe {
            (*notes).left = pictures;
            (*notes).pictures = pictures;
        }
        NOTES.with(|n| n.set(notes));
    }
}

/// One more picture has passed on this thread; the notes, once all that were asked for have.
pub fn picture() -> Option<String> {
    let notes = NOTES.with(|n| n.get());
    if notes.is_null() {
        return None;
    }
    // SAFETY: this thread's own notes (`begin`).
    let left = unsafe {
        (*notes).left -= 1;
        (*notes).left
    };
    if left > 0 {
        return None;
    }
    NOTES.with(|n| n.set(std::ptr::null_mut()));
    // SAFETY: nothing notes into them any more, and their memory came from the system with this layout.
    unsafe {
        let text = (*notes).text();
        System.dealloc(notes.cast(), Layout::new::<Notes>());
        Some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TWO ASKERS ARE TWO LINES, AND ONE THAT ASKS TWICE IS ONE, with its bytes added up and its big ones counted, over as many pictures
    /// as were asked for and not one longer.
    #[test]
    fn who_asks_is_told_by_the_place_that_asked() {
        #[inline(never)]
        fn lawn(bytes: usize) {
            note(false, bytes);
        }
        #[inline(never)]
        fn lamp(bytes: usize) {
            note(true, bytes);
        }
        assert_eq!(picture(), None, "nobody asked");
        begin(2);
        for _ in 0..3 {
            lawn(100);
        }
        assert_eq!(picture(), None, "one of two pictures");
        lamp(BIG);
        let text = picture().expect("both pictures have passed");
        lawn(7);
        assert_eq!(picture(), None, "told once");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "pictures 2 lost 0");
        assert_eq!(lines.len(), 3, "{text}");
        assert!(lines.iter().any(|l| l.starts_with("new 3 300 0 ")), "{text}");
        assert!(lines.iter().any(|l| l.starts_with(&format!("grown 1 {BIG} 1 "))), "{text}");
        #[cfg(windows)]
        assert!(lines[1].rsplit(' ').next().is_some_and(|c| c.split(';').count() > 3), "the chain of calls: {text}");
    }
}
