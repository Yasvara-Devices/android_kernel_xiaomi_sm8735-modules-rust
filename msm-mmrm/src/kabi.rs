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

// Kernel ABI Surface Summary (48 total, 22 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 11 symbols
//   [log       ] 2 symbols
//   [mm        ] 4 symbols
//   [of        ] 7 symbols
//   [other     ] 15 symbols
//   [power_clk ] 2 symbols
//   [string    ] 2 symbols
//   [sync      ] 4 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (11 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_create_u32(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u32);
    pub fn debugfs_create_u8(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u8);
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_msm_mmrm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_mmrm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: log (2 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (4 symbols) ---
    #[link_name = "__kabi_wrap_msm_mmrm__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_mmrm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_msm_mmrm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (7 symbols) ---
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_match_node(matches: *const of_device_id, node: *const device_node) -> *const of_device_id;
    #[link_name = "__kabi_wrap_msm_mmrm_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_mmrm_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_msm_mmrm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    pub fn of_property_read_u32_index(np: *const device_node, propname: *const u8, index: u32, out_value: *mut u32) -> i32;
    // --- subsystem: other (15 symbols) ---
    #[link_name = "__kabi_wrap_msm_mmrm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    #[link_name = "__kabi_wrap_msm_mmrm_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_msm_mmrm_fp_div"]
    pub fn fp_div(a: u64, b: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_mmrm_fp_mult"]
    pub fn fp_mult(a: u64, b: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_mmrm_fp_round"]
    pub fn fp_round(a: u64) -> u64;
    #[link_name = "__kabi_wrap_msm_mmrm_get_debug_level_str"]
    pub fn get_debug_level_str(level: i32) -> *mut u8;
    #[link_name = "__kabi_wrap_msm_mmrm_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_msm_mmrm_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_msm_mmrm_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_msm_mmrm_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_msm_mmrm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn qcom_clk_crm_set_rate(clk: *mut clk, client_type: u32, client_idx: u32, pwr_st: u32, rate: u64) -> i32;
    pub fn qcom_clk_get_voltage(clk: *mut clk, rate: u64) -> i32;
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    // --- subsystem: power_clk (2 symbols) ---
    pub fn clk_round_rate(clk: *mut clk, rate: u64) -> i64;
    pub fn clk_set_rate(clk: *mut clk, rate: u64) -> i32;
    // --- subsystem: string (2 symbols) ---
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    // --- subsystem: sync (4 symbols) ---
    #[link_name = "__kabi_wrap_msm_mmrm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_msm_mmrm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_msm_mmrm_ktime_get_ns"]
    pub fn ktime_get_ns() -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
