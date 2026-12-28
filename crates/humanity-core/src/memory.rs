//! How much memory this computer has, and how much of it is free right now, asked of the operating system on each call:
//! Settings > AI's notices (ai/hardware.rs) and the server's room for connections (relay/connections.rs) go by it.

/// In megabytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Memory {
    pub total_mb: u64,
    /// What a program can still have: on Linux with the file cache counted, which the system gives up when asked.
    pub free_mb: u64,
}

/// None where the system does not say (a Mac, a phone other than Android, a Windows build without the app).
#[cfg(all(windows, feature = "native"))]
pub fn now() -> Option<Memory> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut m = MEMORYSTATUSEX { dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: `m` is ours, its length set as the call requires.
    unsafe { GlobalMemoryStatusEx(&mut m) }.ok()?;
    Some(Memory { total_mb: m.ullTotalPhys >> 20, free_mb: m.ullAvailPhys >> 20 })
}

#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn now() -> Option<Memory> {
    from_meminfo(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

#[cfg(not(any(all(windows, feature = "native"), target_os = "linux", target_os = "android")))]
pub fn now() -> Option<Memory> {
    None
}

/// What this program itself holds, in megabytes; 0 where the system does not say.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn own_mb() -> u64 {
    std::fs::read_to_string("/proc/self/status").ok().and_then(|text| mb(&text, "VmRSS:")).unwrap_or(0)
}

#[cfg(all(feature = "native", not(any(target_os = "linux", target_os = "android"))))]
pub fn own_mb() -> u64 {
    memory_stats::memory_stats().map_or(0, |m| m.physical_mem as u64 >> 20)
}

#[cfg(not(any(feature = "native", target_os = "linux", target_os = "android")))]
pub fn own_mb() -> u64 {
    0
}

/// The line `name` of one of Linux's lists, in kilobytes there.
#[cfg_attr(not(any(target_os = "linux", target_os = "android")), allow(dead_code))]
fn mb(text: &str, name: &str) -> Option<u64> {
    text.lines().find(|l| l.starts_with(name))?.split_whitespace().nth(1)?.parse::<u64>().ok().map(|kb| kb / 1024)
}

/// What Linux's /proc/meminfo says.
#[cfg_attr(not(any(target_os = "linux", target_os = "android")), allow(dead_code))]
fn from_meminfo(text: &str) -> Option<Memory> {
    Some(Memory { total_mb: mb(text, "MemTotal:")?, free_mb: mb(text, "MemAvailable:")? })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The live server's own numbers of 2026-12-26. Seen red the same day reading "MemFree:", which leaves the file cache out.
    #[test]
    fn free_memory_counts_what_the_file_cache_would_give_up() {
        let text = "MemTotal:        6073616 kB\nMemFree:          373800 kB\nMemAvailable:    5176044 kB\nBuffers:           10000 kB\n";
        assert_eq!(from_meminfo(text), Some(Memory { total_mb: 5931, free_mb: 5054 }));
        assert_eq!(from_meminfo("MemTotal: 6073616 kB\n"), None, "a system that does not say what is free");
    }

    #[cfg(any(all(windows, feature = "native"), target_os = "linux"))]
    #[test]
    fn this_computer_says_what_it_has() {
        let m = now().expect("Windows and Linux both say");
        assert!(m.total_mb > 512 && m.free_mb > 0 && m.free_mb <= m.total_mb, "{m:?}");
        let held = vec![1u8; 64 << 20];
        assert!((64..m.total_mb).contains(&own_mb()), "{} with {} bytes held", own_mb(), std::hint::black_box(&held).len());
    }
}
