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

// Kernel ABI Surface Summary (159 total, 37 static-inline wrappers in kabi_glue.c, 1 asm helpers):
//   [driver    ] 8 symbols
//   [io        ] 6 symbols
//   [log       ] 6 symbols
//   [mm        ] 6 symbols
//   [of        ] 7 symbols
//   [other     ] 101 symbols
//   [power_clk ] 2 symbols
//   [qcom_ipc  ] 6 symbols
//   [string    ] 6 symbols
//   [sync      ] 5 symbols
//   [time      ] 5 symbols
//   [uaccess   ] 1 symbols

extern "C" {
    // --- subsystem: driver (8 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_dev_get_platdata"]
    pub fn dev_get_platdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn devm_regmap_qti_debugfs_register(dev: *mut device, regmap: *mut regmap) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_wcd939x_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    // --- subsystem: io (6 symbols) ---
    pub fn regcache_cache_bypass(map: *mut regmap, enable: bool);
    pub fn regcache_mark_dirty(map: *mut regmap);
    pub fn regcache_sync(map: *mut regmap) -> i32;
    pub fn regmap_read(map: *mut regmap, reg: u32, val: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_regmap_update_bits"]
    pub fn regmap_update_bits(map: *mut regmap, reg: u32, mask: u32, val: u32) -> i32;
    pub fn regmap_write(map: *mut regmap, reg: u32, val: u32) -> i32;
    // --- subsystem: log (6 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (6 symbols) ---
    #[link_name = "__kabi_wrap_wcd939x_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    pub fn devm_kmalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn devm_kstrdup(dev: *mut device, s: *const u8, gfp: u32) -> *mut u8;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (7 symbols) ---
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_of_node_get"]
    pub fn of_node_get(node: *mut device_node) -> *mut device_node;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_wcd939x_dlkm_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_of_property_read_s32"]
    pub fn of_property_read_s32(np: *const device_node, propname: *const u8, out_value: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (101 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __devm_regmap_init_swr(dev: *mut swr_device, config: *const regmap_config, lock_key: *mut lock_class_key, lock_name: *const u8) -> *mut regmap;
    #[link_name = "__kabi_wrap_wcd939x_dlkm___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_wcd939x_dlkm___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    pub fn __init_rwsem(sem: *mut rw_semaphore, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_wcd939x_dlkm___roundup_pow_of_two"]
    pub fn __roundup_pow_of_two(n: u64) -> u64;
    pub fn __sw_hweight8(w: u32) -> u32;
    pub fn __warn_printk(fmt: *const u8, ...);
    pub fn blocking_notifier_call_chain(nh: *mut blocking_notifier_head, val: u64, v: *mut core::ffi::c_void) -> i32;
    pub fn blocking_notifier_chain_register(nh: *mut blocking_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn blocking_notifier_chain_unregister(nh: *mut blocking_notifier_head, nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    pub fn component_bind_all(parent: *mut device, data: *mut core::ffi::c_void) -> i32;
    pub fn component_master_add_with_match(arg0: *mut device, arg1: *const component_master_ops, arg2: *mut component_match) -> i32;
    pub fn component_master_del(arg0: *mut device, arg1: *const component_master_ops);
    pub fn component_match_add_release(parent: *mut device, matchptr: *mut *mut component_match, release: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void)>, compare: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>, compare_data: *mut core::ffi::c_void);
    pub fn component_unbind_all(parent: *mut device, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_wcd939x_dlkm_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_file_inode"]
    pub fn file_inode(f: *const file) -> *mut inode;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn get_matching_swr_slave_device(np: *mut device_node) -> *mut swr_device;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_get_r_aud_res_tot_mohms"]
    pub fn get_r_aud_res_tot_mohms(r_aud_int_fet_mohms: u32, r_aud_ext_fet_mohms: u32, r_load_eff_mohms: u32) -> u32;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_get_r_gnd_res_tot_mohms"]
    pub fn get_r_gnd_res_tot_mohms(r_gnd_int_fet_mohms: u32, r_gnd_ext_fet_mohms: u32, r_gnd_par_tot_mohms: u32) -> u32;
    pub fn kobject_create_and_add(name: *const u8, parent: *mut kobject) -> *mut kobject;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_kstrtol"]
    pub fn kstrtol(s: *const u8, base: u32, res: *mut i64) -> i32;
    pub fn kstrtouint(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn msm_cdc_check_supply_vote(dev: *mut device, supplies: *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32, supply_name: *mut u8) -> bool;
    pub fn msm_cdc_disable_ondemand_supply(dev: *mut device, supplies: *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32, supply_name: *mut u8) -> i32;
    pub fn msm_cdc_enable_ondemand_supply(dev: *mut device, supplies: *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32, supply_name: *mut u8) -> i32;
    pub fn msm_cdc_enable_static_supplies(dev: *mut device, supplies: *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32) -> i32;
    pub fn msm_cdc_get_power_supplies(dev: *mut device, cdc_vreg: *mut *mut cdc_regulator, total_num_supplies: *mut i32) -> i32;
    pub fn msm_cdc_init_supplies(dev: *mut device, supplies: *mut *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32) -> i32;
    pub fn msm_cdc_is_ondemand_supply(dev: *mut device, supplies: *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32, supply_name: *mut u8) -> bool;
    pub fn msm_cdc_pinctrl_get_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_pinctrl_select_active_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_pinctrl_select_sleep_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_release_supplies(dev: *mut device, supplies: *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32) -> i32;
    pub fn msm_cdc_set_supplies_lpm_mode(dev: *mut device, supplies: *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32, flag: bool) -> i32;
    pub fn msm_cdc_supply_supports_retention_mode(dev: *mut device, supplies: *mut regulator_bulk_data, cdc_vreg: *mut cdc_regulator, num_supplies: i32, supply_name: *mut u8) -> bool;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_pde_data"]
    pub fn pde_data(inode: *const inode) -> *mut core::ffi::c_void;
    pub fn proc_create_data(arg0: *const u8, arg1: u16, arg2: *mut proc_dir_entry, arg3: *const proc_ops, arg4: *mut core::ffi::c_void) -> *mut proc_dir_entry;
    pub fn proc_mkdir(arg0: *const u8, arg1: *mut proc_dir_entry) -> *mut proc_dir_entry;
    pub fn proc_remove(arg0: *mut proc_dir_entry);
    #[link_name = "__kabi_wrap_wcd939x_dlkm_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn snd_info_create_card_entry(card: *mut snd_card, name: *const u8, parent: *mut snd_info_entry) -> *mut snd_info_entry;
    pub fn snd_info_create_module_entry(module: *mut module, name: *const u8, parent: *mut snd_info_entry) -> *mut snd_info_entry;
    pub fn snd_info_free_entry(entry: *mut snd_info_entry);
    pub fn snd_info_register(entry: *mut snd_info_entry) -> i32;
    pub fn snd_soc_component_add_controls(component: *mut snd_soc_component, controls: *const snd_kcontrol_new, num_controls: u32) -> i32;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_snd_soc_component_get_drvdata"]
    pub fn snd_soc_component_get_drvdata(c: *mut snd_soc_component) -> *mut core::ffi::c_void;
    pub fn snd_soc_component_init_regmap(component: *mut snd_soc_component, regmap: *mut regmap);
    pub fn snd_soc_component_read(component: *mut snd_soc_component, reg: u32) -> u32;
    pub fn snd_soc_component_to_dapm(component: *mut snd_soc_component) -> *mut snd_soc_dapm_context;
    pub fn snd_soc_component_update_bits(component: *mut snd_soc_component, reg: u32, mask: u32, val: u32) -> i32;
    pub fn snd_soc_component_write(component: *mut snd_soc_component, reg: u32, val: u32) -> i32;
    pub fn snd_soc_dapm_get_bias_level(dapm: *mut snd_soc_dapm_context) -> u32;
    pub fn snd_soc_dapm_get_enum_double(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_dapm_get_volsw(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_dapm_ignore_suspend(dapm: *mut snd_soc_dapm_context, pin: *const u8) -> i32;
    pub fn snd_soc_dapm_put_enum_double(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_dapm_put_volsw(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_dapm_sync(dapm: *mut snd_soc_dapm_context) -> i32;
    pub fn snd_soc_dapm_to_component(dapm: *mut snd_soc_dapm_context) -> *mut snd_soc_component;
    pub fn snd_soc_get_volsw(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_info_enum_double(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_info_volsw(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_put_volsw(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_register_component(dev: *mut device, component_driver: *const snd_soc_component_driver, dai_drv: *mut snd_soc_dai_driver, num_dai: i32) -> i32;
    pub fn snd_soc_unregister_component_by_driver(dev: *mut device, component_driver: *const snd_soc_component_driver);
    pub fn swr_connect_port(dev: *mut swr_device, port_id: *mut u8, num_port: u8, ch_mask: *mut u8, ch_rate: *mut u32, num_ch: *mut u8, port_type: *mut u8) -> i32;
    pub fn swr_device_wakeup_unvote(dev: *mut swr_device) -> i32;
    pub fn swr_device_wakeup_vote(dev: *mut swr_device) -> i32;
    pub fn swr_disconnect_port(dev: *mut swr_device, port_id: *mut u8, num_port: u8, ch_mask: *mut u8, port_type: *mut u8) -> i32;
    pub fn swr_get_logical_dev_num(dev: *mut swr_device, dev_id: u64, dev_num: *mut u8) -> i32;
    pub fn swr_init_port_params(dev: *mut swr_device, num_ports: u32, pp: *mut swr_dev_frame_config) -> i32;
    pub fn swr_read(dev: *mut swr_device, dev_num: u8, reg_addr: u16, buf: *mut core::ffi::c_void, len: u32) -> i32;
    pub fn swr_slvdev_datapath_control(swr_dev: *mut swr_device, dev_num: u8, enable: bool) -> i32;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_wcd939x_slave_get_master_ch"]
    pub fn wcd939x_slave_get_master_ch(idx: i32) -> i32;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_wcd939x_slave_get_master_ch_val"]
    pub fn wcd939x_slave_get_master_ch_val(ch: i32) -> i32;
    #[link_name = "__kabi_wrap_wcd939x_dlkm_wcd939x_slave_get_slave_ch_val"]
    pub fn wcd939x_slave_get_slave_ch_val(ch: i32) -> i32;
    pub fn wcd939x_slave_register_notify(pdev: *mut swr_device, rst_notify: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, handle: *mut core::ffi::c_void) -> i32;
    pub fn wcd_cal_create_hwdep(fw: *mut core::ffi::c_void, node: i32, component: *mut snd_soc_component) -> i32;
    pub fn wcd_cls_h_fsm(component: *mut snd_soc_component, cdc_clsh_d: *mut wcd_clsh_cdc_info, clsh_event: u8, req_state: u8, int_mode: i32);
    pub fn wcd_cls_h_init(clsh: *mut wcd_clsh_cdc_info);
    pub fn wcd_disable_irq(irq_info: *mut wcd_irq_info, irq: i32);
    pub fn wcd_enable_irq(irq_info: *mut wcd_irq_info, irq: i32);
    pub fn wcd_free_irq(irq_info: *mut wcd_irq_info, irq: i32, data: *mut core::ffi::c_void);
    pub fn wcd_irq_exit(irq_info: *mut wcd_irq_info, virq: *mut irq_domain) -> i32;
    pub fn wcd_irq_init(irq_info: *mut wcd_irq_info, virq: *mut *mut irq_domain) -> i32;
    pub fn wcd_mbhc_deinit(mbhc: *mut wcd_mbhc);
    pub fn wcd_mbhc_get_impedance(mbhc: *mut wcd_mbhc, zl: *mut u32, zr: *mut u32) -> i32;
    pub fn wcd_mbhc_init(mbhc: *mut wcd_mbhc, component: *mut snd_soc_component, mbhc_cb: *const wcd_mbhc_cb, mbhc_cdc_intr_ids: *const wcd_mbhc_intr, wcd_mbhc_regs: *mut wcd_mbhc_register, impedance_det_en: bool) -> i32;
    pub fn wcd_mbhc_start(mbhc: *mut wcd_mbhc, mbhc_cfg: *mut wcd_mbhc_config) -> i32;
    pub fn wcd_mbhc_stop(mbhc: *mut wcd_mbhc);
    pub fn wcd_request_irq(irq_info: *mut wcd_irq_info, irq: i32, name: *const u8, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, data: *mut core::ffi::c_void) -> i32;
    pub fn wcdcal_get_fw_cal(fw_data: *mut fw_info, r#type: u32) -> *mut firmware_cal;
    // --- subsystem: power_clk (2 symbols) ---
    pub fn devm_regulator_register(dev: *mut device, regulator_desc: *const regulator_desc, config: *const regulator_config) -> *mut regulator_dev;
    pub fn rdev_get_drvdata(rdev: *mut regulator_dev) -> *mut core::ffi::c_void;
    // --- subsystem: qcom_ipc (6 symbols) ---
    pub fn wcd_usbss_audio_config(enable: bool, config_type: u32, power_mode: u32) -> i32;
    pub fn wcd_usbss_get_sbu_switch_orientation() -> u32;
    pub fn wcd_usbss_register_update(reg_arr: *mut [u32; 2], write: bool, arr_size: u64) -> i32;
    pub fn wcd_usbss_set_linearizer_sw_tap(aud_tap: u32, gnd_tap: u32) -> i32;
    pub fn wcd_usbss_set_switch_settings_enable(switch_type: u32, switch_state: u32) -> i32;
    pub fn wcd_usbss_update_default_trim() -> i32;
    // --- subsystem: string (6 symbols) ---
    pub fn kstrndup(s: *const u8, len: u64, gfp: u32) -> *mut u8;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    pub fn strpbrk(arg0: *const u8, arg1: *const u8) -> *mut u8;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (5 symbols) ---
    #[link_name = "__kabi_wrap_wcd939x_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_wcd939x_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_is_locked(lock: *mut mutex) -> bool;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (5 symbols) ---
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    pub fn timer_delete(timer: *mut timer_list) -> i32;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_wcd939x_dlkm_udelay"]
    pub fn udelay(usec: u64);
    #[link_name = "__kabi_wrap_wcd939x_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (1 symbols) ---
    #[link_name = "__kabi_wrap_wcd939x_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_wcd939x_dlkm_wcd939x_mbhc_1();
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut jiffies: u64;
    pub static mut kernel_kobj: *mut kobject;
}
