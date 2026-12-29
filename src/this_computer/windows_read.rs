//! Windows' own answers to what this computer is (this_computer/mod.rs): the processor's and the
//! system's names from the registry, the drives, the screens from the display configuration, and
//! what is plugged in from the device list Device Manager shows. All of it is asked, none of it
//! changed; no device is opened.
//!
//! A DEVICE'S OWN NAME IS OFTEN A STEP UP. A keyboard is listed as "HID Keyboard Device"; what its
//! maker calls it is what the plug itself reported, kept on the device's parent. [`product`] climbs
//! there, no further than the thing itself: above a laptop's own keyboard are only the computer's
//! chips. One mouse or keyboard is listed several times (its extra buttons are a keyboard of their
//! own), all in one container, so each container counts once a kind.

use humanity_core::platform::registry::{self, Root, View};
use windows::core::{GUID, PCWSTR};
use windows::Win32::Devices::DeviceAndDriverInstallation::{CM_Get_DevNode_PropertyW, CM_Get_Device_IDW, CM_Get_Parent, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsW, CR_SUCCESS, DIGCF_PRESENT, SP_DEVINFO_DATA};
use windows::Win32::Devices::Display::{DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QueryDisplayConfig, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE, DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_TARGET_DEVICE_NAME, QDC_ONLY_ACTIVE_PATHS};
use windows::Win32::Devices::Properties::{DEVPROPTYPE, DEVPROP_TYPE_GUID, DEVPROP_TYPE_STRING, DEVPROP_TYPE_STRING_LIST};
use windows::Win32::Foundation::{DEVPROPKEY, ERROR_SUCCESS};
use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};

use super::{DeviceKind, Drive, Found, Screen};

const VERSION: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
const PRINTERS: &str = r"SYSTEM\CurrentControlSet\Control\Print\Printers";
const PROCESSOR: &str = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";

pub(super) fn processor() -> Option<String> {
    registry::open(Root::LocalMachine, PROCESSOR)?.string("ProcessorNameString")
}

/// "Windows 11 Home, 24H2". Windows 11 still writes "Windows 10" as its name there; its build
/// number, 22000 or more, tells.
pub(super) fn system() -> Option<String> {
    let key = registry::open_view(Root::LocalMachine, VERSION, View::Bits64)?;
    let build = key.string("CurrentBuild").and_then(|b| b.trim().parse().ok()).unwrap_or(0);
    Some(super::windows_name(&key.string("ProductName")?, build, key.string("DisplayVersion").as_deref()))
}

/// The memory this computer was sold with, as its maker wrote it down.
pub(super) fn memory_sold_mb() -> Option<u64> {
    let mut kb = 0u64;
    // SAFETY: the number is ours.
    unsafe { windows::Win32::System::SystemInformation::GetPhysicallyInstalledSystemMemory(&mut kb) }.ok()?;
    Some(kb >> 10).filter(|m| *m > 0)
}

/// Run `f` with Windows' own "There is no disk in the drive" window off for this thread.
fn with_no_disk_window<T>(f: impl FnOnce() -> T) -> T {
    #[link(name = "kernel32")]
    extern "system" {
        fn SetThreadErrorMode(new: u32, old: *mut u32) -> i32;
    }
    const FAIL_CRITICAL_ERRORS: u32 = 1; // SEM_FAILCRITICALERRORS
    let mut before = 0u32;
    // SAFETY: plain calls that set and put back this thread's own error mode; the number is ours.
    let set = unsafe { SetThreadErrorMode(FAIL_CRITICAL_ERRORS, &mut before) } != 0;
    let out = f();
    if set {
        unsafe { SetThreadErrorMode(before, std::ptr::null_mut()) };
    }
    out
}

/// The fixed and removable drives with a letter; a network drive is another computer's.
pub(super) fn drives() -> Vec<Drive> {
    with_no_disk_window(drives_now)
}

