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

// Kernel ABI Surface Summary (17 total, 3 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 4 symbols
//   [log       ] 5 symbols
//   [other     ] 6 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (4 symbols) ---
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_sdca_registers_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    // --- subsystem: log (5 symbols) ---
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: other (6 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn kstrtouint(s: *const u8, base: u32, res: *mut u32) -> i32;
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn snd_soc_component_read(component: *mut snd_soc_component, reg: u32) -> u32;
    pub fn snd_soc_component_update_bits(component: *mut snd_soc_component, reg: u32, mask: u32, val: u32) -> i32;
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_sdca_registers_dlkm_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_sdca_registers_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
}
