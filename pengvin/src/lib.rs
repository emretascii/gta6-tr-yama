//! GTA VI (`game_scarlett_master.exe` v1.0.2.1) PengVIn (yerel Linux portu)
//! çevrimdışı Türkçe yama yükleyicisi.
//!
//! `fwTextDatabase::FindInBank` çağrı noktasına (`+0x3758453` -> `+0x04FFE10`)
//! PengVIn `stage_call` kancası kurar ve dönen `CTextEntry*` yapısının `+0x08`
//! metin işaretçisini arenadaki NUL sonlu Türkçe metne yönlendirir.
//!
//! `CTextEntry + 0x08` yöntemi için 58zara'ya teşekkürler:
//! https://github.com/58zara/pengvin-turkce-yama (MIT)

#[path = "../../src/patch.rs"]
#[allow(dead_code)]
mod patch;

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::{align_of, offset_of, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::ptr;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use patch::Config;

/// `game_scarlett_master.exe` v1.0.2.1 doğrulanan RVA'ları ve beklenen baytlar.
const CALL_SITE_RVA: usize = 0x0375_8453;
const FIND_IN_BANK_RVA: usize = 0x004F_FE10;
const EXPECTED_CALL: [u8; 5] = [0xE8, 0xB8, 0x79, 0xDA, 0xFC];
const EXPECTED_FIND: [u8; 16] = [
    0x56, 0x48, 0x83, 0xEC, 0x20, 0x89, 0xC8, 0xF7,
    0xD0, 0xA9, 0xFF, 0xFF, 0x3F, 0x00, 0x0F, 0x84,
];

const PENGVIN_ABI_VERSION: u32 = 1;
const HOST_MIN_SIZE: u32 = 720;
const HOST_LOG_MIN_SIZE: u32 = 80;

const LOG_ERROR: u8 = 0;
#[allow(dead_code)]
const LOG_WARN: u8 = 1;
const LOG_INFO: u8 = 2;

/// PengVIn mod ABI v1 UTF-8 dilimi.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Utf8 {
    pub data: *const u8,
    pub len: usize,
}

/// PengVIn kanca geri çağrılarına geçirilen x86-64 yazmaç çerçevesi (0x190 bayt).
#[repr(C)]
pub struct Regs {
    pub xmm: [[u64; 2]; 16],
    pub rsp: u64,
    pub r15: u64,
    pub r14: u64,
    pub r13: u64,
    pub r12: u64,
    pub rbp: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rbx: u64,
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rax: u64,
    pub flags: u64,
    pub ret: u64,
}

pub type Cb = unsafe extern "C" fn(user: usize, regs: *mut Regs);
pub type LogFn = unsafe extern "C" fn(ctx: usize, level: u8, msg: Utf8);
pub type MemReadFn = unsafe extern "C" fn(addr: usize, out: *mut u8, len: usize) -> bool;
pub type StageCallFn = unsafe extern "C" fn(
    ctx: usize,
    site: usize,
    target: usize,
    before: Option<Cb>,
    after: Option<Cb>,
    user: usize,
    gate: *const u64,
    skippable: bool,
) -> bool;

/// PengVIn bellek arayüzü (56 bayt; yalnızca `read` kullanılır).
#[repr(C)]
pub struct Memory {
    pub read: Option<MemReadFn>,
    _opaque: [usize; 6],
}

/// PengVIn kanca arayüzü (64 bayt).
#[repr(C)]
pub struct Hooks {
    pub ctx: usize,
    pub stage_patch: usize,
    pub stage_entry: usize,
    pub stage_call: Option<StageCallFn>,
    _opaque: [usize; 4],
}

/// PengVIn mod ABI v1 Host tablosu (720 bayt, x86-64 System V).
#[repr(C)]
pub struct Host {
    pub abi_version: u32,
    pub size: u32,
    pub title_base: usize,
    pub title_image_size: u32,
    pub title_timestamp: u32,
    pub mod_id: Utf8,
    pub data_dir: Utf8,
    pub ctx: usize,
    pub log: Option<LogFn>,
    pub toast: usize,
    _opaque1: [u8; 168],
    pub memory: Memory,
    pub hooks: Hooks,
    _opaque2: [u8; 336],
    pub mod_dir: Utf8,
}

