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

// Kernel ABI Surface Summary (51 total, 12 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [io        ] 2 symbols
//   [log       ] 4 symbols
//   [mm        ] 1 symbols
//   [of        ] 4 symbols
//   [other     ] 28 symbols
//   [power_clk ] 4 symbols
//   [qcom_ipc  ] 2 symbols
//   [sync      ] 4 symbols
//   [time      ] 2 symbols

extern "C" {
    // --- subsystem: io (2 symbols) ---
    pub fn regmap_read(map: *mut regmap, reg: u32, val: *mut u32) -> i32;
    pub fn regmap_write(map: *mut regmap, reg: u32, val: u32) -> i32;
    // --- subsystem: log (4 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (1 symbols) ---
    #[link_name = "__kabi_wrap_swr_haptics_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    // --- subsystem: of (4 symbols) ---
    pub fn of_device_get_match_data(dev: *const device) -> *const core::ffi::c_void;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    #[link_name = "__kabi_wrap_swr_haptics_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_swr_haptics_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (28 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __devm_regmap_init_swr(dev: *mut swr_device, config: *const regmap_config, lock_key: *mut lock_class_key, lock_name: *const u8) -> *mut regmap;
    pub fn qcom_register_ssr_notifier(name: *const u8, nb: *mut notifier_block) -> *mut core::ffi::c_void;
    pub fn qcom_unregister_ssr_notifier(notify: *mut core::ffi::c_void, nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_swr_haptics_dlkm_snd_soc_component_get_drvdata"]
    pub fn snd_soc_component_get_drvdata(c: *mut snd_soc_component) -> *mut core::ffi::c_void;
    pub fn snd_soc_component_init_regmap(component: *mut snd_soc_component, regmap: *mut regmap);
    pub fn snd_soc_component_to_dapm(component: *mut snd_soc_component) -> *mut snd_soc_dapm_context;
    pub fn snd_soc_dapm_get_volsw(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_dapm_ignore_suspend(dapm: *mut snd_soc_dapm_context, pin: *const u8) -> i32;
    pub fn snd_soc_dapm_put_volsw(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_dapm_to_component(dapm: *mut snd_soc_dapm_context) -> *mut snd_soc_component;
    pub fn snd_soc_info_volsw(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_register_component(dev: *mut device, component_driver: *const snd_soc_component_driver, dai_drv: *mut snd_soc_dai_driver, num_dai: i32) -> i32;
    pub fn snd_soc_unregister_component_by_driver(dev: *mut device, component_driver: *const snd_soc_component_driver);
    pub fn swr_connect_port(dev: *mut swr_device, port_id: *mut u8, num_port: u8, ch_mask: *mut u8, ch_rate: *mut u32, num_ch: *mut u8, port_type: *mut u8) -> i32;
    pub fn swr_device_wakeup_unvote(dev: *mut swr_device) -> i32;
    pub fn swr_device_wakeup_vote(dev: *mut swr_device) -> i32;
    pub fn swr_disconnect_port(dev: *mut swr_device, port_id: *mut u8, num_port: u8, ch_mask: *mut u8, port_type: *mut u8) -> i32;
    pub fn swr_driver_register(drv: *mut swr_driver) -> i32;
    pub fn swr_driver_unregister(drv: *mut swr_driver);
    #[link_name = "__kabi_wrap_swr_haptics_dlkm_swr_get_dev_data"]
    pub fn swr_get_dev_data(dev: *const swr_device) -> *mut core::ffi::c_void;
    pub fn swr_get_logical_dev_num(dev: *mut swr_device, dev_id: u64, dev_num: *mut u8) -> i32;
    pub fn swr_remove_device(swr_dev: *mut swr_device);
    #[link_name = "__kabi_wrap_swr_haptics_dlkm_swr_set_dev_data"]
    pub fn swr_set_dev_data(dev: *mut swr_device, data: *mut core::ffi::c_void);
    pub fn swr_slvdev_datapath_control(swr_dev: *mut swr_device, dev_num: u8, enable: bool) -> i32;
    #[link_name = "__kabi_wrap_swr_haptics_dlkm_to_swr_device"]
    pub fn to_swr_device(dev: *mut device) -> *mut swr_device;
    // --- subsystem: power_clk (4 symbols) ---
    pub fn devm_regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: qcom_ipc (2 symbols) ---
    #[link_name = "__kabi_wrap_swr_haptics_dlkm_register_hboost_event_notifier"]
    pub fn register_hboost_event_notifier(nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_swr_haptics_dlkm_unregister_hboost_event_notifier"]
    pub fn unregister_hboost_event_notifier(nb: *mut notifier_block) -> i32;
    // --- subsystem: sync (4 symbols) ---
    #[link_name = "__kabi_wrap_swr_haptics_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_swr_haptics_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (2 symbols) ---
    pub fn msleep(msecs: u32);
    #[link_name = "__kabi_wrap_swr_haptics_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
