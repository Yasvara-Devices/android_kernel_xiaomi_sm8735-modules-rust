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

// Kernel ABI Surface Summary (35 total, 12 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 4 symbols
//   [log       ] 4 symbols
//   [mm        ] 3 symbols
//   [of        ] 1 symbols
//   [other     ] 18 symbols
//   [string    ] 2 symbols
//   [sync      ] 3 symbols

extern "C" {
    // --- subsystem: driver (4 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_q6_notifier_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_q6_notifier_dlkm_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    // --- subsystem: log (4 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_q6_notifier_dlkm__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_q6_notifier_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (1 symbols) ---
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    // --- subsystem: other (18 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_q6_notifier_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    #[link_name = "__kabi_wrap_q6_notifier_dlkm_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_q6_notifier_dlkm___be32_to_cpup"]
    pub fn __be32_to_cpup(p: *const u32) -> u32;
    pub fn audio_pdr_service_deregister(domain_id: i32) -> i32;
    pub fn audio_pdr_service_register(domain_id: i32, cb: Option<unsafe extern "C" fn(i32, *mut u8, *mut core::ffi::c_void)>) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_q6_notifier_dlkm_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_q6_notifier_dlkm_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_q6_notifier_dlkm_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_q6_notifier_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn qcom_register_ssr_notifier(name: *const u8, nb: *mut notifier_block) -> *mut core::ffi::c_void;
    pub fn qcom_unregister_ssr_notifier(notify: *mut core::ffi::c_void, nb: *mut notifier_block) -> i32;
    pub fn rproc_get_by_phandle(phandle: u32) -> *mut rproc;
    pub fn srcu_init_notifier_head(nh: *mut srcu_notifier_head);
    pub fn srcu_notifier_call_chain(nh: *mut srcu_notifier_head, val: u64, v: *mut core::ffi::c_void) -> i32;
    pub fn srcu_notifier_chain_register(nh: *mut srcu_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn srcu_notifier_chain_unregister(nh: *mut srcu_notifier_head, nb: *mut notifier_block) -> i32;
    // --- subsystem: string (2 symbols) ---
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    // --- subsystem: sync (3 symbols) ---
    #[link_name = "__kabi_wrap_q6_notifier_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
