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

// Kernel ABI Surface Summary (5 total, 0 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [log       ] 1 symbols
//   [other     ] 1 symbols
//   [qcom_ipc  ] 3 symbols

extern "C" {
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: other (1 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    // --- subsystem: qcom_ipc (3 symbols) ---
    pub fn pdr_add_lookup(pdr: *mut pdr_handle, service_name: *const u8, service_path: *const u8) -> *mut pdr_service;
    pub fn pdr_handle_alloc(status: Option<unsafe extern "C" fn(i32, *mut u8, *mut core::ffi::c_void)>, r#priv: *mut core::ffi::c_void) -> *mut pdr_handle;
    pub fn pdr_handle_release(pdr: *mut pdr_handle);
}
