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

// Kernel ABI Surface Summary (89 total, 28 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 10 symbols
//   [io        ] 9 symbols
//   [irq_work  ] 2 symbols
//   [log       ] 6 symbols
//   [mm        ] 3 symbols
//   [of        ] 8 symbols
//   [other     ] 34 symbols
//   [power_clk ] 7 symbols
//   [string    ] 4 symbols
//   [sync      ] 4 symbols
//   [time      ] 1 symbols
//   [uaccess   ] 1 symbols

extern "C" {
    // --- subsystem: driver (10 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    pub fn dev_get_regmap(dev: *mut device, name: *const u8) -> *mut regmap;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn devm_regmap_qti_debugfs_register(dev: *mut device, regmap: *mut regmap) -> i32;
    pub fn platform_device_add(pdev: *mut platform_device) -> i32;
    pub fn platform_device_alloc(name: *const u8, id: i32) -> *mut platform_device;
    pub fn platform_device_put(pdev: *mut platform_device);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    // --- subsystem: io (9 symbols) ---
    pub fn __devm_regmap_init(dev: *mut device, bus: *const regmap_bus, bus_context: *mut core::ffi::c_void, config: *const regmap_config, lock_key: *mut lock_class_key, lock_name: *const u8) -> *mut regmap;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_ioread32"]
    pub fn ioread32(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_iowrite32"]
    pub fn iowrite32(value: u32, addr: *mut core::ffi::c_void);
    pub fn regcache_cache_bypass(map: *mut regmap, enable: bool);
    pub fn regcache_cache_only(map: *mut regmap, enable: bool);
    pub fn regcache_mark_dirty(map: *mut regmap);
    pub fn regcache_sync(map: *mut regmap) -> i32;
    pub fn regmap_read(map: *mut regmap, reg: u32, val: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_regmap_update_bits"]
    pub fn regmap_update_bits(map: *mut regmap, reg: u32, mask: u32, val: u32) -> i32;
    // --- subsystem: irq_work (2 symbols) ---
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (6 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (8 symbols) ---
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_get_next_available_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    pub fn of_platform_depopulate(parent: *mut device);
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_of_property_read_string_array"]
    pub fn of_property_read_string_array(np: *const device_node, propname: *const u8, out_strs: *mut *const u8, sz: u64) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (34 symbols) ---
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __clk_is_enabled(clk: *mut clk) -> bool;
    pub fn __init_rwsem(sem: *mut rw_semaphore, name: *const u8, key: *mut lock_class_key);
    pub fn blocking_notifier_call_chain(nh: *mut blocking_notifier_head, val: u64, v: *mut core::ffi::c_void) -> i32;
    pub fn blocking_notifier_chain_register(nh: *mut blocking_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn blocking_notifier_chain_unregister(nh: *mut blocking_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn digital_cdc_rsc_mgr_hw_vote_disable(vote_handle: *mut clk, dev: *mut device);
    pub fn digital_cdc_rsc_mgr_hw_vote_enable(vote_handle: *mut clk, dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_file_inode"]
    pub fn file_inode(f: *const file) -> *mut inode;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_pde_data"]
    pub fn pde_data(inode: *const inode) -> *mut core::ffi::c_void;
    pub fn proc_create_data(arg0: *const u8, arg1: u16, arg2: *mut proc_dir_entry, arg3: *const proc_ops, arg4: *mut core::ffi::c_void) -> *mut proc_dir_entry;
    pub fn proc_mkdir(arg0: *const u8, arg1: *mut proc_dir_entry) -> *mut proc_dir_entry;
    pub fn proc_remove(arg0: *mut proc_dir_entry);
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn snd_event_client_deregister(dev: *mut device) -> i32;
    pub fn snd_event_client_register(dev: *mut device, snd_ev_ops: *const snd_event_ops, data: *mut core::ffi::c_void) -> i32;
    pub fn snd_event_notify(dev: *mut device, state: u32) -> i32;
    pub fn snd_info_create_card_entry(card: *mut snd_card, name: *const u8, parent: *mut snd_info_entry) -> *mut snd_info_entry;
    pub fn snd_info_create_module_entry(module: *mut module, name: *const u8, parent: *mut snd_info_entry) -> *mut snd_info_entry;
    pub fn snd_info_free_entry(entry: *mut snd_info_entry);
    pub fn snd_info_register(entry: *mut snd_info_entry) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_snd_soc_component_get_drvdata"]
    pub fn snd_soc_component_get_drvdata(c: *mut snd_soc_component) -> *mut core::ffi::c_void;
    pub fn snd_soc_component_init_regmap(component: *mut snd_soc_component, regmap: *mut regmap);
    pub fn snd_soc_component_read(component: *mut snd_soc_component, reg: u32) -> u32;
    pub fn snd_soc_component_update_bits(component: *mut snd_soc_component, reg: u32, mask: u32, val: u32) -> i32;
    pub fn snd_soc_component_write(component: *mut snd_soc_component, reg: u32, val: u32) -> i32;
    pub fn snd_soc_register_component(dev: *mut device, component_driver: *const snd_soc_component_driver, dai_drv: *mut snd_soc_dai_driver, num_dai: i32) -> i32;
    pub fn snd_soc_unregister_component_by_driver(dev: *mut device, component_driver: *const snd_soc_component_driver);
    pub fn typec_analog_acc_init(component: *mut snd_soc_component) -> i32;
    // --- subsystem: power_clk (7 symbols) ---
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_pm_runtime_mark_last_busy"]
    pub fn pm_runtime_mark_last_busy(dev: *mut device);
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_pm_runtime_put_autosuspend"]
    pub fn pm_runtime_put_autosuspend(dev: *mut device) -> i32;
    pub fn pm_runtime_set_autosuspend_delay(dev: *mut device, delay: i32);
    // --- subsystem: string (4 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    // --- subsystem: sync (4 symbols) ---
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (1 symbols) ---
    #[link_name = "__kabi_wrap_lpass_cdc_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
