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

// Kernel ABI Surface Summary (60 total, 28 static-inline wrappers in kabi_glue.c, 1 asm helpers):
//   [driver    ] 8 symbols
//   [io        ] 2 symbols
//   [log       ] 5 symbols
//   [mm        ] 2 symbols
//   [of        ] 2 symbols
//   [other     ] 25 symbols
//   [power_clk ] 11 symbols
//   [sync      ] 4 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (8 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn devm_pinctrl_register(dev: *mut device, pctldesc: *const pinctrl_desc, driver_data: *mut core::ffi::c_void) -> *mut pinctrl_dev;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    // --- subsystem: io (2 symbols) ---
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_ioread32"]
    pub fn ioread32(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_iowrite32"]
    pub fn iowrite32(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: log (5 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_seq_puts"]
    pub fn seq_puts(m: *mut seq_file, s: *const u8);
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_devm_kcalloc"]
    pub fn devm_kcalloc(dev: *mut device, n: u64, size: u64, flags: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    // --- subsystem: of (2 symbols) ---
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (25 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn audio_notifier_deregister(client_name: *mut u8) -> i32;
    pub fn audio_notifier_probe_status() -> bool;
    pub fn audio_notifier_register(client_name: *mut u8, domain: i32, nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    pub fn digital_cdc_rsc_mgr_hw_vote_disable(vote_handle: *mut clk, dev: *mut device);
    pub fn digital_cdc_rsc_mgr_hw_vote_enable(vote_handle: *mut clk, dev: *mut device) -> i32;
    pub fn digital_cdc_rsc_mgr_hw_vote_reset(vote_handle: *mut clk);
    pub fn gpiochip_add_data_with_key(gc: *mut gpio_chip, data: *mut core::ffi::c_void, lock_key: *mut lock_class_key, request_key: *mut lock_class_key) -> i32;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_gpiochip_add_pin_range"]
    pub fn gpiochip_add_pin_range(gc: *mut gpio_chip, pinctl_name: *const u8, gpio_offset: u32, pin_offset: u32, npins: u32) -> i32;
    pub fn gpiochip_generic_free(gc: *mut gpio_chip, offset: u32);
    pub fn gpiochip_generic_request(gc: *mut gpio_chip, offset: u32) -> i32;
    pub fn gpiochip_get_data(gc: *mut gpio_chip) -> *mut core::ffi::c_void;
    pub fn gpiochip_remove(gc: *mut gpio_chip);
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_pinconf_generic_dt_node_to_map_group"]
    pub fn pinconf_generic_dt_node_to_map_group(pctldev: *mut pinctrl_dev, np_config: *mut device_node, map: *mut *mut pinctrl_map, num_maps: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_pinconf_to_config_argument"]
    pub fn pinconf_to_config_argument(config: u64) -> u32;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_pinconf_to_config_packed"]
    pub fn pinconf_to_config_packed(param: u32, argument: u32) -> u64;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_pinconf_to_config_param"]
    pub fn pinconf_to_config_param(config: u64) -> u32;
    pub fn pinctrl_utils_free_map(pctldev: *mut pinctrl_dev, map: *mut pinctrl_map, num_maps: u32);
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn snd_event_client_deregister(dev: *mut device) -> i32;
    pub fn snd_event_client_register(dev: *mut device, snd_ev_ops: *const snd_event_ops, data: *mut core::ffi::c_void) -> i32;
    pub fn snd_event_notify(dev: *mut device, state: u32) -> i32;
    // --- subsystem: power_clk (11 symbols) ---
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_disable"]
    pub fn pm_runtime_disable(dev: *mut device);
    pub fn pm_runtime_enable(dev: *mut device);
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_enabled"]
    pub fn pm_runtime_enabled(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_mark_last_busy"]
    pub fn pm_runtime_mark_last_busy(dev: *mut device);
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_put_autosuspend"]
    pub fn pm_runtime_put_autosuspend(dev: *mut device) -> i32;
    pub fn pm_runtime_set_autosuspend_delay(dev: *mut device, delay: i32);
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_set_suspended"]
    pub fn pm_runtime_set_suspended(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_suspended"]
    pub fn pm_runtime_suspended(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_pm_runtime_use_autosuspend"]
    pub fn pm_runtime_use_autosuspend(dev: *mut device);
    // --- subsystem: sync (4 symbols) ---
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_pinctrl_lpi_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (1 symbols) ---
    pub fn msleep(msecs: u32);
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_pinctrl_lpi_dlkm_pinctrl_lpi_1();
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
