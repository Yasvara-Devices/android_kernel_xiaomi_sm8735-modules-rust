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

// Kernel ABI Surface Summary (65 total, 17 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 6 symbols
//   [io        ] 2 symbols
//   [log       ] 5 symbols
//   [mm        ] 5 symbols
//   [of        ] 4 symbols
//   [other     ] 33 symbols
//   [power_clk ] 3 symbols
//   [string    ] 4 symbols
//   [sync      ] 2 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (6 symbols) ---
    #[link_name = "__kabi_wrap_qmp_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qmp_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn devm_regmap_qti_debugfs_register(dev: *mut device, regmap: *mut regmap) -> i32;
    pub fn devm_regmap_qti_debugfs_unregister(regmap: *mut regmap);
    pub fn devm_snd_soc_register_component(dev: *mut device, component_driver: *const snd_soc_component_driver, dai_drv: *mut snd_soc_dai_driver, num_dai: i32) -> i32;
    #[link_name = "__kabi_wrap_qmp_dlkm_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    // --- subsystem: io (2 symbols) ---
    pub fn regmap_read(map: *mut regmap, reg: u32, val: *mut u32) -> i32;
    pub fn regmap_write(map: *mut regmap, reg: u32, val: u32) -> i32;
    // --- subsystem: log (5 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (5 symbols) ---
    #[link_name = "__kabi_wrap_qmp_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn devm_kasprintf(dev: *mut device, gfp: u32, fmt: *const u8, ...) -> *mut u8;
    pub fn devm_kstrdup(dev: *mut device, s: *const u8, gfp: u32) -> *mut u8;
    #[link_name = "__kabi_wrap_qmp_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (4 symbols) ---
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_qmp_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_property_read_variable_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz_min: u64, sz_max: u64) -> i32;
    // --- subsystem: other (33 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qmp_dlkm___arch_hweight8"]
    pub fn __arch_hweight8(w: u32) -> u32;
    pub fn __compiletime_assert_509();
    pub fn __compiletime_assert_512();
    pub fn __devm_regmap_init_swr(dev: *mut swr_device, config: *const regmap_config, lock_key: *mut lock_class_key, lock_name: *const u8) -> *mut regmap;
    #[link_name = "__kabi_wrap_qmp_dlkm_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    pub fn kobject_init_and_add(kobj: *mut kobject, ktype: *const kobj_type, parent: *mut kobject, fmt: *const u8, ...) -> i32;
    pub fn kobject_put(kobj: *mut kobject);
    #[link_name = "__kabi_wrap_qmp_dlkm_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_qmp_dlkm_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_qmp_dlkm_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qmp_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_qmp_dlkm_params_channels"]
    pub fn params_channels(p: *const snd_pcm_hw_params) -> u32;
    pub fn snd_soc_component_exit_regmap(component: *mut snd_soc_component);
    #[link_name = "__kabi_wrap_qmp_dlkm_snd_soc_component_get_drvdata"]
    pub fn snd_soc_component_get_drvdata(c: *mut snd_soc_component) -> *mut core::ffi::c_void;
    pub fn snd_soc_component_init_regmap(component: *mut snd_soc_component, regmap: *mut regmap);
    pub fn snd_soc_dapm_get_volsw(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_dapm_put_volsw(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_dapm_to_component(dapm: *mut snd_soc_dapm_context) -> *mut snd_soc_component;
    pub fn snd_soc_info_enum_double(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_info_volsw(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn swr_connect_port(dev: *mut swr_device, port_id: *mut u8, num_port: u8, ch_mask: *mut u8, ch_rate: *mut u32, num_ch: *mut u8, port_type: *mut u8) -> i32;
    pub fn swr_disconnect_port(dev: *mut swr_device, port_id: *mut u8, num_port: u8, ch_mask: *mut u8, port_type: *mut u8) -> i32;
    pub fn swr_driver_register(drv: *mut swr_driver) -> i32;
    pub fn swr_driver_unregister(drv: *mut swr_driver);
    #[link_name = "__kabi_wrap_qmp_dlkm_swr_get_dev_data"]
    pub fn swr_get_dev_data(dev: *const swr_device) -> *mut core::ffi::c_void;
    pub fn swr_get_logical_dev_num(dev: *mut swr_device, dev_id: u64, dev_num: *mut u8) -> i32;
    pub fn swr_init_port_params(dev: *mut swr_device, num_ports: u32, pp: *mut swr_dev_frame_config) -> i32;
    pub fn swr_slvdev_datapath_control(swr_dev: *mut swr_device, dev_num: u8, enable: bool) -> i32;
    #[link_name = "__kabi_wrap_qmp_dlkm_to_swr_device"]
    pub fn to_swr_device(dev: *mut device) -> *mut swr_device;
    // --- subsystem: power_clk (3 symbols) ---
    pub fn devm_regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    // --- subsystem: string (4 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    // --- subsystem: sync (2 symbols) ---
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_qmp_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut kernel_kobj: *mut kobject;
}
