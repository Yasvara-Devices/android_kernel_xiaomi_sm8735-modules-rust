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

// Kernel ABI Surface Summary (33 total, 12 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 4 symbols
//   [log       ] 1 symbols
//   [other     ] 18 symbols
//   [string    ] 3 symbols
//   [sync      ] 5 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (4 symbols) ---
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: other (18 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_cameralog___kfifo_alloc"]
    pub fn __kfifo_alloc(fifo: *mut __kfifo, size: u32, esize: u64, gfp_mask: u32) -> i32;
    pub fn __kfifo_free(fifo: *mut __kfifo);
    pub fn __kfifo_in(fifo: *mut __kfifo, buf: *const core::ffi::c_void, len: u32) -> u32;
    pub fn __kfifo_in_r(fifo: *mut __kfifo, buf: *const core::ffi::c_void, len: u32, recsize: u64) -> u32;
    #[link_name = "__kabi_wrap_cameralog___kfifo_int_must_check_helper"]
    pub fn __kfifo_int_must_check_helper(val: i32) -> i32;
    pub fn __kfifo_max_r(len: u32, recsize: u64) -> u32;
    pub fn __kfifo_out(fifo: *mut __kfifo, buf: *mut core::ffi::c_void, len: u32) -> u32;
    pub fn __kfifo_out_r(fifo: *mut __kfifo, buf: *mut core::ffi::c_void, len: u32, recsize: u64) -> u32;
    pub fn __kfifo_skip_r(fifo: *mut __kfifo, recsize: u64);
    #[link_name = "__kabi_wrap_cameralog___kfifo_uint_must_check_helper"]
    pub fn __kfifo_uint_must_check_helper(val: u32) -> u32;
    #[link_name = "__kabi_wrap_cameralog_from_kuid"]
    pub fn from_kuid(to: *mut user_namespace, kuid: kuid_t) -> u32;
    #[link_name = "__kabi_wrap_cameralog_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_cameralog_poll_wait"]
    pub fn poll_wait(filp: *mut file, wait_address: *mut wait_queue_head, p: *mut poll_table_struct);
    #[link_name = "__kabi_wrap_cameralog_register_chrdev"]
    pub fn register_chrdev(major: u32, name: *const u8, fops: *const file_operations) -> i32;
    #[link_name = "__kabi_wrap_cameralog_task_pid_nr"]
    pub fn task_pid_nr(tsk: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_cameralog_unregister_chrdev"]
    pub fn unregister_chrdev(major: u32, name: *const u8);
    // --- subsystem: string (3 symbols) ---
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strlen(arg0: *const u8) -> u64;
    // --- subsystem: sync (5 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_cameralog___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_cameralog_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_cameralog_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut init_user_ns: user_namespace;
}
