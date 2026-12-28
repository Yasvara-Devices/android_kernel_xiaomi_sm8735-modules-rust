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

// Kernel ABI Surface Summary (112 total, 40 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 5 symbols
//   [irq_work  ] 13 symbols
//   [log       ] 3 symbols
//   [mm        ] 5 symbols
//   [of        ] 11 symbols
//   [other     ] 51 symbols
//   [power_clk ] 4 symbols
//   [qcom_ipc  ] 2 symbols
//   [string    ] 8 symbols
//   [sync      ] 6 symbols
//   [time      ] 4 symbols

extern "C" {
    // --- subsystem: driver (5 symbols) ---
    #[link_name = "__kabi_wrap_st_fts_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn devm_pinctrl_put(p: *mut pinctrl);
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: irq_work (13 symbols) ---
    #[link_name = "__kabi_wrap_st_fts___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn disable_irq(irq: u32);
    pub fn disable_irq_nosync(irq: u32);
    #[link_name = "__kabi_wrap_st_fts_disable_irq_wake"]
    pub fn disable_irq_wake(irq: u32) -> i32;
    pub fn enable_irq(irq: u32);
    pub fn flush_work(work: *mut work_struct) -> bool;
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_st_fts_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_st_fts_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_st_fts_request_irq"]
    pub fn request_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    // --- subsystem: log (3 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn vprintk(fmt: *const u8, args: __va_list) -> i32;
    // --- subsystem: mm (5 symbols) ---
    #[link_name = "__kabi_wrap_st_fts__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_st_fts__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_st_fts__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_st_fts_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (11 symbols) ---
    pub fn of_count_phandle_with_args(np: *const device_node, list_name: *const u8, cells_name: *const u8) -> i32;
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    pub fn of_drm_find_panel(np: *const device_node) -> *mut drm_panel;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    #[link_name = "__kabi_wrap_st_fts_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_st_fts_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_st_fts_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_st_fts_of_property_read_string_array"]
    pub fn of_property_read_string_array(np: *const device_node, propname: *const u8, out_strs: *mut *const u8, sz: u64) -> i32;
    #[link_name = "__kabi_wrap_st_fts_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (51 symbols) ---
    #[link_name = "__kabi_wrap_st_fts_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_st_fts_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn __spi_register_driver(owner: *mut module, sdrv: *mut spi_driver) -> i32;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    #[link_name = "__kabi_wrap_st_fts_generic___clear_bit"]
    pub fn generic___clear_bit(nr: u64, addr: *mut u64);
    #[link_name = "__kabi_wrap_st_fts_generic___set_bit"]
    pub fn generic___set_bit(nr: u64, addr: *mut u64);
    #[link_name = "__kabi_wrap_st_fts_gpio_direction_input"]
    pub fn gpio_direction_input(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_st_fts_gpio_direction_output"]
    pub fn gpio_direction_output(gpio: u32, value: i32) -> i32;
    pub fn gpio_free(gpio: u32);
    pub fn gpio_request(gpio: u32, label: *const u8) -> i32;
    #[link_name = "__kabi_wrap_st_fts_gpio_set_value"]
    pub fn gpio_set_value(gpio: u32, value: i32);
    #[link_name = "__kabi_wrap_st_fts_gpio_to_irq"]
    pub fn gpio_to_irq(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_st_fts_i2c_check_functionality"]
    pub fn i2c_check_functionality(adap: *mut i2c_adapter, func: u32) -> bool;
    pub fn i2c_del_driver(driver: *mut i2c_driver);
    #[link_name = "__kabi_wrap_st_fts_i2c_get_clientdata"]
    pub fn i2c_get_clientdata(client: *const i2c_client) -> *mut core::ffi::c_void;
    pub fn i2c_register_driver(owner: *mut module, driver: *mut i2c_driver) -> i32;
    #[link_name = "__kabi_wrap_st_fts_i2c_set_clientdata"]
    pub fn i2c_set_clientdata(client: *mut i2c_client, data: *mut core::ffi::c_void);
    pub fn i2c_transfer(adap: *mut i2c_adapter, msgs: *mut i2c_msg, num: i32) -> i32;
    pub fn input_allocate_device() -> *mut input_dev;
    pub fn input_free_device(dev: *mut input_dev);
    pub fn input_mt_init_slots(dev: *mut input_dev, num_slots: u32, flags: u32) -> i32;
    pub fn input_mt_report_slot_state(dev: *mut input_dev, tool_type: u32, active: bool) -> bool;
    #[link_name = "__kabi_wrap_st_fts_input_mt_slot"]
    pub fn input_mt_slot(dev: *mut input_dev, slot: i32);
    pub fn input_register_device(arg0: *mut input_dev) -> i32;
    #[link_name = "__kabi_wrap_st_fts_input_report_abs"]
    pub fn input_report_abs(dev: *mut input_dev, code: u32, value: i32);
    #[link_name = "__kabi_wrap_st_fts_input_report_key"]
    pub fn input_report_key(dev: *mut input_dev, code: u32, value: i32);
    pub fn input_set_abs_params(dev: *mut input_dev, axis: u32, min: i32, max: i32, fuzz: i32, flat: i32);
    #[link_name = "__kabi_wrap_st_fts_input_sync"]
    pub fn input_sync(dev: *mut input_dev);
    pub fn input_unregister_device(arg0: *mut input_dev);
    #[link_name = "__kabi_wrap_st_fts_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_st_fts_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn ns_to_timespec64(nsec: i64) -> timespec64;
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    pub fn qts_client_register(qts_vendor_data: *mut qts_vendor_data) -> i32;
    pub fn qts_client_unregister();
    pub fn release_firmware(fw: *const firmware);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    pub fn request_firmware_direct(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_st_fts_spi_get_drvdata"]
    pub fn spi_get_drvdata(spi: *const spi_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_st_fts_spi_message_add_tail"]
    pub fn spi_message_add_tail(t: *mut spi_transfer, m: *mut spi_message);
    #[link_name = "__kabi_wrap_st_fts_spi_message_init"]
    pub fn spi_message_init(m: *mut spi_message);
    #[link_name = "__kabi_wrap_st_fts_spi_set_drvdata"]
    pub fn spi_set_drvdata(spi: *mut spi_device, data: *mut core::ffi::c_void);
    pub fn spi_setup(spi: *mut spi_device) -> i32;
    pub fn spi_sync(spi: *mut spi_device, message: *mut spi_message) -> i32;
    #[link_name = "__kabi_wrap_st_fts_spi_unregister_driver"]
    pub fn spi_unregister_driver(sdrv: *mut spi_driver);
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn wakeup_source_register(dev: *mut device, name: *const u8) -> *mut wakeup_source;
    pub fn wakeup_source_unregister(ws: *mut wakeup_source);
    // --- subsystem: power_clk (4 symbols) ---
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn regulator_put(regulator: *mut regulator);
    // --- subsystem: qcom_ipc (2 symbols) ---
    pub fn panel_event_notifier_register(tag: u32, client_handle: u32, panel: *mut drm_panel, notif_handler: Option<unsafe extern "C" fn(u32, *mut panel_event_notification, *mut core::ffi::c_void)>, pvt_data: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn panel_event_notifier_unregister(cookie: *mut core::ffi::c_void);
    // --- subsystem: string (8 symbols) ---
    pub fn kstrdup(s: *const u8, gfp: u32) -> *mut u8;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (6 symbols) ---
    #[link_name = "__kabi_wrap_st_fts___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_st_fts_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_is_locked(lock: *mut mutex) -> bool;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_trylock(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (4 symbols) ---
    pub fn ktime_get() -> i64;
    pub fn msleep(msecs: u32);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_st_fts_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