// ABI ofset ve boyut güvenceleri (gerçek PengVIn v1 başlığıyla ölçülen değerler).
const _: () = {
    assert!(size_of::<Utf8>() == 16);
    assert!(size_of::<Memory>() == 56);
    assert!(offset_of!(Memory, read) == 0);
    assert!(size_of::<Hooks>() == 64);
    assert!(offset_of!(Hooks, ctx) == 0);
    assert!(offset_of!(Hooks, stage_patch) == 8);
    assert!(offset_of!(Hooks, stage_entry) == 16);
    assert!(offset_of!(Hooks, stage_call) == 24);
    assert!(size_of::<Host>() == 720);
    assert!(offset_of!(Host, abi_version) == 0);
    assert!(offset_of!(Host, size) == 4);
    assert!(offset_of!(Host, title_base) == 8);
    assert!(offset_of!(Host, title_image_size) == 16);
    assert!(offset_of!(Host, title_timestamp) == 20);
    assert!(offset_of!(Host, mod_id) == 24);
    assert!(offset_of!(Host, data_dir) == 40);
    assert!(offset_of!(Host, ctx) == 56);
    assert!(offset_of!(Host, log) == 64);
    assert!(offset_of!(Host, toast) == 72);
    assert!(offset_of!(Host, memory) == 248);
    assert!(offset_of!(Host, hooks) == 304);
    assert!(offset_of!(Host, mod_dir) == 704);
    assert!(size_of::<Regs>() == 0x190);
    assert!(offset_of!(Regs, xmm) == 0);
    assert!(offset_of!(Regs, rsp) == 256);
    assert!(offset_of!(Regs, rdx) == 360);
    assert!(offset_of!(Regs, rcx) == 368);
    assert!(offset_of!(Regs, rax) == 376);
    assert!(offset_of!(Regs, flags) == 384);
    assert!(offset_of!(Regs, ret) == 392);
};

struct PatchState {
    title_base: usize,
    title_end: usize,
    log_ctx: usize,
    log_fn: Option<LogFn>,
    log_enabled: bool,
    first_logged: AtomicBool,
    /// İşlem ömrü boyunca sabit kalan NUL sonlu UTF-8 çeviri arenası.
    arena: Box<[u8]>,
    /// `u32 metin hash -> arena bayt ofseti`.
    offsets: HashMap<u32, u32>,
}

impl PatchState {
    #[inline]
    fn lookup_ptr(&self, hash: u32) -> Option<usize> {
        let &off = self.offsets.get(&hash)?;
        // SAFETY: `off`, `load_all_tsv_arena` tarafından `arena` içinde geçerli NUL sonlu ofset olarak üretildi.
        Some(unsafe { self.arena.as_ptr().add(off as usize) } as usize)
    }
}

static STATE: OnceLock<PatchState> = OnceLock::new();

thread_local! {
    static PENDING_HASH: Cell<Option<u32>> = const { Cell::new(None) };
}

fn log_raw(ctx: usize, log_fn: Option<LogFn>, level: u8, msg: &str) {
    if let Some(f) = log_fn {
        let utf8 = Utf8 {
            data: msg.as_ptr(),
            len: msg.len(),
        };
        // SAFETY: `utf8` çağrı süresince geçerli UTF-8 baytlarına işaret eder.
        unsafe { f(ctx, level, utf8) };
    }
}

fn log_error(host: &Host, msg: &str) {
    log_raw(host.ctx, host.log, LOG_ERROR, msg);
}

fn log_info(host: &Host, enabled: bool, msg: &str) {
    if enabled {
        log_raw(host.ctx, host.log, LOG_INFO, msg);
    }
}

/// `Utf8` dilimini güvenli biçimde `&str`'ye çevirir; null veya geçersiz UTF-8 ise `None`.
unsafe fn utf8_to_str<'a>(u: Utf8) -> Option<&'a str> {
    if u.data.is_null() || u.len == 0 {
        return None;
    }
    // SAFETY: PengVIn host geçerli bellek ve uzunluk sağlar.
    let bytes = unsafe { std::slice::from_raw_parts(u.data, u.len) };
    std::str::from_utf8(bytes).ok()
}

