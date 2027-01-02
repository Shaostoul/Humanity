//! hos-stackdump: every thread of a running process, by name, with its call stack.
//!
//! WHY (2026-11-14). A frozen program is one thread dump away from an answer. On 2026-11-01 the
//! full lib-test run froze silently for two hours, and scripts/lib-tests.js could only name the
//! tests that were in flight (libtest prints nothing while it joins a thread that cannot exit);
//! the GPU-hang investigation of 2026-11-14 wrote a dumper like this one in its scratchpad and
//! recommended it to the dev tooling. scripts/lib-tests.js runs this on a test program that has
//! gone quiet, before stopping it, and saves the dump beside the run's log (scripts/lib/stack-dump.js).
//! libtest names each test's thread after its test, so the dump says which test is stuck where.
//!
//! Usage:  hos-stackdump <pid>
//!         hos-stackdump <pid> --sample <how many> [--every <ms>] [--thread <its name>]
//!         hos-stackdump <pid> --name <file>   the file again, each address in the last word of a line as its function and line
//! Prints to stdout: one header line, then each thread as `thread <id> "<name>":` followed by its
//! frames, innermost first, as `    <module>!<function>+0x<offset>  (<file>:<line>)` when the
//! program's debug file (PDB) has them, `    <module>+0x<offset>` when it does not.
//! Exit 0 when the process was read (even if some threads could not be), 1 when it could not be
//! opened, 2 on bad arguments.
//!
//! WHERE A PROGRAM'S TIME GOES (`--sample`, 2027-01-01): the main thread's stack many times over, and each different one
//! once, outermost function first, as `<function>;<function>;... <how often>`. The game's own clocks only time what somebody thought of
//! timing. scripts/where-time-goes.js runs it and adds it up by function. The thread is held only while its registers and its stack
//! are copied (tens of microseconds); the walk goes over the copy.
//!
//! HOW. dbghelp's StackWalk64 over each thread, suspended only for the moment of its walk and
//! resumed at once. Symbols come ONLY from the program's own folder (SymInitializeW is given that
//! folder as its search path, so _NT_SYMBOL_PATH and any symbol server are never consulted: no
//! download, ever). It runs itself at below-normal priority (the share guard's rule: nothing
//! above normal, and dev tools below it), and reads the target, never writes it.
//!
//! x86-64 Windows only (the dev PC); elsewhere it says so and exits 1.
//! Built standalone with plain rustc, std only, like the build slot (scripts/lib/stack-dump.js).
//! Its test: scripts/tests/stack-dump.test.js.

#[cfg(all(windows, target_arch = "x86_64"))]
mod win {
    use std::ffi::c_void;
    pub type Handle = *mut c_void;

    pub const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
    pub const PROCESS_VM_READ: u32 = 0x0010;
    pub const THREAD_GET_CONTEXT: u32 = 0x0008;
    pub const THREAD_SUSPEND_RESUME: u32 = 0x0002;
    pub const THREAD_QUERY_LIMITED_INFORMATION: u32 = 0x0800;
    pub const TH32CS_SNAPTHREAD: u32 = 0x0000_0004;
    pub const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    pub const IMAGE_FILE_MACHINE_AMD64: u32 = 0x8664;
    /// CONTEXT_AMD64 | CONTROL | INTEGER | FLOATING_POINT
    pub const CONTEXT_FULL_AMD64: u32 = 0x0010_000B;
    pub const ADDR_MODE_FLAT: u32 = 3;
    pub const SYMOPT_UNDNAME: u32 = 0x0000_0002;
    pub const SYMOPT_DEFERRED_LOADS: u32 = 0x0000_0004;
    pub const SYMOPT_LOAD_LINES: u32 = 0x0000_0010;
    pub const SYMOPT_FAIL_CRITICAL_ERRORS: u32 = 0x0000_0200;
    pub const SYMOPT_NO_PROMPTS: u32 = 0x0008_0000;

    #[repr(C)]
    pub struct ThreadEntry32 {
        pub size: u32,
        pub usage: u32,
        pub thread_id: u32,
        pub owner_process_id: u32,
        pub base_pri: i32,
        pub delta_pri: i32,
        pub flags: u32,
    }

    /// The x64 CONTEXT record (1232 bytes, 16-byte aligned), as raw bytes: only ContextFlags is
    /// written and Rip, Rsp and Rbp read, at their documented offsets.
    #[repr(C, align(16))]
    pub struct Context(pub [u8; 1232]);
    pub const CTX_FLAGS: usize = 0x30;
    pub const CTX_RSP: usize = 0x98;
    pub const CTX_RBP: usize = 0xA0;
    pub const CTX_RIP: usize = 0xF8;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Address64 {
        pub offset: u64,
        pub segment: u16,
        pub mode: u32,
    }

