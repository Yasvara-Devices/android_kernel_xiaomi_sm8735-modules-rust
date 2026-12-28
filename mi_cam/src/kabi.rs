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

// Kernel ABI Surface Summary (21 total, 4 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 6 symbols
//   [log       ] 2 symbols
//   [other     ] 10 symbols
//   [time      ] 3 symbols

extern "C" {
    // --- subsystem: driver (6 symbols) ---
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: log (2 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: other (10 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn _raw_write_lock(lock: *mut rwlock);
    pub fn _raw_write_unlock(lock: *mut rwlock);
    pub fn kstrtobool(s: *const u8, res: *mut bool) -> i32;
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_mi_cam_kstrtoul"]
    pub fn kstrtoul(s: *const u8, base: u32, res: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_mi_cam_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_mi_cam_register_chrdev"]
    pub fn register_chrdev(major: u32, name: *const u8, fops: *const file_operations) -> i32;
    #[link_name = "__kabi_wrap_mi_cam_unregister_chrdev"]
    pub fn unregister_chrdev(major: u32, name: *const u8);
    // --- subsystem: time (3 symbols) ---
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    pub fn timer_delete(timer: *mut timer_list) -> i32;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut jiffies: u64;
    pub static param_ops_uint: kernel_param_ops;
}