/// Oyun görüntüsünün v1.0.2.1 baytlarını `memory.read` ile doğrular.
fn verify_game_bytes(host: &Host) -> Option<usize> {
    let image_size = host.title_image_size as usize;
    if host.title_base == 0 {
        return None;
    }
    let title_end = host.title_base.checked_add(image_size)?;
    if image_size < CALL_SITE_RVA + EXPECTED_CALL.len()
        || image_size < FIND_IN_BANK_RVA + EXPECTED_FIND.len()
    {
        return None;
    }
    let read_fn = host.memory.read?;
    let mut call_buf = [0u8; EXPECTED_CALL.len()];
    let mut find_buf = [0u8; EXPECTED_FIND.len()];
    let ok_call = unsafe {
        read_fn(
            host.title_base + CALL_SITE_RVA,
            call_buf.as_mut_ptr(),
            call_buf.len(),
        )
    };
    let ok_find = unsafe {
        read_fn(
            host.title_base + FIND_IN_BANK_RVA,
            find_buf.as_mut_ptr(),
            find_buf.len(),
        )
    };
    if ok_call && ok_find && call_buf == EXPECTED_CALL && find_buf == EXPECTED_FIND {
        Some(title_end)
    } else {
        None
    }
}

/// `before` geri çağrısı: `rdx` alt 32 bitindeki metin hash'ini iş parçacığı yerel hücresine yazar.
#[inline]
fn record_before(regs: *mut Regs) {
    if regs.is_null() {
        return;
    }
    // SAFETY: Kanca çağrısı geçerli `Regs` işaretçisi verir.
    let hash = (unsafe { (*regs).rdx } & 0xFFFF_FFFF) as u32;
    let _ = PENDING_HASH.try_with(|cell| cell.set(Some(hash)));
}

/// `after` geri çağrısı: `CTextEntry*` (+0x08) metin işaretçisini Türkçe arena işaretçisiyle değiştirir.
unsafe fn apply_after(state: &PatchState, regs: *mut Regs) {
    let Some(hash) = PENDING_HASH.try_with(Cell::take).ok().flatten() else {
        return;
    };
    if regs.is_null() {
        return;
    }
    // SAFETY: Kanca çağrısı geçerli `Regs` işaretçisi verir.
    let entry_addr = unsafe { (*regs).rax as usize };
    if entry_addr == 0 || (entry_addr & (align_of::<usize>() - 1)) != 0 {
        return;
    }
    let Some(tr_ptr) = state.lookup_ptr(hash) else {
        return;
    };

    // CTextEntry vtable'ı oyun görüntüsü [title_base, title_end) aralığında değilse dokunma.
    // SAFETY: `entry_addr` hizalı ve null olmayan `CTextEntry*`.
    let vtable = unsafe { *(entry_addr as *const usize) };
    if vtable < state.title_base || vtable >= state.title_end {
        return;
    }

    // +0x08 yöntemi için 58zara'ya teşekkürler (https://github.com/58zara/pengvin-turkce-yama, MIT).
    // Yalnızca rax+8 metin işaretçisini değiştir; vtable ve rax olduğu gibi kalır.
    let Some(text_slot_addr) = entry_addr.checked_add(8) else {
        return;
    };
    // SAFETY: `text_slot_addr` 8 bayt hizalı ve `CTextEntry` içindeki metin işaretçisi alanıdır.
    let text_slot = unsafe { AtomicUsize::from_ptr(text_slot_addr as *mut usize) };
    if text_slot.load(Ordering::Relaxed) != tr_ptr {
        text_slot.store(tr_ptr, Ordering::Relaxed);
        if state.log_enabled
            && state
                .first_logged
                .compare_exchange(false, true, Ordering::Relaxed, Ordering::Relaxed)
                .is_ok()
        {
            log_raw(
                state.log_ctx,
                state.log_fn,
                LOG_INFO,
                "[gta6-tr-yama] ilk Türkçe çeviri uygulandı",
            );
        }
    }
}

unsafe extern "C" fn on_find_before(_user: usize, regs: *mut Regs) {
    record_before(regs);
}

