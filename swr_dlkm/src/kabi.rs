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

// Kernel ABI Surface Summary (46 total, 14 static-inline wrappers in kabi_glue.c, 1 asm helpers):
//   [driver    ] 10 symbols
//   [io        ] 2 symbols
//   [log       ] 3 symbols
//   [mm        ] 4 symbols
//   [of        ] 6 symbols
//   [other     ] 16 symbols
//   [string    ] 2 symbols
//   [sync      ] 3 symbols

extern "C" {
    // --- subsystem: driver (10 symbols) ---
    pub fn dev_get_regmap(dev: *mut device, name: *const u8) -> *mut regmap;
    #[link_name = "__kabi_wrap_swr_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn dev_set_name(dev: *mut device, name: *const u8, ...) -> i32;
    pub fn device_for_each_child(parent: *mut device, data: *mut core::ffi::c_void, r#fn: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>) -> i32;
    pub fn device_register(dev: *mut device) -> i32;
    pub fn device_unregister(dev: *mut device);
    pub fn driver_register(drv: *mut device_driver) -> i32;
    pub fn driver_unregister(drv: *mut device_driver);
    pub fn get_device(dev: *mut device) -> *mut device;
    pub fn put_device(dev: *mut device);
    // --- subsystem: io (2 symbols) ---
    pub fn __devm_regmap_init(dev: *mut device, bus: *const regmap_bus, bus_context: *mut core::ffi::c_void, config: *const regmap_config, lock_key: *mut lock_class_key, lock_name: *const u8) -> *mut regmap;
    pub fn __regmap_init(dev: *mut device, bus: *const regmap_bus, bus_context: *mut core::ffi::c_void, config: *const regmap_config, lock_key: *mut lock_class_key, lock_name: *const u8) -> *mut regmap;
    // --- subsystem: log (3 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (4 symbols) ---
    #[link_name = "__kabi_wrap_swr_dlkm__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_swr_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn krealloc_node_align_noprof(objp: *const core::ffi::c_void, new_size: u64, align: u64, flags: u32, nid: i32) -> *mut core::ffi::c_void;
    // --- subsystem: of (6 symbols) ---
    pub fn of_alias_from_compatible(node: *const device_node, alias: *mut u8, len: i32) -> i32;
    pub fn of_alias_get_id(np: *const device_node, stem: *const u8) -> i32;
    pub fn of_get_next_available_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    #[link_name = "__kabi_wrap_swr_dlkm_of_node_get"]
    pub fn of_node_get(node: *mut device_node) -> *mut device_node;
    #[link_name = "__kabi_wrap_swr_dlkm_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    pub fn of_property_read_u64(np: *const device_node, propname: *const u8, out_value: *mut u64) -> i32;
    // --- subsystem: other (16 symbols) ---
    #[link_name = "__kabi_wrap_swr_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn bus_register(bus: *const bus_type) -> i32;
    pub fn bus_unregister(bus: *const bus_type);
    pub fn idr_alloc(arg0: *mut idr, ptr: *mut core::ffi::c_void, start: i32, end: i32, arg4: u32) -> i32;
    pub fn idr_find(arg0: *const idr, id: u64) -> *mut core::ffi::c_void;
    pub fn idr_remove(arg0: *mut idr, id: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_swr_dlkm_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_swr_dlkm_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_swr_dlkm_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_swr_dlkm_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_swr_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn pm_generic_resume(dev: *mut device) -> i32;
    pub fn pm_generic_suspend(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_swr_dlkm_to_swr_device"]
    pub fn to_swr_device(dev: *mut device) -> *mut swr_device;
    #[link_name = "__kabi_wrap_swr_dlkm_to_swr_driver"]
    pub fn to_swr_driver(drv: *mut device_driver) -> *mut swr_driver;
    // --- subsystem: string (2 symbols) ---
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    // --- subsystem: sync (3 symbols) ---
    #[link_name = "__kabi_wrap_swr_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_swr_dlkm_regmap_swr_1();
}
