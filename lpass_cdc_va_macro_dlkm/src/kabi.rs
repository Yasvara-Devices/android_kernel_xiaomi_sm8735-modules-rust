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

// Kernel ABI Surface Summary (121 total, 36 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 11 symbols
//   [io        ] 3 symbols
//   [irq_work  ] 5 symbols
//   [log       ] 3 symbols
//   [mm        ] 3 symbols
//   [of        ] 5 symbols
//   [other     ] 59 symbols
//   [power_clk ] 18 symbols
//   [string    ] 7 symbols
//   [sync      ] 4 symbols
//   [time      ] 3 symbols

extern "C" {
    // --- subsystem: driver (11 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    pub fn dev_get_regmap(dev: *mut device, name: *const u8) -> *mut regmap;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn platform_device_add(pdev: *mut platform_device) -> i32;
    pub fn platform_device_add_data(pdev: *mut platform_device, data: *const core::ffi::c_void, size: u64) -> i32;
    pub fn platform_device_alloc(name: *const u8, id: i32) -> *mut platform_device;
    pub fn platform_device_put(pdev: *mut platform_device);
    pub fn platform_device_unregister(arg0: *mut platform_device);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    // --- subsystem: io (3 symbols) ---
    pub fn regcache_mark_dirty(map: *mut regmap);
    pub fn regcache_sync_region(map: *mut regmap, min: u32, max: u32) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_regmap_update_bits"]
    pub fn regmap_update_bits(map: *mut regmap, reg: u32, mask: u32, val: u32) -> i32;
    // --- subsystem: irq_work (5 symbols) ---
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_to_delayed_work"]
    pub fn to_delayed_work(work: *mut work_struct) -> *mut delayed_work;
    // --- subsystem: log (3 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn krealloc_node_align_noprof(objp: *const core::ffi::c_void, new_size: u64, align: u64, flags: u32, nid: i32) -> *mut core::ffi::c_void;
    // --- subsystem: of (5 symbols) ---
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_get_next_available_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (59 symbols) ---
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm___roundup_pow_of_two"]
    pub fn __roundup_pow_of_two(n: u64) -> u64;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn kstrtouint(s: *const u8, base: u32, res: *mut u32) -> i32;
    pub fn lpass_cdc_check_core_votes(dev: *mut device) -> bool;
    pub fn lpass_cdc_clear_amic_tx_hold(dev: *mut device, adc_n: u16);
    pub fn lpass_cdc_clk_rsc_fs_gen_request(dev: *mut device, enable: bool);
    pub fn lpass_cdc_clk_rsc_request_clock(dev: *mut device, default_clk_id: i32, clk_id_req: i32, enable: bool) -> i32;
    pub fn lpass_cdc_dmic_clk_enable(component: *mut snd_soc_component, dmic: u32, tx_mode: u32, enable: bool) -> i32;
    pub fn lpass_cdc_get_device_ptr(dev: *mut device, macro_id: u16) -> *mut device;
    pub fn lpass_cdc_get_version(dev: *mut device) -> i32;
    pub fn lpass_cdc_register_macro(dev: *mut device, macro_id: u16, ops: *mut macro_ops) -> i32;
    pub fn lpass_cdc_rsc_clk_reset(dev: *mut device, clk_id: i32) -> i32;
    pub fn lpass_cdc_runtime_resume(dev: *mut device) -> i32;
    pub fn lpass_cdc_runtime_suspend(dev: *mut device) -> i32;
    pub fn lpass_cdc_tx_mclk_enable(c: *mut snd_soc_component, enable: bool) -> i32;
    pub fn lpass_cdc_unregister_macro(dev: *mut device, macro_id: u16);
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn msm_cdc_pinctrl_get_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_pinctrl_select_active_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_pinctrl_select_sleep_state(np: *mut device_node) -> i32;
    pub fn msm_cdc_pinctrl_set_wakeup_capable(np: *mut device_node, enable: bool) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_params_channels"]
    pub fn params_channels(p: *const snd_pcm_hw_params) -> u32;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_params_rate"]
    pub fn params_rate(p: *const snd_pcm_hw_params) -> u32;
    pub fn pm_relax(dev: *mut device);
    pub fn pm_stay_awake(dev: *mut device);
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_pm_suspend_ignore_children"]
    pub fn pm_suspend_ignore_children(dev: *mut device, enable: bool);
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn snd_soc_component_add_controls(component: *mut snd_soc_component, controls: *const snd_kcontrol_new, num_controls: u32) -> i32;
    pub fn snd_soc_component_read(component: *mut snd_soc_component, reg: u32) -> u32;
    pub fn snd_soc_component_to_dapm(component: *mut snd_soc_component) -> *mut snd_soc_dapm_context;
    pub fn snd_soc_component_update_bits(component: *mut snd_soc_component, reg: u32, mask: u32, val: u32) -> i32;
    pub fn snd_soc_component_write(component: *mut snd_soc_component, reg: u32, val: u32) -> i32;
    pub fn snd_soc_dapm_add_routes(dapm: *mut snd_soc_dapm_context, route: *const snd_soc_dapm_route, num: i32) -> i32;
    pub fn snd_soc_dapm_get_enum_double(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_dapm_ignore_suspend(dapm: *mut snd_soc_dapm_context, pin: *const u8) -> i32;
    pub fn snd_soc_dapm_kcontrol_to_widget(kcontrol: *mut snd_kcontrol) -> *mut snd_soc_dapm_widget;
    pub fn snd_soc_dapm_mixer_update_power(dapm: *mut snd_soc_dapm_context, kcontrol: *mut snd_kcontrol, connect: i32, update: *mut snd_soc_dapm_update) -> i32;
    pub fn snd_soc_dapm_new_controls(dapm: *mut snd_soc_dapm_context, widget: *const snd_soc_dapm_widget, num: u32) -> i32;
    pub fn snd_soc_dapm_new_widgets(card: *mut snd_soc_card) -> i32;
    pub fn snd_soc_dapm_put_enum_double(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_dapm_sync(dapm: *mut snd_soc_dapm_context) -> i32;
    pub fn snd_soc_dapm_to_card(dapm: *mut snd_soc_dapm_context) -> *mut snd_soc_card;
    pub fn snd_soc_dapm_to_component(dapm: *mut snd_soc_dapm_context) -> *mut snd_soc_component;
    pub fn snd_soc_get_volsw(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn snd_soc_info_enum_double(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_info_volsw(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_put_volsw(kcontrol: *mut snd_kcontrol, ucontrol: *mut snd_ctl_elem_value) -> i32;
    pub fn swrm_wcd_notify(pdev: *mut platform_device, id: u32, data: *mut core::ffi::c_void) -> i32;
    // --- subsystem: power_clk (18 symbols) ---
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn devm_regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_pm_runtime_disable"]
    pub fn pm_runtime_disable(dev: *mut device);
    pub fn pm_runtime_enable(dev: *mut device);
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_pm_runtime_enabled"]
    pub fn pm_runtime_enabled(dev: *mut device) -> bool;
    pub fn pm_runtime_force_resume(dev: *mut device) -> i32;
    pub fn pm_runtime_force_suspend(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_pm_runtime_mark_last_busy"]
    pub fn pm_runtime_mark_last_busy(dev: *mut device);
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_pm_runtime_put_autosuspend"]
    pub fn pm_runtime_put_autosuspend(dev: *mut device) -> i32;
    pub fn pm_runtime_set_autosuspend_delay(dev: *mut device, delay: i32);
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_pm_runtime_set_suspended"]
    pub fn pm_runtime_set_suspended(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_pm_runtime_suspended"]
    pub fn pm_runtime_suspended(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_pm_runtime_use_autosuspend"]
    pub fn pm_runtime_use_autosuspend(dev: *mut device);
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_set_load(regulator: *mut regulator, load_uA: i32) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: string (7 symbols) ---
    pub fn kstrndup(s: *const u8, len: u64, gfp: u32) -> *mut u8;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnstr(arg0: *const u8, arg1: *const u8, arg2: u64) -> *mut u8;
    pub fn strpbrk(arg0: *const u8, arg1: *const u8) -> *mut u8;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (4 symbols) ---
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (3 symbols) ---
    pub fn msleep(msecs: u32);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_lpass_cdc_va_macro_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static param_ops_int: kernel_param_ops;
    pub static mut system_freezable_wq: *mut workqueue_struct;
}
