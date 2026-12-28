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

// Kernel ABI Surface Summary (92 total, 36 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 1 symbols
//   [irq_work  ] 13 symbols
//   [log       ] 2 symbols
//   [mm        ] 5 symbols
//   [of        ] 3 symbols
//   [other     ] 40 symbols
//   [power_clk ] 6 symbols
//   [string    ] 3 symbols
//   [sync      ] 16 symbols
//   [time      ] 2 symbols
//   [uaccess   ] 1 symbols

extern "C" {
    // --- subsystem: driver (1 symbols) ---
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    // --- subsystem: irq_work (13 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_disable_irq_wake"]
    pub fn disable_irq_wake(irq: u32) -> i32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_enable_irq_wake"]
    pub fn enable_irq_wake(irq: u32) -> i32;
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    pub fn request_any_context_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (2 symbols) ---
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (5 symbols) ---
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (3 symbols) ---
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (40 symbols) ---
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca___kfifo_alloc"]
    pub fn __kfifo_alloc(fifo: *mut __kfifo, size: u32, esize: u64, gfp_mask: u32) -> i32;
    pub fn __kfifo_in(fifo: *mut __kfifo, buf: *const core::ffi::c_void, len: u32) -> u32;
    pub fn __kfifo_in_r(fifo: *mut __kfifo, buf: *const core::ffi::c_void, len: u32, recsize: u64) -> u32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca___kfifo_int_must_check_helper"]
    pub fn __kfifo_int_must_check_helper(val: i32) -> i32;
    pub fn __kfifo_out(fifo: *mut __kfifo, buf: *mut core::ffi::c_void, len: u32) -> u32;
    pub fn __kfifo_out_r(fifo: *mut __kfifo, buf: *mut core::ffi::c_void, len: u32, recsize: u64) -> u32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca___kfifo_uint_must_check_helper"]
    pub fn __kfifo_uint_must_check_helper(val: u32) -> u32;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_gpio_direction_input"]
    pub fn gpio_direction_input(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_gpio_direction_output"]
    pub fn gpio_direction_output(gpio: u32, value: i32) -> i32;
    pub fn gpio_free(gpio: u32);
    pub fn gpio_request(gpio: u32, label: *const u8) -> i32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_gpio_to_irq"]
    pub fn gpio_to_irq(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_i2c_check_functionality"]
    pub fn i2c_check_functionality(adap: *mut i2c_adapter, func: u32) -> bool;
    pub fn i2c_del_driver(driver: *mut i2c_driver);
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_i2c_get_clientdata"]
    pub fn i2c_get_clientdata(client: *const i2c_client) -> *mut core::ffi::c_void;
    pub fn i2c_register_driver(owner: *mut module, driver: *mut i2c_driver) -> i32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_i2c_set_clientdata"]
    pub fn i2c_set_clientdata(client: *mut i2c_client, data: *mut core::ffi::c_void);
    pub fn i2c_transfer(adap: *mut i2c_adapter, msgs: *mut i2c_msg, num: i32) -> i32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_poll_wait"]
    pub fn poll_wait(filp: *mut file, wait_address: *mut wait_queue_head, p: *mut poll_table_struct);
    pub fn schedule();
    pub fn v4l2_ctrl_handler_free(hdl: *mut v4l2_ctrl_handler) -> i32;
    pub fn v4l2_device_register(dev: *mut device, v4l2_dev: *mut v4l2_device) -> i32;
    pub fn v4l2_device_unregister(v4l2_dev: *mut v4l2_device);
    pub fn video_devdata(file: *mut file) -> *mut video_device;
    pub fn video_device_release_empty(vdev: *mut video_device);
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_video_drvdata"]
    pub fn video_drvdata(file: *mut file) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_video_get_drvdata"]
    pub fn video_get_drvdata(vdev: *mut video_device) -> *mut core::ffi::c_void;
    pub fn video_ioctl2(file: *mut file, cmd: u32, arg: u64) -> i64;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_video_is_registered"]
    pub fn video_is_registered(vdev: *mut video_device) -> i32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_video_register_device"]
    pub fn video_register_device(vdev: *mut video_device, r#type: u32, nr: i32) -> i32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_video_set_drvdata"]
    pub fn video_set_drvdata(vdev: *mut video_device, data: *mut core::ffi::c_void);
    pub fn video_unregister_device(vdev: *mut video_device);
    // --- subsystem: power_clk (6 symbols) ---
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn regulator_put(regulator: *mut regulator);
    pub fn regulator_set_load(regulator: *mut regulator, load_uA: i32) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: string (3 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    // --- subsystem: sync (16 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_atomic_inc_return"]
    pub fn atomic_inc_return(v: *mut atomic_t) -> i32;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn complete(arg0: *mut completion);
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- subsystem: time (2 symbols) ---
    pub fn msleep(msecs: u32);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    // --- subsystem: uaccess (1 symbols) ---
    #[link_name = "__kabi_wrap_radio_i2c_rtc6226_qca_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut system_dfl_long_wq: *mut workqueue_struct;
    pub static mut system_dfl_wq: *mut workqueue_struct;
    pub static mut system_freezable_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_freezable_wq: *mut workqueue_struct;
    pub static mut system_highpri_wq: *mut workqueue_struct;
    pub static mut system_long_wq: *mut workqueue_struct;
    pub static mut system_percpu_wq: *mut workqueue_struct;
    pub static mut system_power_efficient_wq: *mut workqueue_struct;
}
