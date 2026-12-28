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

// Kernel ABI Surface Summary (66 total, 24 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 3 symbols
//   [irq_work  ] 4 symbols
//   [log       ] 2 symbols
//   [mm        ] 4 symbols
//   [of        ] 9 symbols
//   [other     ] 24 symbols
//   [power_clk ] 8 symbols
//   [qcom_ipc  ] 2 symbols
//   [string    ] 2 symbols
//   [sync      ] 8 symbols

extern "C" {
    // --- subsystem: driver (3 symbols) ---
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_notify(kobj: *mut kobject, dir: *const u8, attr: *const u8);
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: irq_work (4 symbols) ---
    #[link_name = "__kabi_wrap_qts___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_qts_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    // --- subsystem: log (2 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (4 symbols) ---
    #[link_name = "__kabi_wrap_qts__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qts_devm_kcalloc"]
    pub fn devm_kcalloc(dev: *mut device, n: u64, size: u64, flags: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qts_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (9 symbols) ---
    pub fn of_count_phandle_with_args(np: *const device_node, list_name: *const u8, cells_name: *const u8) -> i32;
    pub fn of_drm_find_panel(np: *const device_node) -> *mut drm_panel;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    #[link_name = "__kabi_wrap_qts_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_qts_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_qts_of_property_count_u32_elems"]
    pub fn of_property_count_u32_elems(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_qts_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_qts_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (24 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qts_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qts_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn gh_irq_lend_notify(label: u32) -> i32;
    pub fn gh_irq_lend_v2(label: u32, name: u32, hw_irq: i32, cb_handle: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64, u32)>, data: *mut core::ffi::c_void) -> i32;
    pub fn gh_irq_reclaim(label: u32) -> i32;
    pub fn gh_mem_notifier_register(tag: u32, notif_handler: Option<unsafe extern "C" fn(u32, u64, *mut core::ffi::c_void, *mut core::ffi::c_void)>, data: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn gh_mem_notifier_unregister(cookie: *mut core::ffi::c_void);
    pub fn gh_rm_mem_notify(handle: u32, flags: u8, mem_info_tag: u32, vmid_desc: *mut gh_notify_vmid_desc) -> i32;
    pub fn ghd_rm_get_vmid(vm_name: u32, vmid: *mut u16) -> i32;
    pub fn ghd_rm_mem_lend(mem_type: u8, flags: u8, label: u32, acl_desc: *mut gh_acl_desc, sgl_desc: *mut gh_sgl_desc, mem_attr_desc: *mut gh_mem_attr_desc, handle: *mut u32) -> i32;
    pub fn ghd_rm_mem_reclaim(handle: u32, flags: u8) -> i32;
    #[link_name = "__kabi_wrap_qts_gpio_is_valid"]
    pub fn gpio_is_valid(number: i32) -> bool;
    pub fn kobject_create_and_add(name: *const u8, parent: *mut kobject) -> *mut kobject;
    pub fn kobject_get_path(kobj: *const kobject, flag: u32) -> *mut u8;
    pub fn kset_create_and_add(name: *const u8, u: *const kset_uevent_ops, parent_kobj: *mut kobject) -> *mut kset;
    pub fn kset_unregister(kset: *mut kset);
    #[link_name = "__kabi_wrap_qts_kstrtoul"]
    pub fn kstrtoul(s: *const u8, base: u32, res: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_qts_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn msm_gpio_get_pin_address(gpio: u32, res: *mut resource) -> bool;
    #[link_name = "__kabi_wrap_qts_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn synchronize_irq(irq: u32);
    // --- subsystem: power_clk (8 symbols) ---
    #[link_name = "__kabi_wrap_qts_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    #[link_name = "__kabi_wrap_qts_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    #[link_name = "__kabi_wrap_qts_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_qts_pm_runtime_put_sync"]
    pub fn pm_runtime_put_sync(dev: *mut device) -> i32;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    // --- subsystem: qcom_ipc (2 symbols) ---
    pub fn panel_event_notifier_register(tag: u32, client_handle: u32, panel: *mut drm_panel, notif_handler: Option<unsafe extern "C" fn(u32, *mut panel_event_notification, *mut core::ffi::c_void)>, pvt_data: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn panel_event_notifier_unregister(cookie: *mut core::ffi::c_void);
    // --- subsystem: string (2 symbols) ---
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strstr(arg0: *const u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (8 symbols) ---
    #[link_name = "__kabi_wrap_qts___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_qts_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_qts_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn complete(arg0: *mut completion);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_qts_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    pub fn wait_for_completion_interruptible(x: *mut completion) -> i32;
    // --- external kernel globals ---
    pub static mut kernel_kobj: *mut kobject;
}
