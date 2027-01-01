//! Simulates a runner that maps the title itself (cnf) and checks that the patch still attaches.
//! Usage: cnf_sim <winmm.dll path> <rx|rwx|bad> <hash hex>
//! Exit code: 0 = Turkish text served, 2 = original text served.
use std::ffi::{CStr, c_void};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(n: *const u16) -> *mut c_void;
    fn VirtualAlloc(a: *const c_void, s: usize, t: u32, p: u32) -> *mut c_void;
    fn VirtualProtect(a: *const c_void, s: usize, p: u32, o: *mut u32) -> i32;
}

const BASE: usize = 0x1_4000_0000;
const CALL: usize = BASE + 0x375_8453;
const FIND: usize = BASE + 0x4F_FE10;
static ENGLISH: &CStr = c"ORIGINAL ENGLISH";

unsafe extern "system" fn get_text(_: *const c_void, _: u8, out: *mut u8) -> u8 {
    unsafe { *(out.add(0x18) as *mut *const i8) = ENGLISH.as_ptr() };
    1
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let hash = u32::from_str_radix(&a[3], 16).unwrap();
    let vtable = [get_text as *const () as usize; 8];
    let entry = [vtable.as_ptr() as usize, 0];
    unsafe {
        let dll: Vec<u16> = a[1].encode_utf16().chain(Some(0)).collect();
        assert!(!LoadLibraryW(dll.as_ptr()).is_null(), "DLL did not load");
        std::thread::sleep(std::time::Duration::from_millis(100));

        let rwx = a[2] == "rwx";
        let p = VirtualAlloc(BASE as _, 0x5F4_1000, 0x3000, if rwx { 0x40 } else { 0x04 });
        assert_eq!(p as usize, BASE, "preferred base is taken");

        // FindInBank: the real first 16 bytes, then `return entry`.
        let mut f = vec![
            0x56, 0x48, 0x83, 0xEC, 0x20, 0x89, 0xC8, 0xF7, 0xD0, 0xA9, 0xFF, 0xFF, 0x3F, 0x00, 0x0F,
            0x84, 0, 0, 0, 0, 0x48, 0xB8,
        ];
        f.extend((entry.as_ptr() as u64).to_le_bytes());
        f.extend([0x48, 0x83, 0xC4, 0x20, 0x5E, 0xC3]);
        if a[2] == "bad" {
            f[3] = 0xED;
        }
        std::ptr::copy_nonoverlapping(f.as_ptr(), FIND as *mut u8, f.len());
        // Caller: sub rsp,28h / call FindInBank / add rsp,28h / ret.
        let c = [
            0x48u8, 0x83, 0xEC, 0x28, 0xE8, 0xB8, 0x79, 0xDA, 0xFC, 0x48, 0x83, 0xC4, 0x28, 0xC3,
        ];
        std::ptr::copy_nonoverlapping(c.as_ptr(), (CALL - 4) as *mut u8, c.len());
        if !rwx {
            let mut old = 0;
            assert!(VirtualProtect(BASE as _, 0x5F4_1000, 0x20, &mut old) != 0);
        }
        // cnf's own log shows about 30 ms between its last loader step and the title running.
        std::thread::sleep(std::time::Duration::from_millis(30));
        if a[2] == "bad" {
            std::process::exit(if *((CALL + 1) as *const u32) == 0xFCDA_79B8 { 0 } else { 1 });
        }

        let call: unsafe extern "system" fn(u32, u32) -> *const c_void = std::mem::transmute(CALL - 4);
        let e = call(0, hash);
        let get: unsafe extern "system" fn(*const c_void, u8, *mut u8) -> u8 =
            std::mem::transmute(*(*(e as *const *const usize)).add(1));
        let mut out = [0u64; 8];
        get(e, 0, out.as_mut_ptr().cast());
        let text = CStr::from_ptr(out[3] as *const i8).to_string_lossy().into_owned();
        println!("{text}");
        std::process::exit(if text == ENGLISH.to_string_lossy() { 2 } else { 0 });
    }
}
