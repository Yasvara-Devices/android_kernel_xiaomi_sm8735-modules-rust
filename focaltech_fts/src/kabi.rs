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

// Kernel ABI Surface Summary (114 total, 42 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 4 symbols
//   [irq_work  ] 12 symbols
//   [log       ] 4 symbols
//   [mm        ] 5 symbols
//   [of        ] 13 symbols
//   [other     ] 48 symbols
//   [power_clk ] 7 symbols
//   [qcom_ipc  ] 2 symbols
//   [string    ] 5 symbols
//   [sync      ] 9 symbols
//   [time      ] 3 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (4 symbols) ---
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn devm_pinctrl_put(p: *mut pinctrl);
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: irq_work (12 symbols) ---
    #[link_name = "__kabi_wrap_focaltech_fts___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn disable_irq_nosync(irq: u32);
    #[link_name = "__kabi_wrap_focaltech_fts_disable_irq_wake"]
    pub fn disable_irq_wake(irq: u32) -> i32;
    pub fn enable_irq(irq: u32);
    #[link_name = "__kabi_wrap_focaltech_fts_enable_irq_wake"]
    pub fn enable_irq_wake(irq: u32) -> i32;
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    pub fn irq_to_desc(irq: u32) -> *mut irq_desc;
    #[link_name = "__kabi_wrap_focaltech_fts_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    pub fn request_threaded_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    // --- subsystem: log (4 symbols) ---
    pub fn _dev_warn(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (5 symbols) ---
    #[link_name = "__kabi_wrap_focaltech_fts__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_focaltech_fts__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn vfree(addr: *const core::ffi::c_void);
    pub fn vmalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: of (13 symbols) ---
    pub fn of_count_phandle_with_args(np: *const device_node, list_name: *const u8, cells_name: *const u8) -> i32;
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    pub fn of_drm_find_panel(np: *const device_node) -> *mut drm_panel;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_focaltech_fts_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_focaltech_fts_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_of_property_read_string_array"]
    pub fn of_property_read_string_array(np: *const device_node, propname: *const u8, out_strs: *mut *const u8, sz: u64) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (48 symbols) ---
    #[link_name = "__kabi_wrap_focaltech_fts_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_focaltech_fts_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn __spi_register_driver(owner: *mut module, sdrv: *mut spi_driver) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_generic___set_bit"]
    pub fn generic___set_bit(nr: u64, addr: *mut u64);
    #[link_name = "__kabi_wrap_focaltech_fts_gpio_direction_input"]
    pub fn gpio_direction_input(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_gpio_direction_output"]
    pub fn gpio_direction_output(gpio: u32, value: i32) -> i32;
    pub fn gpio_free(gpio: u32);
    #[link_name = "__kabi_wrap_focaltech_fts_gpio_is_valid"]
    pub fn gpio_is_valid(number: i32) -> bool;
    pub fn gpio_request(gpio: u32, label: *const u8) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_gpio_to_irq"]
    pub fn gpio_to_irq(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_i2c_check_functionality"]
    pub fn i2c_check_functionality(adap: *mut i2c_adapter, func: u32) -> bool;
    pub fn i2c_del_driver(driver: *mut i2c_driver);
    #[link_name = "__kabi_wrap_focaltech_fts_i2c_get_clientdata"]
    pub fn i2c_get_clientdata(client: *const i2c_client) -> *mut core::ffi::c_void;
    pub fn i2c_register_driver(owner: *mut module, driver: *mut i2c_driver) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_i2c_set_clientdata"]
    pub fn i2c_set_clientdata(client: *mut i2c_client, data: *mut core::ffi::c_void);
    pub fn i2c_transfer(adap: *mut i2c_adapter, msgs: *mut i2c_msg, num: i32) -> i32;
    pub fn input_allocate_device() -> *mut input_dev;
    pub fn input_free_device(dev: *mut input_dev);
    pub fn input_mt_init_slots(dev: *mut input_dev, num_slots: u32, flags: u32) -> i32;
    pub fn input_mt_report_slot_state(dev: *mut input_dev, tool_type: u32, active: bool) -> bool;
    #[link_name = "__kabi_wrap_focaltech_fts_input_mt_slot"]
    pub fn input_mt_slot(dev: *mut input_dev, slot: i32);
    pub fn input_register_device(arg0: *mut input_dev) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_input_report_abs"]
    pub fn input_report_abs(dev: *mut input_dev, code: u32, value: i32);
    #[link_name = "__kabi_wrap_focaltech_fts_input_report_key"]
    pub fn input_report_key(dev: *mut input_dev, code: u32, value: i32);
    pub fn input_set_abs_params(dev: *mut input_dev, axis: u32, min: i32, max: i32, fuzz: i32, flat: i32);
    pub fn input_set_capability(dev: *mut input_dev, r#type: u32, code: u32);
    #[link_name = "__kabi_wrap_focaltech_fts_input_set_drvdata"]
    pub fn input_set_drvdata(dev: *mut input_dev, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_focaltech_fts_input_sync"]
    pub fn input_sync(dev: *mut input_dev);
    pub fn input_unregister_device(arg0: *mut input_dev);
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    pub fn proc_create(name: *const u8, mode: u16, parent: *mut proc_dir_entry, proc_ops: *const proc_ops) -> *mut proc_dir_entry;
    pub fn proc_remove(arg0: *mut proc_dir_entry);
    pub fn qts_client_register(qts_vendor_data: *mut qts_vendor_data) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_spi_get_drvdata"]
    pub fn spi_get_drvdata(spi: *const spi_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_focaltech_fts_spi_message_add_tail"]
    pub fn spi_message_add_tail(t: *mut spi_transfer, m: *mut spi_message);
    #[link_name = "__kabi_wrap_focaltech_fts_spi_message_init"]
    pub fn spi_message_init(m: *mut spi_message);
    #[link_name = "__kabi_wrap_focaltech_fts_spi_set_drvdata"]
    pub fn spi_set_drvdata(spi: *mut spi_device, data: *mut core::ffi::c_void);
    pub fn spi_setup(spi: *mut spi_device) -> i32;
    pub fn spi_sync(spi: *mut spi_device, message: *mut spi_message) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_spi_unregister_driver"]
    pub fn spi_unregister_driver(sdrv: *mut spi_driver);
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    // --- subsystem: power_clk (7 symbols) ---
    pub fn regulator_count_voltages(regulator: *mut regulator) -> i32;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn regulator_put(regulator: *mut regulator);
    pub fn regulator_set_load(regulator: *mut regulator, load_uA: i32) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: qcom_ipc (2 symbols) ---
    pub fn panel_event_notifier_register(tag: u32, client_handle: u32, panel: *mut drm_panel, notif_handler: Option<unsafe extern "C" fn(u32, *mut panel_event_notification, *mut core::ffi::c_void)>, pvt_data: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn panel_event_notifier_unregister(cookie: *mut core::ffi::c_void);
    // --- subsystem: string (5 symbols) ---
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    // --- subsystem: sync (9 symbols) ---
    #[link_name = "__kabi_wrap_focaltech_fts___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_focaltech_fts_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_focaltech_fts_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_trylock(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_focaltech_fts_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_focaltech_fts_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: time (3 symbols) ---
    pub fn msleep(msecs: u32);
    #[link_name = "__kabi_wrap_focaltech_fts_udelay"]
    pub fn udelay(usec: u64);
    #[link_name = "__kabi_wrap_focaltech_fts_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_focaltech_fts_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_focaltech_fts_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