unsafe extern "C" fn on_find_after(_user: usize, regs: *mut Regs) {
    if let Some(state) = STATE.get() {
        // SAFETY: `state` işlem ömrü boyunca sabit, `regs` PengVIn tarafından sağlanır.
        unsafe { apply_after(state, regs) };
    }
}

/// `pengvin_mod_entry` mantığının test edilebilir çekirdeği.
unsafe fn init_mod(host_ptr: *const Host, state_slot: &OnceLock<PatchState>) -> bool {
    if host_ptr.is_null() {
        return false;
    }

    // Host boyutu 720'den küçük olabileceği için önce yalnızca ilk 8 baytı ham işaretçiyle oku.
    let abi_version = unsafe { ptr::addr_of!((*host_ptr).abi_version).read() };
    let size = unsafe { ptr::addr_of!((*host_ptr).size).read() };
    if abi_version != PENGVIN_ABI_VERSION || size < HOST_MIN_SIZE {
        if size >= HOST_LOG_MIN_SIZE {
            let ctx = unsafe { ptr::addr_of!((*host_ptr).ctx).read() };
            let log_fn = unsafe { ptr::addr_of!((*host_ptr).log).read() };
            let msg = format!(
                "[gta6-tr-yama] uyumsuz PengVIn ABI/Host (abi={abi_version}, size={size}, gerekli=1/>={HOST_MIN_SIZE})"
            );
            log_raw(ctx, log_fn, LOG_ERROR, &msg);
        }
        return false;
    }

    // SAFETY: `host_ptr` null değil ve `size >= size_of::<Host>()` doğrulandı.
    let host = unsafe { &*host_ptr };

    let Some(mod_dir_str) = (unsafe { utf8_to_str(host.mod_dir) }) else {
        log_error(host, "[gta6-tr-yama] mod_dir boş veya geçersiz UTF-8");
        return false;
    };
    let mod_dir = Path::new(mod_dir_str);

    let cfg = Config::load_or_default(mod_dir);
    if !cfg.enabled {
        log_info(
            host,
            cfg.log_enabled,
            "[gta6-tr-yama] kapalı (tr_yama.ini enabled=0), kanca kurulmadı",
        );
        return true;
    }

    let Some(title_end) = verify_game_bytes(host) else {
        log_error(
            host,
            "[gta6-tr-yama] oyun sürümü desteklenmiyor (v1.0.2.1 gerekli)",
        );
        return false;
    };

    let (arena_vec, offsets, file_count) = patch::load_all_tsv_arena(mod_dir, cfg.safe_font);
    let entry_count = offsets.len();
    if entry_count == 0 {
        log_error(
            host,
            "[gta6-tr-yama] çeviri dosyalarından hiç kayıt yüklenemedi (0 kayıt)",
        );
        return false;
    }

    let state = PatchState {
        title_base: host.title_base,
        title_end,
        log_ctx: host.ctx,
        log_fn: host.log,
        log_enabled: cfg.log_enabled,
        first_logged: AtomicBool::new(false),
        arena: arena_vec.into_boxed_slice(),
        offsets,
    };

    if state_slot.set(state).is_err() {
        log_error(host, "[gta6-tr-yama] yama durumu zaten başlatılmış");
        return false;
    }

    let Some(stage_call) = host.hooks.stage_call else {
        log_error(host, "[gta6-tr-yama] host.hooks.stage_call eksik");
        return false;
    };

    let staged = unsafe {
        stage_call(
            host.hooks.ctx,
            host.title_base + CALL_SITE_RVA,
            host.title_base + FIND_IN_BANK_RVA,
            Some(on_find_before),
            Some(on_find_after),
            0,
            ptr::null(),
            false,
        )
    };
    if !staged {
        log_error(host, "[gta6-tr-yama] stage_call kancası kurulamadı");
        return false;
    }

    log_info(
        host,
        cfg.log_enabled,
        &format!(
            "[gta6-tr-yama] hazır | dosya={file_count} | kayıt={entry_count} | safe_font={}",
            cfg.safe_font
        ),
    );
    true
}

