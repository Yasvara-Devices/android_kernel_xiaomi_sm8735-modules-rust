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

// Kernel ABI Surface Summary (34 total, 9 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 2 symbols
//   [log       ] 5 symbols
//   [mm        ] 2 symbols
//   [of        ] 2 symbols
//   [other     ] 11 symbols
//   [string    ] 5 symbols
//   [sync      ] 6 symbols
//   [uaccess   ] 1 symbols

extern "C" {
    // --- subsystem: driver (2 symbols) ---
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    // --- subsystem: log (5 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_cnss_utils_seq_puts"]
    pub fn seq_puts(m: *mut seq_file, s: *const u8);
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_cnss_utils__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (2 symbols) ---
    pub fn of_device_is_available(device: *const device_node) -> bool;
    pub fn of_find_node_with_property(from: *mut device_node, prop_name: *const u8) -> *mut device_node;
    // --- subsystem: other (11 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn __compiletime_assert_748();
    #[link_name = "__kabi_wrap_cnss_utils_ether_addr_copy"]
    pub fn ether_addr_copy(dst: *mut u8, src: *const u8);
    pub fn kstrtou8(s: *const u8, base: u32, res: *mut u8) -> i32;
    #[link_name = "__kabi_wrap_cnss_utils_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn single_open(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    pub fn smem_mailbox_start(id: i32, urgent_cb: Option<unsafe extern "C" fn(u16)>) -> i32;
    pub fn smem_mailbox_stop(id: i32) -> i32;
    pub fn smem_mailbox_write(id: i32, flags: i32, data: *mut u8, data_length: u16) -> i32;
    // --- subsystem: string (5 symbols) ---
    pub fn kmemdup_noprof(src: *const core::ffi::c_void, len: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (6 symbols) ---
    #[link_name = "__kabi_wrap_cnss_utils___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_cnss_utils_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_cnss_utils_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_cnss_utils_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: uaccess (1 symbols) ---
    #[link_name = "__kabi_wrap_cnss_utils_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
