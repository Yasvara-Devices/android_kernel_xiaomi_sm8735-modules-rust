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

// Kernel ABI Surface Summary (55 total, 20 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 9 symbols
//   [irq_work  ] 2 symbols
//   [log       ] 4 symbols
//   [mm        ] 2 symbols
//   [of        ] 3 symbols
//   [other     ] 15 symbols
//   [power_clk ] 13 symbols
//   [string    ] 3 symbols
//   [sync      ] 4 symbols

extern "C" {
    // --- subsystem: driver (9 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn platform_device_add(pdev: *mut platform_device) -> i32;
    pub fn platform_device_add_data(pdev: *mut platform_device, data: *const core::ffi::c_void, size: u64) -> i32;
    pub fn platform_device_alloc(name: *const u8, id: i32) -> *mut platform_device;
    pub fn platform_device_put(pdev: *mut platform_device);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    // --- subsystem: irq_work (2 symbols) ---
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (4 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn krealloc_node_align_noprof(objp: *const core::ffi::c_void, new_size: u64, align: u64, flags: u32, nid: i32) -> *mut core::ffi::c_void;
    // --- subsystem: of (3 symbols) ---
    pub fn of_get_next_available_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    pub fn of_platform_depopulate(parent: *mut device);
    // --- subsystem: other (15 symbols) ---
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __init_rwsem(sem: *mut rw_semaphore, name: *const u8, key: *mut lock_class_key);
    pub fn digital_cdc_rsc_mgr_hw_vote_disable(vote_handle: *mut clk, dev: *mut device);
    pub fn digital_cdc_rsc_mgr_hw_vote_enable(vote_handle: *mut clk, dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn msm_cdc_pinctrl_get_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_pinctrl_select_active_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_pinctrl_select_sleep_state(np: *mut device_node) -> i32;
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_pm_suspend_ignore_children"]
    pub fn pm_suspend_ignore_children(dev: *mut device, enable: bool);
    pub fn snd_event_client_register(dev: *mut device, snd_ev_ops: *const snd_event_ops, data: *mut core::ffi::c_void) -> i32;
    pub fn snd_event_notify(dev: *mut device, state: u32) -> i32;
    pub fn swrm_wcd_notify(pdev: *mut platform_device, id: u32, data: *mut core::ffi::c_void) -> i32;
    // --- subsystem: power_clk (13 symbols) ---
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_pm_runtime_disable"]
    pub fn pm_runtime_disable(dev: *mut device);
    pub fn pm_runtime_enable(dev: *mut device);
    pub fn pm_runtime_force_resume(dev: *mut device) -> i32;
    pub fn pm_runtime_force_suspend(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_pm_runtime_mark_last_busy"]
    pub fn pm_runtime_mark_last_busy(dev: *mut device);
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_pm_runtime_put_autosuspend"]
    pub fn pm_runtime_put_autosuspend(dev: *mut device) -> i32;
    pub fn pm_runtime_set_autosuspend_delay(dev: *mut device, delay: i32);
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_pm_runtime_set_suspended"]
    pub fn pm_runtime_set_suspended(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_pm_runtime_use_autosuspend"]
    pub fn pm_runtime_use_autosuspend(dev: *mut device);
    // --- subsystem: string (3 symbols) ---
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    // --- subsystem: sync (4 symbols) ---
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_lpass_bt_swr_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
