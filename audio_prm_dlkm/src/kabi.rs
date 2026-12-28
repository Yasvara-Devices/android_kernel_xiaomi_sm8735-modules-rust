// ===========================================================================
// LAYER 2: Thin Kernel ABI Boundary (kabi.rs)
// Auto-discovered by kforge. When migrating Linux 6.12 -> 7.4-rc,
// only signatures in this file need reconciliation.
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;

#[inline(always)]
pub unsafe fn __kforge_is_err<T>(ptr: *const T) -> bool {
    (ptr as usize) >= (usize::MAX - 4094)
}
#[inline(always)]
pub unsafe fn __kforge_ptr_err<T>(ptr: *const T) -> i64 {
    ptr as isize as i64
}
#[inline(always)]
pub unsafe fn __kforge_err_ptr<T>(err: i64) -> *mut T {
    err as isize as *mut T
}
#[repr(transparent)]
pub struct __KfUsedPtr(pub *const ());
unsafe impl Sync for __KfUsedPtr {}

// Kernel ABI Surface Summary (30 total, 9 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 1 symbols
//   [log       ] 1 symbols
//   [mm        ] 2 symbols
//   [of        ] 1 symbols
//   [other     ] 11 symbols
//   [string    ] 2 symbols
//   [sync      ] 11 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (1 symbols) ---
    #[link_name = "__kabi_wrap_audio_prm_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_audio_prm_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (1 symbols) ---
    #[link_name = "__kabi_wrap_audio_prm_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (11 symbols) ---
    pub fn __gpr_driver_register(drv: *mut gpr_driver, owner: *mut module) -> i32;
    pub fn audio_notifier_deregister(client_name: *mut u8) -> i32;
    pub fn audio_notifier_probe_status() -> bool;
    pub fn audio_notifier_register(client_name: *mut u8, domain: i32, nb: *mut notifier_block) -> i32;
    pub fn gpr_driver_unregister(drv: *mut gpr_driver);
    pub fn gpr_get_q6_state() -> u32;
    pub fn gpr_send_pkt(adev: *mut gpr_device, pkt: *mut gpr_pkt) -> i32;
    #[link_name = "__kabi_wrap_audio_prm_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_audio_prm_dlkm_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn schedule_timeout(timeout: i64) -> i64;
    pub fn spf_core_is_apm_ready(timeout_ms: i32) -> bool;
    // --- subsystem: string (2 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (11 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_audio_prm_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_audio_prm_dlkm_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_audio_prm_dlkm_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    #[link_name = "__kabi_wrap_audio_prm_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    // --- subsystem: time (1 symbols) ---
    pub fn msleep(msecs: u32);
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
