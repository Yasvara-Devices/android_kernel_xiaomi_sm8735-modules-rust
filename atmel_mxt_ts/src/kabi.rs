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

// Kernel ABI Surface Summary (96 total, 27 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 8 symbols
//   [irq_work  ] 3 symbols
//   [log       ] 7 symbols
//   [mm        ] 7 symbols
//   [of        ] 8 symbols
//   [other     ] 41 symbols
//   [power_clk ] 7 symbols
//   [qcom_ipc  ] 2 symbols
//   [string    ] 6 symbols
//   [sync      ] 5 symbols
//   [time      ] 2 symbols

extern "C" {
    // --- subsystem: driver (8 symbols) ---
    #[link_name = "__kabi_wrap_atmel_mxt_ts_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    pub fn device_property_present(dev: *const device, propname: *const u8) -> bool;
    pub fn device_property_read_u32_array(dev: *const device, propname: *const u8, val: *mut u32, nval: u64) -> i32;
    pub fn devm_gpiod_get_optional(dev: *mut device, con_id: *const u8, flags: u32) -> *mut gpio_desc;
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn devm_request_threaded_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: irq_work (3 symbols) ---
    pub fn disable_irq(irq: u32);
    pub fn enable_irq(irq: u32);
    pub fn irq_get_irq_data(irq: u32) -> *mut irq_data;
    // --- subsystem: log (7 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _dev_warn(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (7 symbols) ---
    #[link_name = "__kabi_wrap_atmel_mxt_ts__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_atmel_mxt_ts__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_atmel_mxt_ts__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_devm_kmalloc_array"]
    pub fn devm_kmalloc_array(dev: *mut device, n: u64, size: u64, flags: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn krealloc_node_align_noprof(objp: *const core::ffi::c_void, new_size: u64, align: u64, flags: u32, nid: i32) -> *mut core::ffi::c_void;
    // --- subsystem: of (8 symbols) ---
    pub fn of_count_phandle_with_args(np: *const device_node, list_name: *const u8, cells_name: *const u8) -> i32;
    pub fn of_drm_find_panel(np: *const device_node) -> *mut drm_panel;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_atmel_mxt_ts_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (41 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn desc_to_gpio(desc: *const gpio_desc) -> i32;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_generic___set_bit"]
    pub fn generic___set_bit(nr: u64, addr: *mut u64);
    #[link_name = "__kabi_wrap_atmel_mxt_ts_get_unaligned_le16"]
    pub fn get_unaligned_le16(p: *const core::ffi::c_void) -> u16;
    pub fn gpiod_direction_input(desc: *mut gpio_desc) -> i32;
    pub fn gpiod_direction_output(desc: *mut gpio_desc, value: i32) -> i32;
    pub fn gpiod_set_value(desc: *mut gpio_desc, value: i32) -> i32;
    pub fn gpiod_to_irq(desc: *const gpio_desc) -> i32;
    pub fn i2c_del_driver(driver: *mut i2c_driver);
    #[link_name = "__kabi_wrap_atmel_mxt_ts_i2c_get_clientdata"]
    pub fn i2c_get_clientdata(client: *const i2c_client) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_i2c_master_send"]
    pub fn i2c_master_send(client: *const i2c_client, buf: *const u8, count: i32) -> i32;
    pub fn i2c_register_driver(owner: *mut module, driver: *mut i2c_driver) -> i32;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_i2c_set_clientdata"]
    pub fn i2c_set_clientdata(client: *mut i2c_client, data: *mut core::ffi::c_void);
    pub fn i2c_transfer(adap: *mut i2c_adapter, msgs: *mut i2c_msg, num: i32) -> i32;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_input_abs_set_res"]
    pub fn input_abs_set_res(dev: *mut input_dev, axis: u32, val: i32);
    pub fn input_allocate_device() -> *mut input_dev;
    pub fn input_free_device(dev: *mut input_dev);
    pub fn input_mt_init_slots(dev: *mut input_dev, num_slots: u32, flags: u32) -> i32;
    pub fn input_mt_report_pointer_emulation(dev: *mut input_dev, use_count: bool);
    #[link_name = "__kabi_wrap_atmel_mxt_ts_input_mt_report_slot_inactive"]
    pub fn input_mt_report_slot_inactive(dev: *mut input_dev);
    pub fn input_mt_report_slot_state(dev: *mut input_dev, tool_type: u32, active: bool) -> bool;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_input_mt_slot"]
    pub fn input_mt_slot(dev: *mut input_dev, slot: i32);
    pub fn input_register_device(arg0: *mut input_dev) -> i32;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_input_report_abs"]
    pub fn input_report_abs(dev: *mut input_dev, code: u32, value: i32);
    #[link_name = "__kabi_wrap_atmel_mxt_ts_input_report_key"]
    pub fn input_report_key(dev: *mut input_dev, code: u32, value: i32);
    pub fn input_set_abs_params(dev: *mut input_dev, axis: u32, min: i32, max: i32, fuzz: i32, flat: i32);
    pub fn input_set_capability(dev: *mut input_dev, r#type: u32, code: u32);
    #[link_name = "__kabi_wrap_atmel_mxt_ts_input_set_drvdata"]
    pub fn input_set_drvdata(dev: *mut input_dev, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_atmel_mxt_ts_input_sync"]
    pub fn input_sync(dev: *mut input_dev);
    pub fn input_unregister_device(arg0: *mut input_dev);
    #[link_name = "__kabi_wrap_atmel_mxt_ts_irqd_is_level_type"]
    pub fn irqd_is_level_type(d: *mut irq_data) -> bool;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_atmel_mxt_ts_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    pub fn request_firmware_nowait(module: *mut module, uevent: bool, name: *const u8, device: *mut device, gfp: u32, context: *mut core::ffi::c_void, cont: Option<unsafe extern "C" fn(*const firmware, *mut core::ffi::c_void)>) -> i32;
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
    // --- subsystem: string (6 symbols) ---
    pub fn kmemdup_nul(s: *const u8, len: u64, gfp: u32) -> *mut u8;
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    // --- subsystem: sync (5 symbols) ---
    pub fn complete(arg0: *mut completion);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_atmel_mxt_ts_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    pub fn wait_for_completion_interruptible_timeout(x: *mut completion, timeout: u64) -> i64;
    // --- subsystem: time (2 symbols) ---
    pub fn msleep(msecs: u32);
    #[link_name = "__kabi_wrap_atmel_mxt_ts_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
