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

// Kernel ABI Surface Summary (30 total, 9 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 4 symbols
//   [log       ] 5 symbols
//   [mm        ] 1 symbols
//   [other     ] 15 symbols
//   [string    ] 2 symbols
//   [time      ] 1 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (4 symbols) ---
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_wcd9378_slave_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    // --- subsystem: log (5 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (1 symbols) ---
    #[link_name = "__kabi_wrap_wcd9378_slave_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    // --- subsystem: other (15 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn component_add(arg0: *mut device, arg1: *const component_ops) -> i32;
    pub fn component_del(arg0: *mut device, arg1: *const component_ops);
    #[link_name = "__kabi_wrap_wcd9378_slave_dlkm_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn swr_driver_register(drv: *mut swr_driver) -> i32;
    pub fn swr_driver_unregister(drv: *mut swr_driver);
    #[link_name = "__kabi_wrap_wcd9378_slave_dlkm_swr_get_dev_data"]
    pub fn swr_get_dev_data(dev: *const swr_device) -> *mut core::ffi::c_void;
    pub fn swr_get_logical_dev_num(dev: *mut swr_device, dev_id: u64, dev_num: *mut u8) -> i32;
    pub fn swr_read(dev: *mut swr_device, dev_num: u8, reg_addr: u16, buf: *mut core::ffi::c_void, len: u32) -> i32;
    pub fn swr_remove_device(swr_dev: *mut swr_device);
    #[link_name = "__kabi_wrap_wcd9378_slave_dlkm_swr_set_dev_data"]
    pub fn swr_set_dev_data(dev: *mut swr_device, data: *mut core::ffi::c_void);
    pub fn swr_write(dev: *mut swr_device, dev_num: u8, reg_addr: u16, buf: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_wcd9378_slave_dlkm_to_swr_device"]
    pub fn to_swr_device(dev: *mut device) -> *mut swr_device;
    // --- subsystem: string (2 symbols) ---
    pub fn strnlen(arg0: *const u8, arg1: u64) -> u64;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_wcd9378_slave_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_wcd9378_slave_dlkm_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_wcd9378_slave_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
