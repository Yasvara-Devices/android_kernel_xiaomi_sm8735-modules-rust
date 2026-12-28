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

// Kernel ABI Surface Summary (124 total, 26 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 12 symbols
//   [log       ] 5 symbols
//   [mm        ] 6 symbols
//   [of        ] 8 symbols
//   [other     ] 70 symbols
//   [power_clk ] 1 symbols
//   [qcom_ipc  ] 3 symbols
//   [string    ] 11 symbols
//   [sync      ] 8 symbols

extern "C" {
    // --- subsystem: driver (12 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_machine_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn dev_pm_qos_add_request(dev: *mut device, req: *mut dev_pm_qos_request, r#type: u32, value: i32) -> i32;
    pub fn dev_pm_qos_remove_request(req: *mut dev_pm_qos_request) -> i32;
    #[link_name = "__kabi_wrap_machine_dlkm_dev_pm_qos_request_active"]
    pub fn dev_pm_qos_request_active(req: *mut dev_pm_qos_request) -> i32;
    pub fn dev_pm_qos_update_request(req: *mut dev_pm_qos_request, new_value: i32) -> i32;
    pub fn devm_snd_soc_register_card(dev: *mut device, card: *mut snd_soc_card) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_machine_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_machine_dlkm_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_machine_dlkm_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    pub fn sysfs_notify(kobj: *mut kobject, dir: *const u8, attr: *const u8);
    // --- subsystem: log (5 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (6 symbols) ---
    #[link_name = "__kabi_wrap_machine_dlkm__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_machine_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_machine_dlkm_devm_kcalloc"]
    pub fn devm_kcalloc(dev: *mut device, n: u64, size: u64, flags: u32) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_machine_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (8 symbols) ---
    pub fn of_device_is_available(device: *const device_node) -> bool;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_match_node(matches: *const of_device_id, node: *const device_node) -> *const of_device_id;
    #[link_name = "__kabi_wrap_machine_dlkm_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    pub fn of_property_match_string(np: *const device_node, propname: *const u8, string: *const u8) -> i32;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_machine_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_machine_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (70 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn audio_prm_set_cdc_earpa_duty_cycling_req(earpa_config: *mut prm_earpa_hw_intf_config, enable: u32) -> i32;
    pub fn audio_prm_set_lpass_clk_cfg(cfg: *mut clk_cfg, enable: u8) -> i32;
    pub fn audio_prm_set_lpi_logging_status(lpi_pcm_logging_enable: i32);
    pub fn audio_prm_set_vote_against_sleep(enable: u8) -> i32;
    pub fn digital_cdc_rsc_mgr_hw_vote_disable(vote_handle: *mut clk, dev: *mut device);
    pub fn digital_cdc_rsc_mgr_hw_vote_enable(vote_handle: *mut clk, dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_machine_dlkm_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    pub fn get_cpu_device(cpu: u32) -> *mut device;
    pub fn get_hw_id_value() -> u32;
    pub fn get_hw_version_minor() -> u32;
    pub fn get_hw_version_platform() -> u32;
    pub fn kobject_create_and_add(name: *const u8, parent: *mut kobject) -> *mut kobject;
    pub fn kobject_init_and_add(kobj: *mut kobject, ktype: *const kobj_type, parent: *mut kobject, fmt: *const u8, ...) -> i32;
    pub fn kobject_put(kobj: *mut kobject);
    pub fn kstrtouint(s: *const u8, base: u32, res: *mut u32) -> i32;
    pub fn lpass_cdc_info_create_codec_entry(codec_root: *mut snd_info_entry, component: *mut snd_soc_component) -> i32;
    pub fn lpass_cdc_register_wake_irq(component: *mut snd_soc_component, data: u32) -> i32;
    pub fn lpass_cdc_rx_set_fir_capability(component: *mut snd_soc_component, capable: bool) -> i32;
    pub fn lpass_cdc_set_port_map(component: *mut snd_soc_component, size: u32, data: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_machine_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn msm_cdc_pinctrl_select_active_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_pinctrl_select_sleep_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_pinctrl_set_wakeup_capable(np: *mut device_node, enable: bool) -> i32;
    #[link_name = "__kabi_wrap_machine_dlkm_num_possible_cpus"]
    pub fn num_possible_cpus() -> u32;
    #[link_name = "__kabi_wrap_machine_dlkm_params_format"]
    pub fn params_format(p: *const snd_pcm_hw_params) -> i32;
    #[link_name = "__kabi_wrap_machine_dlkm_params_rate"]
    pub fn params_rate(p: *const snd_pcm_hw_params) -> u32;
    pub fn snd_event_master_deregister(dev: *mut device) -> i32;
    pub fn snd_event_master_register(dev: *mut device, ops: *const snd_event_ops, clients: *mut snd_event_clients, data: *mut core::ffi::c_void) -> i32;
    pub fn snd_event_mstr_add_client(snd_clients: *mut *mut snd_event_clients, compare: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void);
    pub fn snd_event_notify(dev: *mut device, state: u32) -> i32;
    pub fn snd_info_create_module_entry(module: *mut module, name: *const u8, parent: *mut snd_info_entry) -> *mut snd_info_entry;
    pub fn snd_info_free_entry(entry: *mut snd_info_entry);
    pub fn snd_info_register(entry: *mut snd_info_entry) -> i32;
    #[link_name = "__kabi_wrap_machine_dlkm_snd_soc_card_get_drvdata"]
    pub fn snd_soc_card_get_drvdata(card: *mut snd_soc_card) -> *mut core::ffi::c_void;
    pub fn snd_soc_card_get_kcontrol(soc_card: *mut snd_soc_card, name: *const u8) -> *mut snd_kcontrol;
    #[link_name = "__kabi_wrap_machine_dlkm_snd_soc_card_set_drvdata"]
    pub fn snd_soc_card_set_drvdata(card: *mut snd_soc_card, data: *mut core::ffi::c_void);
    pub fn snd_soc_component_add_controls(component: *mut snd_soc_component, controls: *const snd_kcontrol_new, num_controls: u32) -> i32;
    pub fn snd_soc_component_to_dapm(component: *mut snd_soc_component) -> *mut snd_soc_dapm_context;
    pub fn snd_soc_dai_get_channel_map(dai: *const snd_soc_dai, tx_num: *mut u32, tx_slot: *mut u32, rx_num: *mut u32, rx_slot: *mut u32) -> i32;
    pub fn snd_soc_dapm_ignore_suspend(dapm: *mut snd_soc_dapm_context, pin: *const u8) -> i32;
    pub fn snd_soc_dapm_new_controls(dapm: *mut snd_soc_dapm_context, widget: *const snd_soc_dapm_widget, num: u32) -> i32;
    pub fn snd_soc_dapm_sync(dapm: *mut snd_soc_dapm_context) -> i32;
    pub fn snd_soc_dapm_to_component(dapm: *mut snd_soc_dapm_context) -> *mut snd_soc_component;
    pub fn snd_soc_get_pcm_runtime(card: *mut snd_soc_card, dai_link: *mut snd_soc_dai_link) -> *mut snd_soc_pcm_runtime;
    pub fn snd_soc_info_enum_double(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_info_volsw(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_of_parse_audio_routing(card: *mut snd_soc_card, propname: *const u8) -> i32;
    pub fn snd_soc_of_parse_card_name(card: *mut snd_soc_card, propname: *const u8) -> i32;
    pub fn snd_soc_rtdcom_lookup(rtd: *mut snd_soc_pcm_runtime, driver_name: *const u8) -> *mut snd_soc_component;
    #[link_name = "__kabi_wrap_machine_dlkm_snd_soc_set_runtime_hwparams"]
    pub fn snd_soc_set_runtime_hwparams(substream: *mut snd_pcm_substream, hw: *const snd_pcm_hardware) -> i32;
    pub fn snd_soc_unregister_card(card: *mut snd_soc_card);
    pub fn sort(base: *mut core::ffi::c_void, num: u64, size: u64, cmp_func: Option<unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> i32>, swap_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>);
    pub fn sprintf(buf: *mut u8, fmt: *const u8, ...) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn wcd9378_codec_get_dev_num(component: *mut snd_soc_component) -> i32;
    pub fn wcd9378_info_create_codec_entry(codec_root: *mut snd_info_entry, component: *mut snd_soc_component) -> i32;
    pub fn wcd9378_mbhc_hs_detect(component: *mut snd_soc_component, mbhc_cfg: *mut wcd_mbhc_config) -> i32;
    pub fn wcd939x_codec_get_dev_num(component: *mut snd_soc_component) -> i32;
    pub fn wcd939x_get_codec_variant(component: *mut snd_soc_component) -> i32;
    pub fn wcd939x_info_create_codec_entry(codec_root: *mut snd_info_entry, component: *mut snd_soc_component) -> i32;
    pub fn wcd939x_mbhc_hs_detect(component: *mut snd_soc_component, mbhc_cfg: *mut wcd_mbhc_config) -> i32;
    pub fn wsa883x_codec_get_dev_num(component: *mut snd_soc_component) -> i32;
    pub fn wsa883x_codec_info_create_codec_entry(codec_root: *mut snd_info_entry, component: *mut snd_soc_component) -> i32;
    pub fn wsa883x_set_channel_map(component: *mut snd_soc_component, port: *mut u8, num_port: u8, ch_mask: *mut u32, ch_rate: *mut u32, port_type: *mut u8) -> i32;
    pub fn wsa884x_codec_get_dev_num(component: *mut snd_soc_component) -> i32;
    pub fn wsa884x_codec_info_create_codec_entry(codec_root: *mut snd_info_entry, component: *mut snd_soc_component) -> i32;
    pub fn wsa884x_set_channel_map(component: *mut snd_soc_component, port: *mut u8, num_port: u8, ch_mask: *mut u32, ch_rate: *mut u32, port_type: *mut u8) -> i32;
    // --- subsystem: power_clk (1 symbols) ---
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    // --- subsystem: qcom_ipc (3 symbols) ---
    pub fn fsa4480_switch_event(node: *mut device_node, event: u32) -> i32;
    pub fn socinfo_get_part_info(part: u32) -> bool;
    pub fn wcd_usbss_switch_update(ctype: u32, status: u32) -> i32;
    // --- subsystem: string (11 symbols) ---
    pub fn kstrdup(s: *const u8, gfp: u32) -> *mut u8;
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    pub fn strpbrk(arg0: *const u8, arg1: *const u8) -> *mut u8;
    pub fn strstr(arg0: *const u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (8 symbols) ---
    #[link_name = "__kabi_wrap_machine_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_machine_dlkm_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_machine_dlkm_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_machine_dlkm_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_machine_dlkm_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_machine_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- external kernel globals ---
    pub static mut __cpu_possible_mask: cpumask;
    pub static mut __this_module: module;
    pub static mut cpu_topology: [cpu_topology; 32];
    pub static mut kernel_kobj: *mut kobject;
    pub static snd_soc_pm_ops: dev_pm_ops;
}
