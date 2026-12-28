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

// Kernel ABI Surface Summary (117 total, 52 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 11 symbols
//   [io        ] 2 symbols
//   [irq_work  ] 10 symbols
//   [log       ] 6 symbols
//   [mm        ] 6 symbols
//   [of        ] 5 symbols
//   [other     ] 44 symbols
//   [power_clk ] 14 symbols
//   [string    ] 4 symbols
//   [sync      ] 12 symbols
//   [time      ] 1 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (11 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_dev_get_platdata"]
    pub fn dev_get_platdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_device_init_wakeup"]
    pub fn device_init_wakeup(dev: *mut device, enable: bool) -> i32;
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    pub fn platform_get_irq_byname(arg0: *mut platform_device, arg1: *const u8) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    // --- subsystem: io (2 symbols) ---
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_ioread32"]
    pub fn ioread32(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_iowrite32"]
    pub fn iowrite32(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: irq_work (10 symbols) ---
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn disable_irq_nosync(irq: u32);
    pub fn enable_irq(irq: u32);
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_irq_find_mapping"]
    pub fn irq_find_mapping(domain: *mut irq_domain, hwirq: u64) -> u32;
    pub fn irq_get_irq_data(irq: u32) -> *mut irq_data;
    pub fn irq_set_irq_wake(irq: u32, on: u32) -> i32;
    pub fn request_threaded_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (6 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (6 symbols) ---
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_devm_kcalloc"]
    pub fn devm_kcalloc(dev: *mut device, n: u64, size: u64, flags: u32) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (5 symbols) ---
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_register_swr_devices(master: *mut swr_master) -> i32;
    // --- subsystem: other (44 symbols) ---
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn cpu_latency_qos_add_request(req: *mut pm_qos_request, value: i32);
    pub fn cpu_latency_qos_remove_request(req: *mut pm_qos_request);
    pub fn cpu_latency_qos_update_request(req: *mut pm_qos_request, new_value: i32);
    pub fn digital_cdc_rsc_mgr_hw_vote_disable(vote_handle: *mut clk, dev: *mut device);
    pub fn digital_cdc_rsc_mgr_hw_vote_enable(vote_handle: *mut clk, dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_file_inode"]
    pub fn file_inode(f: *const file) -> *mut inode;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_gpio_is_valid"]
    pub fn gpio_is_valid(number: i32) -> bool;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_gpio_to_irq"]
    pub fn gpio_to_irq(gpio: u32) -> i32;
    pub fn handle_nested_irq(irq: u32);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_irqd_irq_disabled"]
    pub fn irqd_irq_disabled(d: *mut irq_data) -> bool;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_irqd_set_trigger_type"]
    pub fn irqd_set_trigger_type(d: *mut irq_data, r#type: u32);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_pde_data"]
    pub fn pde_data(inode: *const inode) -> *mut core::ffi::c_void;
    pub fn pm_relax(dev: *mut device);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_pm_request_autosuspend"]
    pub fn pm_request_autosuspend(dev: *mut device) -> i32;
    pub fn pm_stay_awake(dev: *mut device);
    pub fn proc_create_data(arg0: *const u8, arg1: u16, arg2: *mut proc_dir_entry, arg3: *const proc_ops, arg4: *mut core::ffi::c_void) -> *mut proc_dir_entry;
    pub fn proc_mkdir(arg0: *const u8, arg1: *mut proc_dir_entry) -> *mut proc_dir_entry;
    pub fn proc_remove(arg0: *mut proc_dir_entry);
    pub fn schedule_timeout(timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn swr_device_down(swr_dev: *mut swr_device) -> i32;
    pub fn swr_device_up(swr_dev: *mut swr_device) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_swr_get_ctrl_data"]
    pub fn swr_get_ctrl_data(master: *const swr_master) -> *mut core::ffi::c_void;
    pub fn swr_master_add_boarddevices(master: *mut swr_master);
    pub fn swr_port_response(mstr: *mut swr_master, tid: u8);
    pub fn swr_register_master(master: *mut swr_master) -> i32;
    pub fn swr_reset_device(swr_dev: *mut swr_device) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_swr_set_ctrl_data"]
    pub fn swr_set_ctrl_data(master: *mut swr_master, data: *mut core::ffi::c_void);
    pub fn swr_set_device_group(swr_dev: *mut swr_device, id: u8) -> i32;
    pub fn swr_unregister_master(master: *mut swr_master);
    // --- subsystem: power_clk (14 symbols) ---
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn pm_runtime_autosuspend_expiration(dev: *mut device) -> u64;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_pm_runtime_disable"]
    pub fn pm_runtime_disable(dev: *mut device);
    pub fn pm_runtime_enable(dev: *mut device);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_pm_runtime_enabled"]
    pub fn pm_runtime_enabled(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_pm_runtime_get_sync"]
    pub fn pm_runtime_get_sync(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_pm_runtime_mark_last_busy"]
    pub fn pm_runtime_mark_last_busy(dev: *mut device);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_pm_runtime_put_autosuspend"]
    pub fn pm_runtime_put_autosuspend(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_pm_runtime_set_active"]
    pub fn pm_runtime_set_active(dev: *mut device) -> i32;
    pub fn pm_runtime_set_autosuspend_delay(dev: *mut device, delay: i32);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_pm_runtime_set_suspended"]
    pub fn pm_runtime_set_suspended(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_pm_runtime_suspend"]
    pub fn pm_runtime_suspend(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_pm_runtime_suspended"]
    pub fn pm_runtime_suspended(dev: *mut device) -> bool;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_pm_runtime_use_autosuspend"]
    pub fn pm_runtime_use_autosuspend(dev: *mut device);
    // --- subsystem: string (4 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strnlen(arg0: *const u8, arg1: u64) -> u64;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (12 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn complete(arg0: *mut completion);
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_swr_ctrl_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static param_ops_int: kernel_param_ops;
}
