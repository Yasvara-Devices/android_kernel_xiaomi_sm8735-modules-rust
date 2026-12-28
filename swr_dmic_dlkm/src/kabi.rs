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

// Kernel ABI Surface Summary (50 total, 12 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 1 symbols
//   [log       ] 5 symbols
//   [mm        ] 3 symbols
//   [of        ] 6 symbols
//   [other     ] 27 symbols
//   [string    ] 7 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (1 symbols) ---
    #[link_name = "__kabi_wrap_swr_dmic_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    // --- subsystem: log (5 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _dev_warn(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_swr_dmic_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_swr_dmic_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (6 symbols) ---
    pub fn of_find_device_by_node(np: *mut device_node) -> *mut platform_device;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    #[link_name = "__kabi_wrap_swr_dmic_dlkm_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_swr_dmic_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_swr_dmic_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (27 symbols) ---
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_swr_dmic_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_swr_dmic_dlkm_snd_soc_component_get_drvdata"]
    pub fn snd_soc_component_get_drvdata(c: *mut snd_soc_component) -> *mut core::ffi::c_void;
    pub fn snd_soc_component_lookup(dev: *mut device, driver_name: *const u8) -> *mut snd_soc_component;
    pub fn snd_soc_component_to_dapm(component: *mut snd_soc_component) -> *mut snd_soc_dapm_context;
    pub fn snd_soc_dapm_get_volsw(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_dapm_ignore_suspend(dapm: *mut snd_soc_dapm_context, pin: *const u8) -> i32;
    pub fn snd_soc_dapm_put_volsw(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_dapm_sync(dapm: *mut snd_soc_dapm_context) -> i32;
    pub fn snd_soc_dapm_to_component(dapm: *mut snd_soc_dapm_context) -> *mut snd_soc_component;
    pub fn snd_soc_info_enum_double(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_info_volsw(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_register_component(dev: *mut device, component_driver: *const snd_soc_component_driver, dai_drv: *mut snd_soc_dai_driver, num_dai: i32) -> i32;
    pub fn snd_soc_unregister_component_by_driver(dev: *mut device, component_driver: *const snd_soc_component_driver);
    pub fn swr_connect_port(dev: *mut swr_device, port_id: *mut u8, num_port: u8, ch_mask: *mut u8, ch_rate: *mut u32, num_ch: *mut u8, port_type: *mut u8) -> i32;
    pub fn swr_disconnect_port(dev: *mut swr_device, port_id: *mut u8, num_port: u8, ch_mask: *mut u8, port_type: *mut u8) -> i32;
    pub fn swr_driver_register(drv: *mut swr_driver) -> i32;
    pub fn swr_driver_unregister(drv: *mut swr_driver);
    #[link_name = "__kabi_wrap_swr_dmic_dlkm_swr_get_dev_data"]
    pub fn swr_get_dev_data(dev: *const swr_device) -> *mut core::ffi::c_void;
    pub fn swr_get_logical_dev_num(dev: *mut swr_device, dev_id: u64, dev_num: *mut u8) -> i32;
    pub fn swr_init_port_params(dev: *mut swr_device, num_ports: u32, pp: *mut swr_dev_frame_config) -> i32;
    pub fn swr_remove_device(swr_dev: *mut swr_device);
    #[link_name = "__kabi_wrap_swr_dmic_dlkm_swr_set_dev_data"]
    pub fn swr_set_dev_data(dev: *mut swr_device, data: *mut core::ffi::c_void);
    pub fn swr_slvdev_datapath_control(swr_dev: *mut swr_device, dev_num: u8, enable: bool) -> i32;
    #[link_name = "__kabi_wrap_swr_dmic_dlkm_to_swr_device"]
    pub fn to_swr_device(dev: *mut device) -> *mut swr_device;
    pub fn wcd939x_codec_force_enable_micbias_v2(wcd939x: *mut snd_soc_component, event: i32, micb_num: i32) -> i32;
    pub fn wcd939x_swr_dmic_register_notifier(wcd939x: *mut snd_soc_component, nblock: *mut notifier_block, enable: bool) -> i32;
    // --- subsystem: string (7 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlcat(arg0: *mut u8, arg1: *const u8, arg2: u64) -> u64;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_swr_dmic_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