    /// STACKFRAME64, its trailing KDHELP64 given more room than any SDK version of it needs
    /// (only the leading fields are ever set here).
    #[repr(C)]
    pub struct StackFrame64 {
        pub pc: Address64,
        pub ret: Address64,
        pub frame: Address64,
        pub stack: Address64,
        pub bstore: Address64,
        pub func_table_entry: *mut c_void,
        pub params: [u64; 4],
        pub far: i32,
        pub virtual_: i32,
        pub reserved: [u64; 3],
        pub kd_help: [u64; 40],
    }

    /// SYMBOL_INFOW; the name continues past `name` into the buffer it is allocated in.
    #[repr(C)]
    pub struct SymbolInfoW {
        pub size_of_struct: u32,
        pub type_index: u32,
        pub reserved: [u64; 2],
        pub index: u32,
        pub size: u32,
        pub mod_base: u64,
        pub flags: u32,
        pub value: u64,
        pub address: u64,
        pub register: u32,
        pub scope: u32,
        pub tag: u32,
        pub name_len: u32,
        pub max_name_len: u32,
        pub name: [u16; 1],
    }

    #[repr(C)]
    pub struct ImagehlpLineW64 {
        pub size_of_struct: u32,
        pub key: *mut c_void,
        pub line_number: u32,
        pub file_name: *mut u16,
        pub address: u64,
    }

    pub type FnTableAccess = unsafe extern "system" fn(Handle, u64) -> *mut c_void;
    pub type GetModuleBase = unsafe extern "system" fn(Handle, u64) -> u64;

    #[link(name = "kernel32")]
    extern "system" {
        pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
        pub fn OpenThread(access: u32, inherit: i32, tid: u32) -> Handle;
        pub fn CloseHandle(h: Handle) -> i32;
        pub fn GetLastError() -> u32;
        pub fn GetCurrentProcess() -> Handle;
        pub fn SetPriorityClass(h: Handle, class: u32) -> i32;
        pub fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
        pub fn Thread32First(snap: Handle, entry: *mut ThreadEntry32) -> i32;
        pub fn Thread32Next(snap: Handle, entry: *mut ThreadEntry32) -> i32;
        pub fn SuspendThread(h: Handle) -> u32;
        pub fn ResumeThread(h: Handle) -> u32;
        pub fn GetThreadContext(h: Handle, ctx: *mut Context) -> i32;
        pub fn GetThreadDescription(h: Handle, desc: *mut *mut u16) -> i32;
        pub fn LocalFree(mem: *mut c_void) -> *mut c_void;
        pub fn QueryFullProcessImageNameW(h: Handle, flags: u32, name: *mut u16, size: *mut u32) -> i32;
        pub fn ReadProcessMemory(h: Handle, at: u64, into: *mut c_void, size: usize, read: *mut usize) -> i32;
        pub fn K32GetModuleBaseNameW(h: Handle, module: Handle, name: *mut u16, size: u32) -> u32;
    }

    #[link(name = "dbghelp")]
    extern "system" {
        pub fn SymSetOptions(options: u32) -> u32;
        pub fn SymInitializeW(h: Handle, search_path: *const u16, invade: i32) -> i32;
        pub fn SymCleanup(h: Handle) -> i32;
        pub fn SymFunctionTableAccess64(h: Handle, addr: u64) -> *mut c_void;
        pub fn SymGetModuleBase64(h: Handle, addr: u64) -> u64;
        pub fn SymFromAddrW(h: Handle, addr: u64, displacement: *mut u64, symbol: *mut SymbolInfoW) -> i32;
        pub fn SymGetLineFromAddrW64(h: Handle, addr: u64, displacement: *mut u32, line: *mut ImagehlpLineW64) -> i32;
        pub fn StackWalk64(
            machine: u32,
            process: Handle,
            thread: Handle,
            frame: *mut StackFrame64,
            context: *mut Context,
            read_memory: *const c_void,
            function_table_access: Option<FnTableAccess>,
            get_module_base: Option<GetModuleBase>,
            translate_address: *const c_void,
        ) -> i32;
    }
}

