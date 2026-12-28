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

// Kernel ABI Surface Summary (2 total, 0 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [of        ] 2 symbols

extern "C" {
    // --- subsystem: of (2 symbols) ---
    pub fn of_device_is_available(device: *const device_node) -> bool;
    pub fn of_find_node_with_property(from: *mut device_node, prop_name: *const u8) -> *mut device_node;
    // --- external kernel globals ---
    pub static qmi_response_type_v01_ei: [qmi_elem_info; 0];
}
