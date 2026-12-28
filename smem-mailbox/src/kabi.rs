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

// Kernel ABI Surface Summary (21 total, 7 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 3 symbols
//   [io        ] 2 symbols
//   [log       ] 1 symbols
//   [mm        ] 2 symbols
//   [of        ] 1 symbols
//   [other     ] 7 symbols
//   [qcom_ipc  ] 3 symbols
//   [string    ] 2 symbols

extern "C" {
    // --- subsystem: driver (3 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn devm_request_threaded_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    // --- subsystem: io (2 symbols) ---
    pub fn memcpy_fromio(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, count: u64);
    pub fn memcpy_toio(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, count: u64);
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_smem_mailbox__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_smem_mailbox__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    // --- subsystem: of (1 symbols) ---
    pub fn of_irq_get_byname(dev: *mut device_node, name: *const u8) -> i32;
    // --- subsystem: other (7 symbols) ---
    #[link_name = "__kabi_wrap_smem_mailbox_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_smem_mailbox_arch_timer_read_cntvct_el0"]
    pub fn arch_timer_read_cntvct_el0() -> u64;
    #[link_name = "__kabi_wrap_smem_mailbox_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_smem_mailbox_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_smem_mailbox_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    // --- subsystem: qcom_ipc (3 symbols) ---
    pub fn qcom_smem_get(host: u32, item: u32, size: *mut u64) -> *mut core::ffi::c_void;
    pub fn qcom_smem_state_get(dev: *mut device, con_id: *const u8, bit: *mut u32) -> *mut qcom_smem_state;
    pub fn qcom_smem_state_update_bits(state: *mut qcom_smem_state, mask: u32, value: u32) -> i32;
    // --- subsystem: string (2 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
