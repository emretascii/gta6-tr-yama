//! `winmm.dll` drop-in proxy for GTA VI (VIctory) offline Turkish localization (`gta6-tr-yama`).
//!
//! - Zero modifications to `victory.exe` or `game_scarlett_master.exe`.
//! - Transparently forwards all 180 standard Windows `winmm.dll` exports to `%SystemRoot%\System32\winmm.dll`.
//! - Uses `ntdll!LdrRegisterDllNotification` (zero polling, zero loader-lock deadlock) to catch
//!   `game_scarlett_master.exe` the exact moment VIctory maps it, before title code starts.

mod hook;
pub mod patch;
mod win32;

use std::ffi::c_void;
use std::sync::Once;

use win32::{
    BOOL, DLL_PROCESS_ATTACH, DisableThreadLibraryCalls, GetModuleHandleW, GetProcAddress,
    GetSystemDirectoryW, HMODULE, LDR_DLL_NOTIFICATION_DATA, LDR_DLL_NOTIFICATION_REASON_LOADED,
    LdrRegisterDllNotificationFn, LoadLibraryW, wide,
};

include!(concat!(env!("OUT_DIR"), "/winmm_proxy_gen.rs"));

static INIT_REAL_WINMM: Once = Once::new();

/// Lazily loads the real `%SystemRoot%\System32\winmm.dll` outside `DllMain` and populates all 180 thunks.
#[unsafe(no_mangle)]
pub extern "system" fn winmm_ensure_loaded() {
    INIT_REAL_WINMM.call_once(|| unsafe {
        let mut sys_dir = [0u16; 512];
        let n = GetSystemDirectoryW(sys_dir.as_mut_ptr(), sys_dir.len() as u32) as usize;
        let path: Vec<u16> = if n > 0 && n < sys_dir.len() - 16 {
            let mut v = sys_dir[..n].to_vec();
            if *v.last().unwrap_or(&0) != b'\\' as u16 {
                v.push(b'\\' as u16);
            }
            v.extend("winmm.dll\0".encode_utf16());
            v
        } else {
            wide("C:\\Windows\\System32\\winmm.dll")
        };

        let real = LoadLibraryW(path.as_ptr());
        if real.is_null() {
            return;
        }
        for (i, name) in WINMM_EXPORT_NAMES.iter().enumerate() {
            let p = GetProcAddress(real, name.as_ptr()) as usize;
            let dst = std::ptr::addr_of_mut!(WINMM_PROCS) as *mut usize;
            std::ptr::write_volatile(dst.add(i), p);
        }
    });
}

unsafe extern "system" fn on_dll_notification(
    reason: u32,
    data: *const LDR_DLL_NOTIFICATION_DATA,
    _ctx: *mut c_void,
) {
    if reason != LDR_DLL_NOTIFICATION_REASON_LOADED || data.is_null() {
        return;
    }
    unsafe {
        let loaded = &(*data).Loaded;
        if !loaded.DllBase.is_null() && loaded.SizeOfImage > 0x0500_0000 {
            let _ = hook::try_install_on_module(loaded.DllBase as usize, loaded.SizeOfImage as usize);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn DllMain(hinst: HMODULE, reason: u32, _reserved: *mut c_void) -> BOOL {
    if reason == DLL_PROCESS_ATTACH {
        hook::set_dll_module(hinst);
        unsafe {
            DisableThreadLibraryCalls(hinst);
            let ntdll = GetModuleHandleW(wide("ntdll.dll").as_ptr());
            if !ntdll.is_null() {
                let proc = GetProcAddress(ntdll, b"LdrRegisterDllNotification\0".as_ptr());
                if !proc.is_null() {
                    let register: LdrRegisterDllNotificationFn = std::mem::transmute(proc);
                    let mut cookie: *mut c_void = std::ptr::null_mut();
                    let _ = register(0, on_dll_notification, std::ptr::null_mut(), &mut cookie);
                }
            }
        }
    }
    1
}