/// A NUL-terminated wide string, read up to `max` characters.
#[cfg(all(windows, target_arch = "x86_64"))]
unsafe fn wide(p: *const u16, max: usize) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut n = 0;
    while n < max && *p.add(n) != 0 {
        n += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Every thread id of `pid`, from a snapshot of the system's threads.
#[cfg(all(windows, target_arch = "x86_64"))]
unsafe fn thread_ids(pid: u32) -> Vec<u32> {
    use win::*;
    let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
    let mut out = Vec::new();
    if snap.is_null() || snap as isize == -1 {
        return out;
    }
    let mut te: ThreadEntry32 = std::mem::zeroed();
    te.size = std::mem::size_of::<ThreadEntry32>() as u32;
    if Thread32First(snap, &mut te) != 0 {
        loop {
            if te.owner_process_id == pid {
                out.push(te.thread_id);
            }
            if Thread32Next(snap, &mut te) == 0 {
                break;
            }
        }
    }
    CloseHandle(snap);
    out
}

/// One frame as a line: module!function+offset (file:line), as much as the symbols give.
#[cfg(all(windows, target_arch = "x86_64"))]
unsafe fn frame_line(proc_h: win::Handle, addr: u64) -> String {
    use win::*;
    let base = SymGetModuleBase64(proc_h, addr);
    let module = if base != 0 {
        let mut buf = [0u16; 260];
        let n = K32GetModuleBaseNameW(proc_h, base as Handle, buf.as_mut_ptr(), buf.len() as u32) as usize;
        String::from_utf16_lossy(&buf[..n.min(buf.len())])
    } else {
        "?".to_string()
    };
    // SYMBOL_INFOW with room for a 1024-character name.
    let mut buf = vec![0u64; (std::mem::size_of::<SymbolInfoW>() + 2 * 1024 + 7) / 8];
    let sym = buf.as_mut_ptr() as *mut SymbolInfoW;
    (*sym).size_of_struct = std::mem::size_of::<SymbolInfoW>() as u32;
    (*sym).max_name_len = 1024;
    let mut disp = 0u64;
    let what = if SymFromAddrW(proc_h, addr, &mut disp, sym) != 0 {
        let n = ((*sym).name_len as usize).min(1024);
        format!("{}!{}+0x{:x}", module, String::from_utf16_lossy(std::slice::from_raw_parts((*sym).name.as_ptr(), n)), disp)
    } else if base != 0 {
        format!("{}+0x{:x}", module, addr - base)
    } else {
        format!("0x{addr:x}")
    };
    let mut line: ImagehlpLineW64 = std::mem::zeroed();
    line.size_of_struct = std::mem::size_of::<ImagehlpLineW64>() as u32;
    let mut ldisp = 0u32;
    if SymGetLineFromAddrW64(proc_h, addr, &mut ldisp, &mut line) != 0 {
        let file = wide(line.file_name, 1024);
        // The last two parts of the path are enough to find it.
        let short: Vec<&str> = file.rsplit(['\\', '/']).take(2).collect();
        let short: Vec<&str> = short.into_iter().rev().collect();
        format!("{what}  ({}:{})", short.join("/"), line.line_number)
    } else {
        what
    }
}

/// One thread's name and frames (the thread suspended only while its stack is walked).
#[cfg(all(windows, target_arch = "x86_64"))]
unsafe fn thread_report(proc_h: win::Handle, tid: u32) -> (String, Vec<String>) {
    use win::*;
    let th = OpenThread(THREAD_GET_CONTEXT | THREAD_SUSPEND_RESUME | THREAD_QUERY_LIMITED_INFORMATION, 0, tid);
    if th.is_null() {
        return (String::new(), vec![format!("    (could not open the thread: error {})", GetLastError())]);
    }
    let mut name_p: *mut u16 = std::ptr::null_mut();
    let name = if GetThreadDescription(th, &mut name_p) >= 0 && !name_p.is_null() {
        let n = wide(name_p, 512);
        LocalFree(name_p as *mut _);
        n
    } else {
        String::new()
    };
    let mut lines = Vec::new();
    // Walk addresses first, symbolize after the thread is resumed: the walk is what needs it still.
    let mut pcs: Vec<u64> = Vec::new();
    if SuspendThread(th) == u32::MAX {
        lines.push(format!("    (could not suspend the thread: error {})", GetLastError()));
    } else {
        let mut ctx = Context([0u8; 1232]);
        ctx.0[CTX_FLAGS..CTX_FLAGS + 4].copy_from_slice(&CONTEXT_FULL_AMD64.to_le_bytes());
        if GetThreadContext(th, &mut ctx) != 0 {
            let reg = |off: usize| u64::from_le_bytes(ctx.0[off..off + 8].try_into().unwrap());
            let mut frame: StackFrame64 = std::mem::zeroed();
            frame.pc = Address64 { offset: reg(CTX_RIP), segment: 0, mode: ADDR_MODE_FLAT };
            frame.frame = Address64 { offset: reg(CTX_RBP), segment: 0, mode: ADDR_MODE_FLAT };
            frame.stack = Address64 { offset: reg(CTX_RSP), segment: 0, mode: ADDR_MODE_FLAT };
            for _ in 0..128 {
                let ok = StackWalk64(
                    IMAGE_FILE_MACHINE_AMD64,
                    proc_h,
                    th,
                    &mut frame,
                    &mut ctx,
                    std::ptr::null(),
                    Some(SymFunctionTableAccess64),
                    Some(SymGetModuleBase64),
                    std::ptr::null(),
                );
                if ok == 0 || frame.pc.offset == 0 {
                    break;
                }
                pcs.push(frame.pc.offset);
            }
        } else {
            lines.push(format!("    (could not read the thread's registers: error {})", GetLastError()));
        }
        ResumeThread(th);
    }
    CloseHandle(th);
    for pc in pcs {
        lines.push(format!("    {}", frame_line(proc_h, pc)));
    }
    (name, lines)
}

/// How much of a thread's stack is copied, bytes: the frames of a picture lie within a few hundred KB.
#[cfg(all(windows, target_arch = "x86_64"))]
const COPIED: usize = 1 << 20;
#[cfg(all(windows, target_arch = "x86_64"))]
const PAGE: usize = 4096;

/// The copy of a thread's stack the walk reads, and where it lay.
#[cfg(all(windows, target_arch = "x86_64"))]
static COPY: std::sync::Mutex<(u64, Vec<u8>)> = std::sync::Mutex::new((0, Vec::new()));

/// What the walk reads memory with: the copy, where it holds the place, else the program itself.
#[cfg(all(windows, target_arch = "x86_64"))]
unsafe extern "system" fn read_copy(proc_h: win::Handle, at: u64, into: *mut std::ffi::c_void, size: u32, read: *mut u32) -> i32 {
    let copy = COPY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(from) = at.checked_sub(copy.0).map(|d| d as usize).filter(|d| d + size as usize <= copy.1.len()) {
        std::ptr::copy_nonoverlapping(copy.1.as_ptr().add(from), into as *mut u8, size as usize);
        *read = size;
        return 1;
    }
    drop(copy);
    let mut n = 0usize;
    let ok = win::ReadProcessMemory(proc_h, at, into, size as usize, &mut n);
    *read = n as u32;
    ok
}

/// Where the thread `th` is now, innermost first: it runs on while its copied stack is walked.
#[cfg(all(windows, target_arch = "x86_64"))]
unsafe fn sampled(proc_h: win::Handle, th: win::Handle) -> Vec<u64> {
    use win::*;
    let mut pcs = Vec::new();
    let mut stack = std::mem::take(&mut COPY.lock().unwrap_or_else(|e| e.into_inner()).1);
    stack.resize(COPIED, 0);
    let mut ctx = Context([0u8; 1232]);
    ctx.0[CTX_FLAGS..CTX_FLAGS + 4].copy_from_slice(&CONTEXT_FULL_AMD64.to_le_bytes());
    if SuspendThread(th) == u32::MAX {
        return pcs;
    }
    let have = GetThreadContext(th, &mut ctx) != 0;
    let rsp = u64::from_le_bytes(ctx.0[CTX_RSP..CTX_RSP + 8].try_into().unwrap());
    let mut got = 0;
    // To the stack's end or as much as is copied: a few large pieces, the last one page by page.
    for piece in [64 * PAGE, 8 * PAGE, PAGE] {
        while have && got + piece <= COPIED {
            let at = rsp + got as u64;
            // To the next page's edge first, so that a piece ends where the stack does.
            let size = piece - (at as usize % PAGE);
            let mut n = 0usize;
            if ReadProcessMemory(proc_h, at, stack.as_mut_ptr().add(got) as *mut _, size, &mut n) == 0 {
                break;
            }
            got += size;
        }
    }
    ResumeThread(th);
    if !have {
        return pcs;
    }
    stack.truncate(got);
    *COPY.lock().unwrap_or_else(|e| e.into_inner()) = (rsp, stack);
    let reg = |off: usize| u64::from_le_bytes(ctx.0[off..off + 8].try_into().unwrap());
    let mut frame: StackFrame64 = std::mem::zeroed();
    frame.pc = Address64 { offset: reg(CTX_RIP), segment: 0, mode: ADDR_MODE_FLAT };
    frame.frame = Address64 { offset: reg(CTX_RBP), segment: 0, mode: ADDR_MODE_FLAT };
    frame.stack = Address64 { offset: reg(CTX_RSP), segment: 0, mode: ADDR_MODE_FLAT };
    for _ in 0..192 {
        let read = read_copy as *const std::ffi::c_void;
        let ok = StackWalk64(IMAGE_FILE_MACHINE_AMD64, proc_h, th, &mut frame, &mut ctx, read, Some(SymFunctionTableAccess64), Some(SymGetModuleBase64), std::ptr::null());
        if ok == 0 || frame.pc.offset == 0 {
            break;
        }
        pcs.push(frame.pc.offset);
    }
    pcs
}

/// The function the place `at` lies in, as `<module>!<symbol>`. A program built without debug information names only the functions its
/// parts call in each other, and the nearest name before a place may be another function's: the program's own table of functions tells
/// where this one starts, and one without a name of its own is written `<module>!?<where it starts>~<the nearest name>`.
#[cfg(all(windows, target_arch = "x86_64"))]
unsafe fn function_at(proc_h: win::Handle, at: u64) -> String {
    use win::*;
    let base = SymGetModuleBase64(proc_h, at);
    let entry = SymFunctionTableAccess64(proc_h, at) as *const u32;
    let start = if entry.is_null() || base == 0 { at } else { base + *entry as u64 };
    let line = frame_line(proc_h, start);
    let line = line.split("  (").next().unwrap_or_default().replace(';', ",").replace(' ', "");
    let (name, past) = line.rsplit_once("+0x").unwrap_or((&line, "0"));
    match name.split_once('!') {
        Some((module, symbol)) if past != "0" && start != at => format!("{module}!?{:x}~{symbol}", start - base),
        _ => name.to_string(),
    }
}

/// The stack of the thread called `who` (none: the main one) `times` times, `every` ms apart: each different one once, and how often
/// it was met.
#[cfg(all(windows, target_arch = "x86_64"))]
unsafe fn sample(proc_h: win::Handle, tids: &[u32], times: usize, every: u64, who: Option<&str>) -> i32 {
    use std::collections::{BTreeMap, HashMap};
    use win::*;
    let open = |tid: u32| OpenThread(THREAD_GET_CONTEXT | THREAD_SUSPEND_RESUME | THREAD_QUERY_LIMITED_INFORMATION, 0, tid);
    let name = |th: Handle| {
        let mut p: *mut u16 = std::ptr::null_mut();
        if GetThreadDescription(th, &mut p) < 0 || p.is_null() {
            return String::new();
        }
        let n = wide(p, 512);
        LocalFree(p as *mut _);
        n
    };
    // The one named so, else the program's first, which the main one is.
    let named = tids.iter().copied().find(|t| {
        let th = open(*t);
        let is = !th.is_null() && name(th) == who.unwrap_or("main");
        CloseHandle(th);
        is
    });
    let Some(tid) = named.or(tids.first().copied().filter(|_| who.is_none())) else {
        eprintln!("hos-stackdump: no thread is called \"{}\"", who.unwrap_or("main"));
        return 1;
    };
    let th = open(tid);
    if th.is_null() {
        eprintln!("hos-stackdump: cannot open thread {tid} (error {})", GetLastError());
        return 1;
    }
    let mut names: HashMap<u64, String> = HashMap::new();
    let mut met: BTreeMap<String, usize> = BTreeMap::new();
    let start = std::time::Instant::now();
    for n in 0..times {
        let due = std::time::Duration::from_millis(every * n as u64);
        std::thread::sleep(due.saturating_sub(start.elapsed()));
        let mut row: Vec<String> = Vec::new();
        for (k, pc) in sampled(proc_h, th).into_iter().enumerate() {
            // A frame further out tells where it goes on, which may be the next function's first byte.
            let at = if k == 0 { pc } else { pc - 1 };
            let function = names.entry(at).or_insert_with(|| function_at(proc_h, at));
            row.push(function.clone());
        }
        row.reverse();
        if !row.is_empty() {
            *met.entry(row.join(";")).or_default() += 1;
        }
    }
    CloseHandle(th);
    println!("hos-stackdump: {} looks at thread {tid} in {:.1} s", met.values().sum::<usize>(), start.elapsed().as_secs_f64());
    met.iter().for_each(|(row, n)| println!("{row} {n}"));
    0
}

/// The file's lines with the addresses in each one's last word (`<address>;<address>`, in hexadecimal, where each call goes on) named:
/// `<module>!<function>|<file>:<line>`. For the notes of who asks for memory (crates/humanity-core/src/heap_sites.rs).
#[cfg(all(windows, target_arch = "x86_64"))]
unsafe fn name_file(proc_h: win::Handle, file: &str) -> i32 {
    let Ok(text) = std::fs::read_to_string(file) else {
        eprintln!("hos-stackdump: cannot read {file}");
        return 1;
    };
    let mut names: std::collections::HashMap<u64, String> = std::collections::HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let Some((told, calls)) = line.rsplit_once(' ').filter(|_| i > 0) else {
            println!("{line}");
            continue;
        };
        let calls = calls.split(';').filter_map(|a| u64::from_str_radix(a, 16).ok()).map(|a| {
            // Where a call goes on may be the next line, or the next function's first byte.
            let named = || {
                let line = frame_line(proc_h, a - 1);
                let place = line.rsplit_once("  (").map_or("", |(_, p)| p.trim_end_matches(')'));
                format!("{}|{}", function_at(proc_h, a - 1), place.replace([' ', ';'], ""))
            };
            names.entry(a).or_insert_with(named).clone()
        });
        println!("{told} {}", calls.collect::<Vec<_>>().join(";"));
    }
    0
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn run(pid: u32, looks: Option<(usize, u64)>, who: Option<&str>, file: Option<&str>) -> i32 {
    use win::*;
    unsafe {
        SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
        let proc_h = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, 0, pid);
        if proc_h.is_null() {
            eprintln!("hos-stackdump: cannot open process {pid} (error {})", GetLastError());
            return 1;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let exe = if QueryFullProcessImageNameW(proc_h, 0, buf.as_mut_ptr(), &mut len) != 0 { String::from_utf16_lossy(&buf[..len as usize]) } else { String::new() };
        // Symbols from the program's own folder only: never _NT_SYMBOL_PATH, never a server.
        let folder = exe.rsplit_once('\\').map(|(d, _)| d.to_string()).unwrap_or_default();
        let search = to_wide(&folder);
        SymSetOptions(SYMOPT_UNDNAME | SYMOPT_DEFERRED_LOADS | SYMOPT_LOAD_LINES | SYMOPT_FAIL_CRITICAL_ERRORS | SYMOPT_NO_PROMPTS);
        let sym_ok = SymInitializeW(proc_h, search.as_ptr(), 1) != 0;
        let tids = thread_ids(pid);
        if looks.is_some() || file.is_some() {
            let code = match (file, looks) {
                (Some(file), _) => name_file(proc_h, file),
                (None, looks) => looks.map_or(1, |(times, every)| sample(proc_h, &tids, times, every, who)),
            };
            if sym_ok {
                SymCleanup(proc_h);
            }
            CloseHandle(proc_h);
            return code;
        }
        println!("hos-stackdump: process {pid} ({exe}), {} thread(s){}", tids.len(), if sym_ok { "" } else { "; symbols could not be loaded, addresses only" });
        for tid in tids {
            let (name, lines) = thread_report(proc_h, tid);
            println!();
            println!("thread {tid} \"{name}\":");
            for l in lines {
                println!("{l}");
            }
        }
        if sym_ok {
            SymCleanup(proc_h);
        }
        CloseHandle(proc_h);
    }
    0
}

#[cfg(not(all(windows, target_arch = "x86_64")))]
fn run(_pid: u32, _looks: Option<(usize, u64)>, _who: Option<&str>, _file: Option<&str>) -> i32 {
    eprintln!("hos-stackdump: x86-64 Windows only");
    1
}

fn main() {
    let pid = match std::env::args().nth(1).and_then(|a| a.parse::<u32>().ok()) {
        Some(p) => p,
        None => {
            eprintln!("usage: hos-stackdump <pid> [--sample <how many> [--every <ms>] [--thread <its name>] | --name <file>]");
            std::process::exit(2);
        }
    };
    let args: Vec<String> = std::env::args().collect();
    let word = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).map(String::as_str);
    let of = |flag: &str| word(flag)?.parse::<u64>().ok();
    std::process::exit(run(pid, of("--sample").map(|n| (n as usize, of("--every").unwrap_or(10))), word("--thread"), word("--name")));
}
