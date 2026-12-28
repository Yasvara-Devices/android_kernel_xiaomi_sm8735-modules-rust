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

// Kernel ABI Surface Summary (6 total, 0 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [other     ] 3 symbols
//   [sync      ] 3 symbols

extern "C" {
    // --- subsystem: other (3 symbols) ---
    pub fn blocking_notifier_call_chain(nh: *mut blocking_notifier_head, val: u64, v: *mut core::ffi::c_void) -> i32;
    pub fn blocking_notifier_chain_register(nh: *mut blocking_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn blocking_notifier_chain_unregister(nh: *mut blocking_notifier_head, nb: *mut notifier_block) -> i32;
    // --- subsystem: sync (3 symbols) ---
    pub fn atomic_notifier_call_chain(nh: *mut atomic_notifier_head, val: u64, v: *mut core::ffi::c_void) -> i32;
    pub fn atomic_notifier_chain_register(nh: *mut atomic_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn atomic_notifier_chain_unregister(nh: *mut atomic_notifier_head, nb: *mut notifier_block) -> i32;
}
