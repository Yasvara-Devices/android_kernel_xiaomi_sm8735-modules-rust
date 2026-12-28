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

// Kernel ABI Surface Summary (54 total, 23 static-inline wrappers in kabi_glue.c, 15 asm helpers):
//   [driver    ] 10 symbols
//   [io        ] 1 symbols
//   [log       ] 3 symbols
//   [mm        ] 4 symbols
//   [of        ] 7 symbols
//   [other     ] 12 symbols
//   [qcom_ipc  ] 3 symbols
//   [string    ] 2 symbols
//   [sync      ] 12 symbols

extern "C" {
    // --- subsystem: driver (10 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_ipclite_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn dev_set_name(dev: *mut device, name: *const u8, ...) -> i32;
    pub fn device_register(dev: *mut device) -> i32;
    pub fn device_unregister(dev: *mut device);
    pub fn devm_ioremap_wc(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipclite_devm_request_irq"]
    pub fn devm_request_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    pub fn put_device(dev: *mut device);
    #[link_name = "__kabi_wrap_ipclite_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    // --- subsystem: io (1 symbols) ---
    pub fn memcpy_fromio(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, count: u64);
    // --- subsystem: log (3 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (4 symbols) ---
    #[link_name = "__kabi_wrap_ipclite__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipclite__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipclite_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (7 symbols) ---
    pub fn of_address_to_resource(dev: *mut device_node, index: i32, r: *mut resource) -> i32;
    pub fn of_get_next_available_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    pub fn of_hwspin_lock_get_id(np: *mut device_node, index: i32) -> i32;
    pub fn of_irq_get(dev: *mut device_node, index: i32) -> i32;
    #[link_name = "__kabi_wrap_ipclite_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_ipclite_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_ipclite_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (12 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn hwspin_lock_free(hwlock: *mut hwspinlock) -> i32;
    pub fn hwspin_lock_request_specific(id: u32) -> *mut hwspinlock;
    #[link_name = "__kabi_wrap_ipclite_hwspin_lock_timeout_irqsave"]
    pub fn hwspin_lock_timeout_irqsave(hwlock: *mut hwspinlock, to: u32, flags: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_ipclite_hwspin_unlock_irqrestore"]
    pub fn hwspin_unlock_irqrestore(hwlock: *mut hwspinlock, flags: *mut u64);
    #[link_name = "__kabi_wrap_ipclite_hwspin_unlock_raw"]
    pub fn hwspin_unlock_raw(hwlock: *mut hwspinlock);
    pub fn kobject_create_and_add(name: *const u8, parent: *mut kobject) -> *mut kobject;
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_ipclite_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_ipclite_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn vsnprintf(buf: *mut u8, size: u64, fmt: *const u8, args: __va_list) -> i32;
    // --- subsystem: qcom_ipc (3 symbols) ---
    pub fn mbox_client_txdone(chan: *mut mbox_chan, r: i32);
    pub fn mbox_request_channel(cl: *mut mbox_client, index: i32) -> *mut mbox_chan;
    pub fn mbox_send_message(chan: *mut mbox_chan, mssg: *mut core::ffi::c_void) -> i32;
    // --- subsystem: string (2 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (12 symbols) ---
    #[link_name = "__kabi_wrap_ipclite___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_ipclite_atomic_fetch_add"]
    pub fn atomic_fetch_add(i: i32, v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_ipclite_atomic_fetch_and"]
    pub fn atomic_fetch_and(i: i32, v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_ipclite_atomic_fetch_or"]
    pub fn atomic_fetch_or(i: i32, v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_ipclite_atomic_fetch_sub"]
    pub fn atomic_fetch_sub(i: i32, v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_ipclite_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_ipclite_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_ipclite_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_ipclite_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_ipclite_ipclite_1();
    pub fn __kabi_asm_ipclite_ipclite_2();
    pub fn __kabi_asm_ipclite_ipclite_3();
    pub fn __kabi_asm_ipclite_ipclite_4();
    pub fn __kabi_asm_ipclite_ipclite_5();
    pub fn __kabi_asm_ipclite_ipclite_6();
    pub fn __kabi_asm_ipclite_ipclite_7();
    pub fn __kabi_asm_ipclite_ipclite_8();
    pub fn __kabi_asm_ipclite_ipclite_9();
    pub fn __kabi_asm_ipclite_ipclite_10();
    pub fn __kabi_asm_ipclite_ipclite_11();
    pub fn __kabi_asm_ipclite_ipclite_12();
    pub fn __kabi_asm_ipclite_ipclite_13();
    pub fn __kabi_asm_ipclite_ipclite_14();
    pub fn __kabi_asm_ipclite_ipclite_15();
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut kernel_kobj: *mut kobject;
}
