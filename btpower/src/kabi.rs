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

// Kernel ABI Surface Summary (109 total, 41 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 10 symbols
//   [irq_work  ] 4 symbols
//   [log       ] 6 symbols
//   [mm        ] 5 symbols
//   [net       ] 6 symbols
//   [of        ] 11 symbols
//   [other     ] 37 symbols
//   [power_clk ] 10 symbols
//   [qcom_ipc  ] 3 symbols
//   [string    ] 5 symbols
//   [sync      ] 8 symbols
//   [time      ] 2 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (10 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_create_file(device: *mut device, entry: *const device_attribute) -> i32;
    pub fn devm_nvmem_cell_get(dev: *mut device, id: *const u8) -> *mut nvmem_cell;
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_btpower_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_btpower_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    // --- subsystem: irq_work (4 symbols) ---
    #[link_name = "__kabi_wrap_btpower___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_btpower_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    // --- subsystem: log (6 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (5 symbols) ---
    #[link_name = "__kabi_wrap_btpower__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_btpower__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_btpower_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_btpower_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    // --- subsystem: net (6 symbols) ---
    #[link_name = "__kabi_wrap_btpower_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    pub fn skb_dequeue(list: *mut sk_buff_head) -> *mut sk_buff;
    pub fn skb_pull(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_btpower_skb_put_data"]
    pub fn skb_put_data(skb: *mut sk_buff, data: *const core::ffi::c_void, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_btpower_skb_queue_head_init"]
    pub fn skb_queue_head_init(list: *mut sk_buff_head);
    pub fn skb_queue_tail(list: *mut sk_buff_head, newsk: *mut sk_buff);
    // --- subsystem: of (11 symbols) ---
    pub fn of_device_get_match_data(dev: *const device) -> *const core::ffi::c_void;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    pub fn of_get_next_available_child(node: *const device_node, prev: *mut device_node) -> *mut device_node;
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    #[link_name = "__kabi_wrap_btpower_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_btpower_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_btpower_of_property_read_string_array"]
    pub fn of_property_read_string_array(np: *const device_node, propname: *const u8, out_strs: *mut *const u8, sz: u64) -> i32;
    #[link_name = "__kabi_wrap_btpower_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_btpower_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (37 symbols) ---
    #[link_name = "__kabi_wrap_btpower_ConvertClientReqToString"]
    pub fn ConvertClientReqToString(arg: i32) -> *mut u8;
    #[link_name = "__kabi_wrap_btpower_ConvertGrantRetToString"]
    pub fn ConvertGrantRetToString(state: i32) -> *mut u8;
    #[link_name = "__kabi_wrap_btpower_ConvertGrantToString"]
    pub fn ConvertGrantToString(state: u32) -> *mut u8;
    #[link_name = "__kabi_wrap_btpower_ConvertPowerStatusToString"]
    pub fn ConvertPowerStatusToString(state: i32) -> *mut u8;
    #[link_name = "__kabi_wrap_btpower_ConvertRegisterModeToString"]
    pub fn ConvertRegisterModeToString(reg_mode: i32) -> *mut u8;
    #[link_name = "__kabi_wrap_btpower_ConvertRetentionModeToString"]
    pub fn ConvertRetentionModeToString(state: i32) -> *mut u8;
    #[link_name = "__kabi_wrap_btpower_ConvertSsrStatusToString"]
    pub fn ConvertSsrStatusToString(state: i32) -> *mut u8;
    #[link_name = "__kabi_wrap_btpower_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_btpower_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_btpower___be32_to_cpup"]
    pub fn __be32_to_cpup(p: *const u32) -> u32;
    pub fn cnss_utils_fmd_status(is_enabled: i32) -> i32;
    #[link_name = "__kabi_wrap_btpower_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_btpower_gpio_direction_input"]
    pub fn gpio_direction_input(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_btpower_gpio_direction_output"]
    pub fn gpio_direction_output(gpio: u32, value: i32) -> i32;
    pub fn gpio_free(gpio: u32);
    #[link_name = "__kabi_wrap_btpower_gpio_get_value"]
    pub fn gpio_get_value(gpio: u32) -> i32;
    pub fn gpio_request(gpio: u32, label: *const u8) -> i32;
    #[link_name = "__kabi_wrap_btpower_gpio_set_value"]
    pub fn gpio_set_value(gpio: u32, value: i32);
    #[link_name = "__kabi_wrap_btpower_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_btpower_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn msm_gpio_mpm_wake_set(gpio: u32, enable: bool) -> i32;
    pub fn nvmem_cell_read(cell: *mut nvmem_cell, len: *mut u64) -> *mut core::ffi::c_void;
    pub fn nvmem_cell_write(cell: *mut nvmem_cell, buf: *mut core::ffi::c_void, len: u64) -> i32;
    pub fn panic(fmt: *const u8, ...);
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    #[link_name = "__kabi_wrap_btpower_register_chrdev"]
    pub fn register_chrdev(major: u32, name: *const u8, fops: *const file_operations) -> i32;
    pub fn rfkill_alloc(name: *const u8, parent: *mut device, r#type: u32, ops: *const rfkill_ops, ops_data: *mut core::ffi::c_void) -> *mut rfkill;
    pub fn rfkill_destroy(rfkill: *mut rfkill);
    pub fn rfkill_init_sw_state(rfkill: *mut rfkill, blocked: bool);
    pub fn rfkill_register(rfkill: *mut rfkill) -> i32;
    pub fn rfkill_unregister(rfkill: *mut rfkill);
    pub fn schedule_timeout(timeout: i64) -> i64;
    pub fn send_sig_info(arg0: i32, arg1: *mut kernel_siginfo, arg2: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_btpower_unregister_chrdev"]
    pub fn unregister_chrdev(major: u32, name: *const u8);
    // --- subsystem: power_clk (10 symbols) ---
    #[link_name = "__kabi_wrap_btpower_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    #[link_name = "__kabi_wrap_btpower_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn devm_clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn regulator_get_voltage(regulator: *mut regulator) -> i32;
    pub fn regulator_put(regulator: *mut regulator);
    pub fn regulator_set_load(regulator: *mut regulator, load_uA: i32) -> i32;
    pub fn regulator_set_voltage(regulator: *mut regulator, min_uV: i32, max_uV: i32) -> i32;
    // --- subsystem: qcom_ipc (3 symbols) ---
    pub fn qmp_get(dev: *mut device) -> *mut qmp;
    pub fn qmp_put(qmp: *mut qmp);
    pub fn qmp_send(qmp: *mut qmp, fmt: *const u8, ...) -> i32;
    // --- subsystem: string (5 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlen(arg0: *const u8) -> u64;
    // --- subsystem: sync (8 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_btpower___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    // --- subsystem: time (2 symbols) ---
    pub fn msleep(msecs: u32);
    #[link_name = "__kabi_wrap_btpower_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_btpower_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_btpower_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut system_highpri_wq: *mut workqueue_struct;
}
