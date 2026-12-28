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

// Kernel ABI Surface Summary (67 total, 25 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 11 symbols
//   [io        ] 3 symbols
//   [irq_work  ] 9 symbols
//   [log       ] 5 symbols
//   [mm        ] 3 symbols
//   [of        ] 10 symbols
//   [other     ] 19 symbols
//   [power_clk ] 6 symbols
//   [string    ] 1 symbols

extern "C" {
    // --- subsystem: driver (11 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn devm_free_irq(dev: *mut device, irq: u32, dev_id: *mut core::ffi::c_void);
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn devm_pinctrl_put(p: *mut pinctrl);
    pub fn devm_regmap_add_irq_chip(dev: *mut device, map: *mut regmap, irq: i32, irq_flags: i32, irq_base: i32, chip: *const regmap_irq_chip, data: *mut *mut regmap_irq_chip_data) -> i32;
    pub fn devm_regmap_del_irq_chip(dev: *mut device, irq: i32, data: *mut regmap_irq_chip_data);
    pub fn devm_request_threaded_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    // --- subsystem: io (3 symbols) ---
    #[link_name = "__kabi_wrap_wcd_core_dlkm_ioread32"]
    pub fn ioread32(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_iowrite32"]
    pub fn iowrite32(value: u32, addr: *mut core::ffi::c_void);
    pub fn regmap_irq_get_virq(data: *mut regmap_irq_chip_data, irq: i32) -> i32;
    // --- subsystem: irq_work (9 symbols) ---
    pub fn disable_irq_nosync(irq: u32);
    pub fn enable_irq(irq: u32);
    #[link_name = "__kabi_wrap_wcd_core_dlkm_irq_create_mapping"]
    pub fn irq_create_mapping(domain: *mut irq_domain, hwirq: u64) -> u32;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_irq_domain_create_linear"]
    pub fn irq_domain_create_linear(fwnode: *mut fwnode_handle, size: u32, ops: *const irq_domain_ops, host_data: *mut core::ffi::c_void) -> *mut irq_domain;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_irq_find_mapping"]
    pub fn irq_find_mapping(domain: *mut irq_domain, hwirq: u64) -> u32;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_irq_set_chip_and_handler"]
    pub fn irq_set_chip_and_handler(irq: u32, chip: *const irq_chip, handle: Option<unsafe extern "C" fn(*mut irq_desc)>);
    #[link_name = "__kabi_wrap_wcd_core_dlkm_irq_set_lockdep_class"]
    pub fn irq_set_lockdep_class(irq: u32, lock_class: *mut lock_class_key, request_class: *mut lock_class_key);
    #[link_name = "__kabi_wrap_wcd_core_dlkm_irq_set_nested_thread"]
    pub fn irq_set_nested_thread(irq: u32, nest: bool);
    #[link_name = "__kabi_wrap_wcd_core_dlkm_irq_set_noprobe"]
    pub fn irq_set_noprobe(irq: u32);
    // --- subsystem: log (5 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_wcd_core_dlkm_devm_kcalloc"]
    pub fn devm_kcalloc(dev: *mut device, n: u64, size: u64, flags: u32) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_wcd_core_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    // --- subsystem: of (10 symbols) ---
    pub fn of_find_device_by_node(np: *mut device_node) -> *mut platform_device;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_of_property_count_u32_elems"]
    pub fn of_property_count_u32_elems(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (19 symbols) ---
    #[link_name = "__kabi_wrap_wcd_core_dlkm_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_wcd_core_dlkm___be32_to_cpup"]
    pub fn __be32_to_cpup(p: *const u32) -> u32;
    pub fn gpio_free(gpio: u32);
    #[link_name = "__kabi_wrap_wcd_core_dlkm_gpio_get_value_cansleep"]
    pub fn gpio_get_value_cansleep(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_gpio_is_valid"]
    pub fn gpio_is_valid(number: i32) -> bool;
    pub fn gpio_request(gpio: u32, label: *const u8) -> i32;
    pub fn handle_simple_irq(desc: *mut irq_desc);
    pub fn msm_gpio_mpm_wake_set(gpio: u32, enable: bool) -> i32;
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    pub fn snd_soc_component_lookup(dev: *mut device, driver_name: *const u8) -> *mut snd_soc_component;
    pub fn snd_soc_component_to_dapm(component: *mut snd_soc_component) -> *mut snd_soc_dapm_context;
    pub fn snd_soc_dapm_disable_pin(dapm: *mut snd_soc_dapm_context, pin: *const u8) -> i32;
    pub fn snd_soc_dapm_force_enable_pin(dapm: *mut snd_soc_dapm_context, pin: *const u8) -> i32;
    pub fn snd_soc_dapm_sync(dapm: *mut snd_soc_dapm_context) -> i32;
    #[link_name = "__kabi_wrap_wcd_core_dlkm_wcd9xxx_exit"]
    pub fn wcd9xxx_exit();
    #[link_name = "__kabi_wrap_wcd_core_dlkm_wcd9xxx_init"]
    pub fn wcd9xxx_init() -> i32;
    // --- subsystem: power_clk (6 symbols) ---
    pub fn devm_regulator_bulk_get(dev: *mut device, num_consumers: i32, consumers: *mut regulator_bulk_data) -> i32;
    pub fn regulator_count_voltages(regulator: *mut regulator) -> i32;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_set_load(regulator: *mut regulator, load_uA: i32) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: string (1 symbols) ---
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