fn drives_now() -> Vec<Drive> {
    const REMOVABLE: u32 = 2;
    const FIXED: u32 = 3;
    let system = std::env::var("SystemDrive").unwrap_or_default();
    // SAFETY: no arguments; a bit for each letter.
    let letters = unsafe { GetLogicalDrives() };
    let mut out = Vec::new();
    for (_, letter) in ('A'..='Z').enumerate().filter(|(i, _)| letters & (1 << i) != 0) {
        let root: Vec<u16> = format!("{letter}:\\\0").encode_utf16().collect();
        let root = PCWSTR(root.as_ptr());
        // SAFETY: `root` is NUL-terminated and lives across each call; the numbers are ours.
        unsafe {
            if ![REMOVABLE, FIXED].contains(&GetDriveTypeW(root)) {
                continue;
            }
            let (mut free, mut total) = (0u64, 0u64);
            // An empty card reader has a letter and no disk.
            if GetDiskFreeSpaceExW(root, Some(&mut free), Some(&mut total), None).is_err() || total == 0 {
                continue;
            }
            let mut name = [0u16; 261];
            let _ = GetVolumeInformationW(root, Some(&mut name), None, None, None, None);
            let place = format!("{letter}:");
            out.push(Drive { system: place.eq_ignore_ascii_case(&system), place, name: Some(text(&name)).filter(|n| !n.is_empty()), free_mb: free >> 20, total_mb: total >> 20 });
        }
    }
    out
}

/// The screens in use: each one's name (when it says one), its size and how often it draws.
pub(super) fn screens() -> Vec<Screen> {
    let (mut n_paths, mut n_modes) = (0u32, 0u32);
    // SAFETY: the two counts are ours, and the arrays below have the room those counts ask for.
    let (paths, modes) = unsafe {
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut n_paths, &mut n_modes) != ERROR_SUCCESS {
            return Vec::new();
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); n_paths as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); n_modes as usize];
        if QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut n_paths, paths.as_mut_ptr(), &mut n_modes, modes.as_mut_ptr(), None) != ERROR_SUCCESS {
            return Vec::new();
        }
        paths.truncate(n_paths as usize);
        modes.truncate(n_modes as usize);
        (paths, modes)
    };
    let mut out = Vec::new();
    for p in &paths {
        // SAFETY: asked for active paths only, whose source's place in `modes` this is; a source
        // mode is read only when the entry says it is one.
        let source = unsafe { modes.get(p.sourceInfo.Anonymous.modeInfoIdx as usize).filter(|m| m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE).map(|m| m.Anonymous.sourceMode) };
        let Some(source) = source else { continue };
        let mut name = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
        name.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
        name.header.size = std::mem::size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32;
        name.header.adapterId = p.targetInfo.adapterId;
        name.header.id = p.targetInfo.id;
        // SAFETY: the header names this struct's kind and size, as the call requires.
        let named = unsafe { DisplayConfigGetDeviceInfo(&mut name.header) } == 0;
        let rate = p.targetInfo.refreshRate;
        out.push(Screen {
            name: Some(text(&name.monitorFriendlyDeviceName)).filter(|n| named && !n.is_empty()),
            width: source.width,
            height: source.height,
            hz: (rate.Denominator > 0).then(|| (rate.Numerator as f64 / rate.Denominator as f64).round() as u32).filter(|h| *h > 1),
        });
    }
    out
}

