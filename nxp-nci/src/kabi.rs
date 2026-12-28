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

// Kernel ABI Surface Summary (79 total, 32 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 10 symbols
//   [irq_work  ] 6 symbols
//   [log       ] 2 symbols
//   [mm        ] 2 symbols
//   [of        ] 5 symbols
//   [other     ] 29 symbols
//   [power_clk ] 6 symbols
//   [string    ] 2 symbols
//   [sync      ] 13 symbols
//   [time      ] 1 symbols
//   [uaccess   ] 3 symbols

extern "C" {
    // --- subsystem: driver (10 symbols) ---
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    #[link_name = "__kabi_wrap_nxp_nci_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    #[link_name = "__kabi_wrap_nxp_nci_device_init_wakeup"]
    pub fn device_init_wakeup(dev: *mut device, enable: bool) -> i32;
    #[link_name = "__kabi_wrap_nxp_nci_device_may_wakeup"]
    pub fn device_may_wakeup(dev: *mut device) -> bool;
    // --- subsystem: irq_work (6 symbols) ---
    pub fn disable_irq_nosync(irq: u32);
    #[link_name = "__kabi_wrap_nxp_nci_disable_irq_wake"]
    pub fn disable_irq_wake(irq: u32) -> i32;
    pub fn enable_irq(irq: u32);
    #[link_name = "__kabi_wrap_nxp_nci_enable_irq_wake"]
    pub fn enable_irq_wake(irq: u32) -> i32;
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_nxp_nci_request_irq"]
    pub fn request_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    // --- subsystem: log (2 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_nxp_nci__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (5 symbols) ---
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_nxp_nci_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_nxp_nci_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_property_read_u32_index(np: *const device_node, propname: *const u8, index: u32, out_value: *mut u32) -> i32;
    // --- subsystem: other (29 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_nxp_nci_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_nxp_nci_gpio_direction_input"]
    pub fn gpio_direction_input(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_nxp_nci_gpio_direction_output"]
    pub fn gpio_direction_output(gpio: u32, value: i32) -> i32;
    pub fn gpio_free(gpio: u32);
    #[link_name = "__kabi_wrap_nxp_nci_gpio_get_value"]
    pub fn gpio_get_value(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_nxp_nci_gpio_is_valid"]
    pub fn gpio_is_valid(number: i32) -> bool;
    pub fn gpio_request(gpio: u32, label: *const u8) -> i32;
    #[link_name = "__kabi_wrap_nxp_nci_gpio_set_value"]
    pub fn gpio_set_value(gpio: u32, value: i32);
    #[link_name = "__kabi_wrap_nxp_nci_gpio_to_irq"]
    pub fn gpio_to_irq(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_nxp_nci_i2c_check_functionality"]
    pub fn i2c_check_functionality(adap: *mut i2c_adapter, func: u32) -> bool;
    pub fn i2c_del_driver(driver: *mut i2c_driver);
    #[link_name = "__kabi_wrap_nxp_nci_i2c_get_clientdata"]
    pub fn i2c_get_clientdata(client: *const i2c_client) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_nxp_nci_i2c_master_recv"]
    pub fn i2c_master_recv(client: *const i2c_client, buf: *mut u8, count: i32) -> i32;
    #[link_name = "__kabi_wrap_nxp_nci_i2c_master_send"]
    pub fn i2c_master_send(client: *const i2c_client, buf: *const u8, count: i32) -> i32;
    pub fn i2c_register_driver(owner: *mut module, driver: *mut i2c_driver) -> i32;
    #[link_name = "__kabi_wrap_nxp_nci_i2c_set_clientdata"]
    pub fn i2c_set_clientdata(client: *mut i2c_client, data: *mut core::ffi::c_void);
    pub fn ipc_log_context_create(max_num_pages: i32, modname: *const u8, feature_version: u32) -> *mut core::ffi::c_void;
    pub fn ipc_log_context_destroy(ctxt: *mut core::ffi::c_void) -> i32;
    pub fn ipc_log_string(ilctxt: *mut core::ffi::c_void, fmt: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_nxp_nci_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_nxp_nci_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn msm_gpio_mpm_wake_set(gpio: u32, enable: bool) -> i32;
    #[link_name = "__kabi_wrap_nxp_nci_pm_wakeup_event"]
    pub fn pm_wakeup_event(dev: *mut device, msec: u32);
    pub fn schedule();
    pub fn schedule_timeout(timeout: i64) -> i64;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    // --- subsystem: power_clk (6 symbols) ---
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn regulator_put(regulator: *mut regulator);
    pub fn regulator_set_load(regulator: *mut regulator, load_uA: i32) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: string (2 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (13 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_nxp_nci___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    #[link_name = "__kabi_wrap_nxp_nci_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_trylock(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_nxp_nci_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_nxp_nci_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_nxp_nci_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (3 symbols) ---
    #[link_name = "__kabi_wrap_nxp_nci_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_nxp_nci_copy_struct_from_user"]
    pub fn copy_struct_from_user(dst: *mut core::ffi::c_void, ksize: u64, src: *const core::ffi::c_void, usize: u64) -> i32;
    #[link_name = "__kabi_wrap_nxp_nci_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