/// PengVIn mod giriş noktası (ABI v1).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pengvin_mod_entry(host: *const Host, callbacks: *mut c_void) -> bool {
    let _ = callbacks;
    catch_unwind(AssertUnwindSafe(|| unsafe { init_mod(host, &STATE) })).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::AtomicU64;

    const FAKE_BASE: usize = 0x1_4000_0000;
    const FAKE_IMAGE_SIZE: u32 = 0x0500_0000;

    static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(0);

    struct TempModDir(PathBuf);

    impl TempModDir {
        fn new(tag: &str) -> Self {
            let n = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "gta6_tr_yama_pengvin_test_{}_{}_{}",
                std::process::id(),
                tag,
                n
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempModDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[derive(Default)]
    struct FakeHostCtx {
        logs: Vec<(u8, String)>,
        stage_calls: usize,
        staged_site: usize,
        staged_target: usize,
        before: Option<Cb>,
        after: Option<Cb>,
        stage_return: bool,
    }

    unsafe extern "C" fn fake_log(ctx: usize, level: u8, msg: Utf8) {
        let state = unsafe { &mut *(ctx as *mut FakeHostCtx) };
        let s = unsafe { utf8_to_str(msg) }.unwrap_or("");
        state.logs.push((level, s.to_owned()));
    }

    unsafe extern "C" fn fake_read_valid(addr: usize, out: *mut u8, len: usize) -> bool {
        if addr == FAKE_BASE + CALL_SITE_RVA && len == EXPECTED_CALL.len() {
            unsafe { ptr::copy_nonoverlapping(EXPECTED_CALL.as_ptr(), out, len) };
            true
        } else if addr == FAKE_BASE + FIND_IN_BANK_RVA && len == EXPECTED_FIND.len() {
            unsafe { ptr::copy_nonoverlapping(EXPECTED_FIND.as_ptr(), out, len) };
            true
        } else {
            false
        }
    }

    unsafe extern "C" fn fake_read_wrong(addr: usize, out: *mut u8, len: usize) -> bool {
        if addr == FAKE_BASE + CALL_SITE_RVA && len == EXPECTED_CALL.len() {
            let bad = [0x90u8; 5];
            unsafe { ptr::copy_nonoverlapping(bad.as_ptr(), out, len) };
            true
        } else if addr == FAKE_BASE + FIND_IN_BANK_RVA && len == EXPECTED_FIND.len() {
            unsafe { ptr::copy_nonoverlapping(EXPECTED_FIND.as_ptr(), out, len) };
            true
        } else {
            false
        }
    }

    unsafe extern "C" fn fake_stage_call(
        ctx: usize,
        site: usize,
        target: usize,
        before: Option<Cb>,
        after: Option<Cb>,
        user: usize,
        gate: *const u64,
        skippable: bool,
    ) -> bool {
        assert_eq!(user, 0);
        assert!(gate.is_null());
        assert!(!skippable);
        let state = unsafe { &mut *(ctx as *mut FakeHostCtx) };
        state.stage_calls += 1;
        state.staged_site = site;
        state.staged_target = target;
        state.before = before;
        state.after = after;
        state.stage_return
    }

    fn make_host(
        ctx: &mut FakeHostCtx,
        mod_dir: &str,
        read_fn: MemReadFn,
    ) -> Host {
        let ctx_addr = (ctx as *mut FakeHostCtx) as usize;
        Host {
            abi_version: PENGVIN_ABI_VERSION,
            size: HOST_MIN_SIZE,
            title_base: FAKE_BASE,
            title_image_size: FAKE_IMAGE_SIZE,
            title_timestamp: 0,
            mod_id: Utf8 {
                data: ptr::null(),
                len: 0,
            },
            data_dir: Utf8 {
                data: ptr::null(),
                len: 0,
            },
            ctx: ctx_addr,
            log: Some(fake_log),
            toast: 0,
            _opaque1: [0u8; 168],
            memory: Memory {
                read: Some(read_fn),
                _opaque: [0; 6],
            },
            hooks: Hooks {
                ctx: ctx_addr,
                stage_patch: 0,
                stage_entry: 0,
                stage_call: Some(fake_stage_call),
                _opaque: [0; 4],
            },
            _opaque2: [0u8; 336],
            mod_dir: Utf8 {
                data: mod_dir.as_ptr(),
                len: mod_dir.len(),
            },
        }
    }

    fn zero_regs() -> Regs {
        Regs {
            xmm: [[0; 2]; 16],
            rsp: 0,
            r15: 0,
            r14: 0,
            r13: 0,
            r12: 0,
            rbp: 0,
            rdi: 0,
            rsi: 0,
            rbx: 0,
            r11: 0,
            r10: 0,
            r9: 0,
            r8: 0,
            rdx: 0,
            rcx: 0,
            rax: 0,
            flags: 0,
            ret: 0,
        }
    }

    #[test]
    fn successful_install_and_before_after_replaces_text_ptr_only() {
        let dir = TempModDir::new("ok");
        fs::write(
            dir.path().join("tr_yama.ini"),
            "enabled = 1\nsafe_font = 1\nlog = 1\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("01_test.tsv"),
            "0x1234abcd\tStart Game\tOyuna Başla\n",
        )
        .unwrap();

        let dir_str = dir.path().to_str().unwrap().to_owned();
        let mut ctx = FakeHostCtx {
            stage_return: true,
            ..Default::default()
        };
        let host = make_host(&mut ctx, &dir_str, fake_read_valid);

        let ok = unsafe { pengvin_mod_entry(&host, ptr::null_mut()) };
        assert!(ok);
        assert_eq!(ctx.stage_calls, 1);
        assert_eq!(ctx.staged_site, FAKE_BASE + CALL_SITE_RVA);
        assert_eq!(ctx.staged_target, FAKE_BASE + FIND_IN_BANK_RVA);
        let before = ctx.before.expect("before callback");
        let after = ctx.after.expect("after callback");

        // Sahte CTextEntry: +0x00 vtable oyun aralığında, +0x08 İngilizce metin.
        let orig_en = b"Start Game\0";
        let orig_vtable = FAKE_BASE + 0x2000;
        let mut fake_entry: [usize; 2] = [orig_vtable, orig_en.as_ptr() as usize];

        let mut regs = zero_regs();
        // Üst 32 bit çöp olsa bile alt 32 bit (hash) alınmalı.
        regs.rdx = 0xDEAD_BEEF_1234_ABCD;
        unsafe { before(0, &mut regs) };

        let entry_ptr = fake_entry.as_mut_ptr() as u64;
        regs.rax = entry_ptr;
        unsafe { after(0, &mut regs) };

        assert_eq!(fake_entry[0], orig_vtable, "vtable değişmemeli");
        assert_eq!(regs.rax, entry_ptr, "rax değişmemeli");
        let replaced = unsafe { CStr::from_ptr(fake_entry[1] as *const i8) }
            .to_str()
            .unwrap();
        assert_eq!(replaced, "Oyuna Basla");
    }

    #[test]
    fn unknown_hash_and_null_rax_are_untouched() {
        let dir = TempModDir::new("untouched");
        fs::write(dir.path().join("01_test.tsv"), "0x11223344\tMerhaba\n").unwrap();

        let dir_str = dir.path().to_str().unwrap().to_owned();
        let mut ctx = FakeHostCtx {
            stage_return: true,
            ..Default::default()
        };
        let host = make_host(&mut ctx, &dir_str, fake_read_valid);
        let slot = OnceLock::new();
        assert!(unsafe { init_mod(&host, &slot) });
        let state = slot.get().unwrap();

        // 1) Bilinmeyen hash: entry'ye dokunulmamalı.
        let orig_en = b"Keep Me\0";
        let orig_vtable = FAKE_BASE + 0x3000;
        let mut fake_entry: [usize; 2] = [orig_vtable, orig_en.as_ptr() as usize];
        let mut regs = zero_regs();
        regs.rdx = 0x9999_9999;
        record_before(&mut regs);
        regs.rax = fake_entry.as_mut_ptr() as u64;
        unsafe { apply_after(state, &mut regs) };
        assert_eq!(fake_entry[0], orig_vtable);
        assert_eq!(fake_entry[1], orig_en.as_ptr() as usize);

        // 2) Null rax: bilinen hash olsa bile çökmemeli / dokunmamalı.
        regs.rdx = 0x1122_3344;
        record_before(&mut regs);
        regs.rax = 0;
        unsafe { apply_after(state, &mut regs) };
        assert_eq!(regs.rax, 0);

        // 3) Oyun aralığı dışındaki vtable: dokunulmamalı.
        let mut bad_vtable_entry: [usize; 2] = [0x1000, orig_en.as_ptr() as usize];
        regs.rdx = 0x1122_3344;
        record_before(&mut regs);
        regs.rax = bad_vtable_entry.as_mut_ptr() as u64;
        unsafe { apply_after(state, &mut regs) };
        assert_eq!(bad_vtable_entry[0], 0x1000);
        assert_eq!(bad_vtable_entry[1], orig_en.as_ptr() as usize);
    }

    #[test]
    fn wrong_game_bytes_returns_false_and_logs_error() {
        let dir = TempModDir::new("wrong_bytes");
        fs::write(dir.path().join("01_test.tsv"), "0x11223344\tMerhaba\n").unwrap();

        let dir_str = dir.path().to_str().unwrap().to_owned();
        let mut ctx = FakeHostCtx {
            stage_return: true,
            ..Default::default()
        };
        let host = make_host(&mut ctx, &dir_str, fake_read_wrong);
        let slot = OnceLock::new();

        assert!(!unsafe { init_mod(&host, &slot) });
        assert_eq!(ctx.stage_calls, 0);
        assert!(
            ctx.logs
                .iter()
                .any(|(lvl, m)| *lvl == LOG_ERROR && m.contains("v1.0.2.1"))
        );
    }

    #[test]
    fn small_size_or_wrong_abi_returns_false_without_oob_read() {
        // Null host.
        let slot = OnceLock::new();
        assert!(!unsafe { init_mod(ptr::null(), &slot) });

        // Yalnızca 16 baytlık küçük tampon: size < 80, log alanı bile okunmamalı.
        #[repr(C)]
        struct TinyHost {
            abi_version: u32,
            size: u32,
            _pad: u64,
        }
        let tiny = TinyHost {
            abi_version: 1,
            size: 16,
            _pad: 0,
        };
        assert!(!unsafe { init_mod((&tiny as *const TinyHost).cast::<Host>(), &slot) });

        // Yanlış ABI sürümü + tam boyut: false ve hata logu.
        let dir = TempModDir::new("wrong_abi");
        let dir_str = dir.path().to_str().unwrap().to_owned();
        let mut ctx = FakeHostCtx {
            stage_return: true,
            ..Default::default()
        };
        let mut host = make_host(&mut ctx, &dir_str, fake_read_valid);
        host.abi_version = 2;
        assert!(!unsafe { init_mod(&host, &slot) });
        assert_eq!(ctx.stage_calls, 0);
        assert!(ctx.logs.iter().any(|(lvl, _)| *lvl == LOG_ERROR));

        // size = 80 (< 720): log çalışır ama Host'un 80'den sonrası okunmaz.
        ctx.logs.clear();
        host.abi_version = 1;
        host.size = 80;
        assert!(!unsafe { init_mod(&host, &slot) });
        assert!(ctx.logs.iter().any(|(lvl, _)| *lvl == LOG_ERROR));
    }

    #[test]
    fn disabled_in_ini_returns_true_without_staging_hook() {
        let dir = TempModDir::new("disabled");
        fs::write(dir.path().join("tr_yama.ini"), "enabled = 0\nlog = 1\n").unwrap();

        let dir_str = dir.path().to_str().unwrap().to_owned();
        let mut ctx = FakeHostCtx {
            stage_return: true,
            ..Default::default()
        };
        let host = make_host(&mut ctx, &dir_str, fake_read_wrong);
        let slot = OnceLock::new();

        assert!(unsafe { init_mod(&host, &slot) });
        assert_eq!(ctx.stage_calls, 0);
        assert!(slot.get().is_none());
        assert!(
            ctx.logs
                .iter()
                .any(|(lvl, m)| *lvl == LOG_INFO && m.contains("kapalı"))
        );
    }
}
