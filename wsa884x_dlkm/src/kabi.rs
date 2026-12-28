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

// Kernel ABI Surface Summary (111 total, 26 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 7 symbols
//   [io        ] 5 symbols
//   [log       ] 6 symbols
//   [mm        ] 5 symbols
//   [of        ] 7 symbols
//   [other     ] 66 symbols
//   [string    ] 7 symbols
//   [sync      ] 4 symbols
//   [time      ] 2 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (7 symbols) ---
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_wsa884x_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_dev_get_platdata"]
    pub fn dev_get_platdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn devm_regmap_qti_debugfs_register(dev: *mut device, regmap: *mut regmap) -> i32;
    // --- subsystem: io (5 symbols) ---
    pub fn regcache_cache_bypass(map: *mut regmap, enable: bool);
    pub fn regcache_mark_dirty(map: *mut regmap);
    pub fn regcache_sync(map: *mut regmap) -> i32;
    pub fn regmap_read(map: *mut regmap, reg: u32, val: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_regmap_update_bits"]
    pub fn regmap_update_bits(map: *mut regmap, reg: u32, mask: u32, val: u32) -> i32;
    // --- subsystem: log (6 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (5 symbols) ---
    #[link_name = "__kabi_wrap_wsa884x_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn devm_kasprintf(dev: *mut device, gfp: u32, fmt: *const u8, ...) -> *mut u8;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_wsa884x_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (7 symbols) ---
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    pub fn of_find_device_by_node(np: *mut device_node) -> *mut platform_device;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_property_read_u32_index(np: *const device_node, propname: *const u8, index: u32, out_value: *mut u32) -> i32;
    // --- subsystem: other (66 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __devm_regmap_init_swr(dev: *mut swr_device, config: *const regmap_config, lock_key: *mut lock_class_key, lock_name: *const u8) -> *mut regmap;
    pub fn __sw_hweight8(w: u32) -> u32;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_wsa884x_dlkm_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_file_inode"]
    pub fn file_inode(f: *const file) -> *mut inode;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn msm_cdc_enable_static_supplies(dev: *mut device, supplies: *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32) -> i32;
    pub fn msm_cdc_get_power_supplies(dev: *mut device, cdc_vreg: *mut *mut cdc_regulator, total_num_supplies: *mut i32) -> i32;
    pub fn msm_cdc_init_supplies(dev: *mut device, supplies: *mut *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32) -> i32;
    pub fn msm_cdc_pinctrl_get_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_pinctrl_select_active_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_pinctrl_select_sleep_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_release_supplies(dev: *mut device, supplies: *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32) -> i32;
    pub fn msm_cdc_set_supplies_lpm_mode(dev: *mut device, supplies: *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32, flag: bool) -> i32;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_pde_data"]
    pub fn pde_data(inode: *const inode) -> *mut core::ffi::c_void;
    pub fn proc_create_data(arg0: *const u8, arg1: u16, arg2: *mut proc_dir_entry, arg3: *const proc_ops, arg4: *mut core::ffi::c_void) -> *mut proc_dir_entry;
    pub fn proc_mkdir(arg0: *const u8, arg1: *mut proc_dir_entry) -> *mut proc_dir_entry;
    pub fn proc_remove(arg0: *mut proc_dir_entry);
    #[link_name = "__kabi_wrap_wsa884x_dlkm_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn snd_info_create_card_entry(card: *mut snd_card, name: *const u8, parent: *mut snd_info_entry) -> *mut snd_info_entry;
    pub fn snd_info_create_module_entry(module: *mut module, name: *const u8, parent: *mut snd_info_entry) -> *mut snd_info_entry;
    pub fn snd_info_free_entry(entry: *mut snd_info_entry);
    pub fn snd_info_register(entry: *mut snd_info_entry) -> i32;
    pub fn snd_soc_component_exit_regmap(component: *mut snd_soc_component);
    #[link_name = "__kabi_wrap_wsa884x_dlkm_snd_soc_component_get_drvdata"]
    pub fn snd_soc_component_get_drvdata(c: *mut snd_soc_component) -> *mut core::ffi::c_void;
    pub fn snd_soc_component_init_regmap(component: *mut snd_soc_component, regmap: *mut regmap);
    pub fn snd_soc_component_lookup(dev: *mut device, driver_name: *const u8) -> *mut snd_soc_component;
    pub fn snd_soc_component_read(component: *mut snd_soc_component, reg: u32) -> u32;
    pub fn snd_soc_component_to_dapm(component: *mut snd_soc_component) -> *mut snd_soc_dapm_context;
    pub fn snd_soc_component_update_bits(component: *mut snd_soc_component, reg: u32, mask: u32, val: u32) -> i32;
    pub fn snd_soc_component_write(component: *mut snd_soc_component, reg: u32, val: u32) -> i32;
    pub fn snd_soc_dapm_get_bias_level(dapm: *mut snd_soc_dapm_context) -> u32;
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
    #[link_name = "__kabi_wrap_wsa884x_dlkm_swr_get_dev_data"]
    pub fn swr_get_dev_data(dev: *const swr_device) -> *mut core::ffi::c_void;
    pub fn swr_get_logical_dev_num(dev: *mut swr_device, dev_id: u64, dev_num: *mut u8) -> i32;
    pub fn swr_init_port_params(dev: *mut swr_device, num_ports: u32, pp: *mut swr_dev_frame_config) -> i32;
    pub fn swr_read(dev: *mut swr_device, dev_num: u8, reg_addr: u16, buf: *mut core::ffi::c_void, len: u32) -> i32;
    pub fn swr_remove_device(swr_dev: *mut swr_device);
    pub fn swr_remove_from_group(dev: *mut swr_device, dev_num: u8) -> i32;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_swr_set_dev_data"]
    pub fn swr_set_dev_data(dev: *mut swr_device, data: *mut core::ffi::c_void);
    pub fn swr_set_device_group(swr_dev: *mut swr_device, id: u8) -> i32;
    pub fn swr_slvdev_datapath_control(swr_dev: *mut swr_device, dev_num: u8, enable: bool) -> i32;
    pub fn swr_write(dev: *mut swr_device, dev_num: u8, reg_addr: u16, buf: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_to_swr_device"]
    pub fn to_swr_device(dev: *mut device) -> *mut swr_device;
    pub fn wcd_disable_irq(irq_info: *mut wcd_irq_info, irq: i32);
    pub fn wcd_irq_exit(irq_info: *mut wcd_irq_info, virq: *mut irq_domain) -> i32;
    pub fn wcd_irq_init(irq_info: *mut wcd_irq_info, virq: *mut *mut irq_domain) -> i32;
    pub fn wcd_request_irq(irq_info: *mut wcd_irq_info, irq: i32, name: *const u8, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, data: *mut core::ffi::c_void) -> i32;
    // --- subsystem: string (7 symbols) ---
    pub fn kstrndup(s: *const u8, len: u64, gfp: u32) -> *mut u8;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnlen(arg0: *const u8, arg1: u64) -> u64;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (4 symbols) ---
    #[link_name = "__kabi_wrap_wsa884x_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_wsa884x_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (2 symbols) ---
    pub fn msleep(msecs: u32);
    #[link_name = "__kabi_wrap_wsa884x_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_wsa884x_dlkm_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_wsa884x_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
