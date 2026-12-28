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

// Kernel ABI Surface Summary (35 total, 14 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 4 symbols
//   [irq_work  ] 2 symbols
//   [log       ] 4 symbols
//   [mm        ] 3 symbols
//   [of        ] 1 symbols
//   [other     ] 9 symbols
//   [power_clk ] 2 symbols
//   [sync      ] 9 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (4 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_spf_core_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_spf_core_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    // --- subsystem: irq_work (2 symbols) ---
    #[link_name = "__kabi_wrap_spf_core_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    #[link_name = "__kabi_wrap_spf_core_dlkm_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (4 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_spf_core_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_spf_core_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (1 symbols) ---
    pub fn of_platform_populate(root: *mut device_node, matches: *const of_device_id, lookup: *const of_dev_auxdata, parent: *mut device) -> i32;
    // --- subsystem: other (9 symbols) ---
    #[link_name = "__kabi_wrap_spf_core_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __clk_is_enabled(clk: *mut clk) -> bool;
    pub fn __gpr_driver_register(drv: *mut gpr_driver, owner: *mut module) -> i32;
    pub fn gpr_driver_unregister(drv: *mut gpr_driver);
    pub fn gpr_send_pkt(adev: *mut gpr_device, pkt: *mut gpr_pkt) -> i32;
    #[link_name = "__kabi_wrap_spf_core_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_spf_core_dlkm_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn schedule_timeout(timeout: i64) -> i64;
    // --- subsystem: power_clk (2 symbols) ---
    #[link_name = "__kabi_wrap_spf_core_dlkm_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    #[link_name = "__kabi_wrap_spf_core_dlkm_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    // --- subsystem: sync (9 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_spf_core_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    #[link_name = "__kabi_wrap_spf_core_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_spf_core_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut jiffies: u64;
}
