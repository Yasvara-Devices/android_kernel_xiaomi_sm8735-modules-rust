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

// Kernel ABI Surface Summary (42 total, 12 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 6 symbols
//   [irq_work  ] 2 symbols
//   [log       ] 4 symbols
//   [mm        ] 3 symbols
//   [of        ] 6 symbols
//   [other     ] 17 symbols
//   [string    ] 4 symbols

extern "C" {
    // --- subsystem: driver (6 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_adsp_loader_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_adsp_loader_dlkm_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: irq_work (2 symbols) ---
    #[link_name = "__kabi_wrap_adsp_loader_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    #[link_name = "__kabi_wrap_adsp_loader_dlkm_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (4 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_adsp_loader_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (6 symbols) ---
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    #[link_name = "__kabi_wrap_adsp_loader_dlkm_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_adsp_loader_dlkm_of_property_read_string_array"]
    pub fn of_property_read_string_array(np: *const device_node, propname: *const u8, out_strs: *mut *const u8, sz: u64) -> i32;
    #[link_name = "__kabi_wrap_adsp_loader_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_adsp_loader_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (17 symbols) ---
    #[link_name = "__kabi_wrap_adsp_loader_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_adsp_loader_dlkm_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_adsp_loader_dlkm___be32_to_cpup"]
    pub fn __be32_to_cpup(p: *const u32) -> u32;
    pub fn kobject_create_and_add(name: *const u8, parent: *mut kobject) -> *mut kobject;
    pub fn kobject_del(kobj: *mut kobject);
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    pub fn nvmem_cell_get(dev: *mut device, id: *const u8) -> *mut nvmem_cell;
    pub fn nvmem_cell_put(cell: *mut nvmem_cell);
    pub fn nvmem_cell_read(cell: *mut nvmem_cell, len: *mut u64) -> *mut core::ffi::c_void;
    pub fn rproc_boot(rproc: *mut rproc) -> i32;
    pub fn rproc_get_by_phandle(phandle: u32) -> *mut rproc;
    pub fn rproc_put(rproc: *mut rproc);
    pub fn rproc_set_firmware(rproc: *mut rproc, fw_name: *const u8) -> i32;
    pub fn rproc_shutdown(rproc: *mut rproc) -> i32;
    pub fn spf_core_is_apm_ready(timeout_ms: i32) -> bool;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    // --- subsystem: string (4 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut kernel_kobj: *mut kobject;
}
