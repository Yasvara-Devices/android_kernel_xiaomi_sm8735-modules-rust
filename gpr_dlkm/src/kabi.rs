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

// Kernel ABI Surface Summary (55 total, 19 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 10 symbols
//   [irq_work  ] 2 symbols
//   [log       ] 4 symbols
//   [mm        ] 3 symbols
//   [of        ] 4 symbols
//   [other     ] 22 symbols
//   [qcom_ipc  ] 1 symbols
//   [string    ] 1 symbols
//   [sync      ] 8 symbols

extern "C" {
    // --- subsystem: driver (10 symbols) ---
    #[link_name = "__kabi_wrap_gpr_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_gpr_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    #[link_name = "__kabi_wrap_gpr_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn dev_set_name(dev: *mut device, name: *const u8, ...) -> i32;
    pub fn device_for_each_child(parent: *mut device, data: *mut core::ffi::c_void, r#fn: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>) -> i32;
    pub fn device_register(dev: *mut device) -> i32;
    pub fn device_unregister(dev: *mut device);
    pub fn driver_register(drv: *mut device_driver) -> i32;
    pub fn driver_unregister(drv: *mut device_driver);
    pub fn put_device(dev: *mut device);
    // --- subsystem: irq_work (2 symbols) ---
    #[link_name = "__kabi_wrap_gpr_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    #[link_name = "__kabi_wrap_gpr_dlkm_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (4 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_gpr_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_gpr_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (4 symbols) ---
    pub fn of_device_uevent_modalias(dev: *const device, env: *mut kobj_uevent_env) -> i32;
    #[link_name = "__kabi_wrap_gpr_dlkm_of_driver_match_device"]
    pub fn of_driver_match_device(dev: *mut device, drv: *const device_driver) -> i32;
    pub fn of_get_next_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    #[link_name = "__kabi_wrap_gpr_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (22 symbols) ---
    #[link_name = "__kabi_wrap_gpr_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __pm_relax(ws: *mut wakeup_source);
    pub fn __register_rpmsg_driver(drv: *mut rpmsg_driver, owner: *mut module) -> i32;
    pub fn add_uevent_var(env: *mut kobj_uevent_env, format: *const u8, ...) -> i32;
    pub fn audio_notifier_deregister(client_name: *mut u8) -> i32;
    pub fn audio_notifier_probe_status() -> bool;
    pub fn audio_notifier_register(client_name: *mut u8, domain: i32, nb: *mut notifier_block) -> i32;
    pub fn bus_register(bus: *const bus_type) -> i32;
    pub fn bus_unregister(bus: *const bus_type);
    pub fn idr_alloc(arg0: *mut idr, ptr: *mut core::ffi::c_void, start: i32, end: i32, arg4: u32) -> i32;
    pub fn idr_find(arg0: *const idr, id: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_gpr_dlkm_idr_init"]
    pub fn idr_init(idr: *mut idr);
    pub fn idr_remove(arg0: *mut idr, id: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_gpr_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn pm_wakeup_ws_event(ws: *mut wakeup_source, msec: u32, hard: bool);
    pub fn snd_event_client_deregister(dev: *mut device) -> i32;
    pub fn snd_event_client_register(dev: *mut device, snd_ev_ops: *const snd_event_ops, data: *mut core::ffi::c_void) -> i32;
    pub fn snd_event_notify(dev: *mut device, state: u32) -> i32;
    pub fn unregister_rpmsg_driver(drv: *mut rpmsg_driver);
    pub fn wakeup_source_register(dev: *mut device, name: *const u8) -> *mut wakeup_source;
    pub fn wakeup_source_unregister(ws: *mut wakeup_source);
    // --- subsystem: qcom_ipc (1 symbols) ---
    pub fn rpmsg_trysend(ept: *mut rpmsg_endpoint, data: *const core::ffi::c_void, len: i32) -> i32;
    // --- subsystem: string (1 symbols) ---
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    // --- subsystem: sync (8 symbols) ---
    #[link_name = "__kabi_wrap_gpr_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_gpr_dlkm_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_gpr_dlkm_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_gpr_dlkm_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_gpr_dlkm_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_gpr_dlkm_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_gpr_dlkm_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
