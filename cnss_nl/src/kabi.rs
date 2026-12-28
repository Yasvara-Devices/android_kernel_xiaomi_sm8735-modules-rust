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

// Kernel ABI Surface Summary (8 total, 2 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [log       ] 1 symbols
//   [of        ] 2 symbols
//   [other     ] 4 symbols
//   [string    ] 1 symbols

extern "C" {
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: of (2 symbols) ---
    pub fn of_device_is_available(device: *const device_node) -> bool;
    pub fn of_find_node_with_property(from: *mut device_node, prop_name: *const u8) -> *mut device_node;
    // --- subsystem: other (4 symbols) ---
    pub fn genl_register_family(family: *mut genl_family) -> i32;
    pub fn genl_unregister_family(family: *const genl_family) -> i32;
    #[link_name = "__kabi_wrap_cnss_nl_nla_data"]
    pub fn nla_data(nla: *const nlattr) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_cnss_nl_nla_len"]
    pub fn nla_len(nla: *const nlattr) -> u16;
    // --- subsystem: string (1 symbols) ---
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