/// Windows' classes of device, each with the kind it is here.
const CLASSES: [(GUID, Class); 8] = [
    (GUID::from_u128(0x4d36e96b_e325_11ce_bfc1_08002be10318), Class::Is(DeviceKind::Keyboard)),
    (GUID::from_u128(0x4d36e96f_e325_11ce_bfc1_08002be10318), Class::Is(DeviceKind::Mouse)),
    (GUID::from_u128(0xd61ca365_5af4_4486_998b_9db734c6ca3b), Class::Is(DeviceKind::Controller)),
    (GUID::from_u128(0x05f5cfe2_4733_4950_a6bb_07aad01a3a84), Class::Is(DeviceKind::Controller)),
    (GUID::from_u128(0x745a17a0_74d3_11d0_b6fe_00a0c90f57da), Class::Input),
    (GUID::from_u128(0xc166523c_fe0c_4a94_a586_f1a80cfbbf3e), Class::Sound),
    (GUID::from_u128(0xca3e7ab9_b4c3_4ae6_8251_579ef933890f), Class::Is(DeviceKind::Camera)),
    (GUID::from_u128(0x6bdd1fc6_810f_11d0_bec7_08002be2092f), Class::Picture),
];

#[derive(Clone, Copy)]
enum Class {
    Is(DeviceKind),
    /// Every input device there is; the game controllers among them say so by their usage.
    Input,
    /// A place sound comes out or goes in; its id says which.
    Sound,
    /// Cameras of the older kind, and scanners.
    Picture,
}

const FRIENDLY: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 14);
const DESCRIPTION: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 2);
const HARDWARE_IDS: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 3);
const SERVICE: DEVPROPKEY = key(0xa45c254e_df1c_4efd_8020_67d146a850e0, 6);
/// What the device itself said it is when it was plugged in.
const REPORTED: DEVPROPKEY = key(0x540b947e_8b40_45bc_a8a2_6a0b894cbda2, 4);
/// The one physical thing a device is a part of.
const CONTAINER: DEVPROPKEY = key(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c, 2);

const fn key(fmtid: u128, pid: u32) -> DEVPROPKEY {
    DEVPROPKEY { fmtid: GUID::from_u128(fmtid), pid }
}

/// What is plugged in, as found: each with its container, so the same thing listed twice is one.
pub(super) fn devices() -> Vec<Found> {
    let mut out = Vec::new();
    for (class, what) in CLASSES {
        // SAFETY: a class of ours; the list is given back below.
        let Ok(list) = (unsafe { SetupDiGetClassDevsW(Some(&class), PCWSTR::null(), None, DIGCF_PRESENT) }) else { continue };
        for i in 0..512 {
            let mut d = SP_DEVINFO_DATA { cbSize: std::mem::size_of::<SP_DEVINFO_DATA>() as u32, ..Default::default() };
            // SAFETY: `d` is ours, its size set as the call requires.
            if unsafe { SetupDiEnumDeviceInfo(list, i, &mut d) }.is_err() {
                break;
            }
            let dev = d.DevInst;
            let kind = match what {
                Class::Is(kind) => kind,
                // Usage page 1: a joystick is 4, a gamepad 5.
                Class::Input if string(dev, &HARDWARE_IDS).is_some_and(|ids| ids.contains("UP:0001_U:0005") || ids.contains("UP:0001_U:0004")) => DeviceKind::Controller,
                Class::Input => continue,
                Class::Sound if id(dev).to_uppercase().contains("{0.0.0.") => DeviceKind::Speaker,
                Class::Sound if id(dev).to_uppercase().contains("{0.0.1.") => DeviceKind::Microphone,
                Class::Sound => continue,
                Class::Picture if string(dev, &SERVICE).is_some_and(|s| s.eq_ignore_ascii_case("usbvideo")) => DeviceKind::Camera,
                Class::Picture => continue,
            };
            let own = string(dev, &FRIENDLY).or_else(|| string(dev, &DESCRIPTION)).unwrap_or_default();
            // The input devices' own names are Windows' ("HID-compliant mouse"); the rest say theirs.
            let name = match kind {
                DeviceKind::Keyboard | DeviceKind::Mouse | DeviceKind::Controller => product(dev).unwrap_or(own),
                DeviceKind::Speaker | DeviceKind::Microphone => super::plain_sound(&own),
                _ => own,
            };
            out.push(Found { kind, name, container: container(dev), part: super::part_of(&id(dev)), port: None });
        }
        // SAFETY: the list this loop opened, given back once.
        let _ = unsafe { SetupDiDestroyDeviceInfoList(list) };
    }
    if let Some(printers) = registry::open_view(Root::LocalMachine, PRINTERS, View::Bits64) {
        for name in printers.subkeys() {
            let port = printers.open(&name).and_then(|k| k.string("Port"));
            out.push(Found { kind: DeviceKind::Printer, name, container: None, part: 0, port });
        }
    }
    out
}

/// What the thing `dev` is a part of called itself when it was plugged in: its own report, or the
/// nearest one above it. Climbing stops at the socket it is plugged into, and at the computer's own
/// chips: a laptop's keyboard and touchpad are on one, whose name ("PCI Device") is not theirs.
fn product(dev: u32) -> Option<String> {
    let mut here = dev;
    for _ in 0..5 {
        let at = id(here).to_uppercase();
        if ["PCI\\", "ACPI\\", "ROOT\\", "HTREE\\"].iter().any(|own| at.starts_with(own)) {
            return None;
        }
        if string(here, &SERVICE).is_some_and(|s| s.to_lowercase().contains("hub")) {
            return None;
        }
        // Over Bluetooth the name is the friendly one, on the device itself.
        let bluetooth = at.starts_with("BTH");
        let name = if bluetooth { string(here, &FRIENDLY) } else { string(here, &REPORTED) };
        if name.is_some() {
            return name;
        }
        let mut up = 0u32;
        // SAFETY: `up` is ours; `here` is a device the system gave us.
        if unsafe { CM_Get_Parent(&mut up, here, 0) } != CR_SUCCESS {
            return None;
        }
        here = up;
    }
    None
}

/// A device's own id ("HID\VID_046D&PID_C31C\6&...").
fn id(dev: u32) -> String {
    let mut buf = [0u16; 400];
    // SAFETY: the buffer is ours and longer than the longest id (200 characters).
    match unsafe { CM_Get_Device_IDW(dev, &mut buf, 0) } {
        CR_SUCCESS => text(&buf),
        _ => String::new(),
    }
}

fn container(dev: u32) -> Option<String> {
    let bytes = property(dev, &CONTAINER, &[DEVPROP_TYPE_GUID])?;
    let b: [u8; 16] = bytes.get(..16)?.try_into().ok()?;
    let n = u128::from_le_bytes(b);
    // All zeroes, and the computer's own container, group nothing.
    const COMPUTER: u128 = u128::from_le_bytes([0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]);
    (n != 0 && n != COMPUTER).then(|| format!("{n:x}"))
}

/// A device's words for `key`, one line (a list's joined by a space). `None` when it has none.
fn string(dev: u32, key: &DEVPROPKEY) -> Option<String> {
    let bytes = property(dev, key, &[DEVPROP_TYPE_STRING, DEVPROP_TYPE_STRING_LIST])?;
    let wide: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let said: Vec<String> = wide.split(|c| *c == 0).filter(|p| !p.is_empty()).map(String::from_utf16_lossy).collect();
    Some(said.join(" ").trim().to_string()).filter(|s| !s.is_empty())
}

fn property(dev: u32, key: &DEVPROPKEY, kinds: &[DEVPROPTYPE]) -> Option<Vec<u8>> {
    let mut buf = vec![0u8; 4096];
    let (mut kind, mut size) = (DEVPROPTYPE::default(), buf.len() as u32);
    // SAFETY: the buffer is ours and `size` is its length; a longer answer is refused, not cut.
    let ok = unsafe { CM_Get_DevNode_PropertyW(dev, key, &mut kind, Some(buf.as_mut_ptr()), &mut size, 0) } == CR_SUCCESS;
    buf.truncate(size as usize);
    (ok && kinds.contains(&kind)).then_some(buf)
}

/// The text before the first NUL.
fn text(buf: &[u16]) -> String {
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end]).trim().to_string()
}

