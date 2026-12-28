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

// Kernel ABI Surface Summary (145 total, 55 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 17 symbols
//   [irq_work  ] 10 symbols
//   [log       ] 7 symbols
//   [mm        ] 8 symbols
//   [of        ] 11 symbols
//   [other     ] 58 symbols
//   [power_clk ] 5 symbols
//   [qcom_ipc  ] 2 symbols
//   [string    ] 10 symbols
//   [sync      ] 10 symbols
//   [time      ] 5 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (17 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    pub fn devm_gpio_request_one(dev: *mut device, gpio: u32, flags: u64, label: *const u8) -> i32;
    pub fn devm_request_threaded_irq(dev: *mut device, irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, irqflags: u64, devname: *const u8, dev_id: *mut core::ffi::c_void) -> i32;
    pub fn misc_deregister(misc: *mut miscdevice);
    pub fn misc_register(misc: *mut miscdevice) -> i32;
    pub fn platform_device_register(arg0: *mut platform_device) -> i32;
    pub fn platform_device_unregister(arg0: *mut platform_device);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_goodix_ts_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_goodix_ts_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    pub fn sysfs_create_bin_file(kobj: *mut kobject, attr: *const bin_attribute) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_remove_bin_file(kobj: *mut kobject, attr: *const bin_attribute);
    #[link_name = "__kabi_wrap_goodix_ts_sysfs_remove_file"]
    pub fn sysfs_remove_file(kobj: *mut kobject, attr: *const attribute);
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: irq_work (10 symbols) ---
    #[link_name = "__kabi_wrap_goodix_ts___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn disable_irq_nosync(irq: u32);
    #[link_name = "__kabi_wrap_goodix_ts_disable_irq_wake"]
    pub fn disable_irq_wake(irq: u32) -> i32;
    pub fn enable_irq(irq: u32);
    #[link_name = "__kabi_wrap_goodix_ts_enable_irq_wake"]
    pub fn enable_irq_wake(irq: u32) -> i32;
    pub fn irq_to_desc(irq: u32) -> *mut irq_desc;
    #[link_name = "__kabi_wrap_goodix_ts_schedule_delayed_work"]
    pub fn schedule_delayed_work(dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_goodix_ts_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_goodix_ts_to_delayed_work"]
    pub fn to_delayed_work(work: *mut work_struct) -> *mut delayed_work;
    // --- subsystem: log (7 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_goodix_ts_seq_puts"]
    pub fn seq_puts(m: *mut seq_file, s: *const u8);
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (8 symbols) ---
    #[link_name = "__kabi_wrap_goodix_ts__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_goodix_ts__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_goodix_ts__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_goodix_ts_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn vfree(addr: *const core::ffi::c_void);
    pub fn vmalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: of (11 symbols) ---
    pub fn of_count_phandle_with_args(np: *const device_node, list_name: *const u8, cells_name: *const u8) -> i32;
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    pub fn of_drm_find_panel(np: *const device_node) -> *mut drm_panel;
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_goodix_ts_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_goodix_ts_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_of_property_read_string_array"]
    pub fn of_property_read_string_array(np: *const device_node, propname: *const u8, out_strs: *mut *const u8, sz: u64) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (58 symbols) ---
    #[link_name = "__kabi_wrap_goodix_ts_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_goodix_ts_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_goodix_ts___le16_to_cpup"]
    pub fn __le16_to_cpup(p: *const u16) -> u16;
    #[link_name = "__kabi_wrap_goodix_ts___le32_to_cpup"]
    pub fn __le32_to_cpup(p: *const u32) -> u32;
    pub fn __spi_register_driver(owner: *mut module, sdrv: *mut spi_driver) -> i32;
    pub fn blocking_notifier_call_chain(nh: *mut blocking_notifier_head, val: u64, v: *mut core::ffi::c_void) -> i32;
    pub fn blocking_notifier_chain_register(nh: *mut blocking_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn blocking_notifier_chain_unregister(nh: *mut blocking_notifier_head, nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_board_data"]
    pub fn board_data(core: *mut goodix_ts_core) -> *mut goodix_ts_board_data;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    #[link_name = "__kabi_wrap_goodix_ts_div_s64"]
    pub fn div_s64(dividend: i64, divisor: i32) -> i64;
    #[link_name = "__kabi_wrap_goodix_ts_gpio_direction_output"]
    pub fn gpio_direction_output(gpio: u32, value: i32) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_gpio_to_irq"]
    pub fn gpio_to_irq(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_i2c_check_functionality"]
    pub fn i2c_check_functionality(adap: *mut i2c_adapter, func: u32) -> bool;
    pub fn i2c_del_driver(driver: *mut i2c_driver);
    pub fn i2c_register_driver(owner: *mut module, driver: *mut i2c_driver) -> i32;
    pub fn i2c_transfer(adap: *mut i2c_adapter, msgs: *mut i2c_msg, num: i32) -> i32;
    pub fn input_allocate_device() -> *mut input_dev;
    pub fn input_free_device(dev: *mut input_dev);
    pub fn input_mt_init_slots(dev: *mut input_dev, num_slots: u32, flags: u32) -> i32;
    pub fn input_mt_report_slot_state(dev: *mut input_dev, tool_type: u32, active: bool) -> bool;
    #[link_name = "__kabi_wrap_goodix_ts_input_mt_slot"]
    pub fn input_mt_slot(dev: *mut input_dev, slot: i32);
    pub fn input_mt_sync_frame(dev: *mut input_dev);
    pub fn input_register_device(arg0: *mut input_dev) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_input_report_abs"]
    pub fn input_report_abs(dev: *mut input_dev, code: u32, value: i32);
    #[link_name = "__kabi_wrap_goodix_ts_input_report_key"]
    pub fn input_report_key(dev: *mut input_dev, code: u32, value: i32);
    pub fn input_set_abs_params(dev: *mut input_dev, axis: u32, min: i32, max: i32, fuzz: i32, flat: i32);
    pub fn input_set_capability(dev: *mut input_dev, r#type: u32, code: u32);
    #[link_name = "__kabi_wrap_goodix_ts_input_set_drvdata"]
    pub fn input_set_drvdata(dev: *mut input_dev, data: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_goodix_ts_input_sync"]
    pub fn input_sync(dev: *mut input_dev);
    pub fn input_unregister_device(arg0: *mut input_dev);
    pub fn kobject_create_and_add(name: *const u8, parent: *mut kobject) -> *mut kobject;
    pub fn kobject_init_and_add(kobj: *mut kobject, ktype: *const kobj_type, parent: *mut kobject, fmt: *const u8, ...) -> i32;
    pub fn kobject_put(kobj: *mut kobject);
    #[link_name = "__kabi_wrap_goodix_ts_kstrtol"]
    pub fn kstrtol(s: *const u8, base: u32, res: *mut i64) -> i32;
    pub fn kthread_create_on_node(threadfn: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, node: i32, namefmt: *mut u8, ...) -> *mut task_struct;
    #[link_name = "__kabi_wrap_goodix_ts_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_goodix_ts_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_goodix_ts_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_goodix_ts_pde_data"]
    pub fn pde_data(inode: *const inode) -> *mut core::ffi::c_void;
    pub fn proc_create_data(arg0: *const u8, arg1: u16, arg2: *mut proc_dir_entry, arg3: *const proc_ops, arg4: *mut core::ffi::c_void) -> *mut proc_dir_entry;
    pub fn proc_mkdir(arg0: *const u8, arg1: *mut proc_dir_entry) -> *mut proc_dir_entry;
    pub fn qts_client_register(qts_vendor_data: *mut qts_vendor_data) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn remove_proc_entry(arg0: *const u8, arg1: *mut proc_dir_entry);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn single_open_size(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void, arg3: u64) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_spi_message_add_tail"]
    pub fn spi_message_add_tail(t: *mut spi_transfer, m: *mut spi_message);
    #[link_name = "__kabi_wrap_goodix_ts_spi_message_init"]
    pub fn spi_message_init(m: *mut spi_message);
    pub fn spi_setup(spi: *mut spi_device) -> i32;
    pub fn spi_sync(spi: *mut spi_device, message: *mut spi_message) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_spi_unregister_driver"]
    pub fn spi_unregister_driver(sdrv: *mut spi_driver);
    // --- subsystem: power_clk (5 symbols) ---
    pub fn devm_regulator_get(dev: *mut device, id: *const u8) -> *mut regulator;
    pub fn regulator_count_voltages(regulator: *mut regulator) -> i32;
    pub fn regulator_disable(regulator: *mut regulator) -> i32;
    pub fn regulator_enable(regulator: *mut regulator) -> i32;
    pub fn regulator_set_load(regulator: *mut regulator, load_uA: i32) -> i32;
    // --- subsystem: qcom_ipc (2 symbols) ---
    pub fn panel_event_notifier_register(tag: u32, client_handle: u32, panel: *mut drm_panel, notif_handler: Option<unsafe extern "C" fn(u32, *mut panel_event_notification, *mut core::ffi::c_void)>, pvt_data: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn panel_event_notifier_unregister(cookie: *mut core::ffi::c_void);
    // --- subsystem: string (10 symbols) ---
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlcat(arg0: *mut u8, arg1: *const u8, arg2: u64) -> u64;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnlen(arg0: *const u8, arg1: u64) -> u64;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    pub fn strstr(arg0: *const u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (10 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_goodix_ts___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_goodix_ts_atomic_cmpxchg"]
    pub fn atomic_cmpxchg(v: *mut atomic_t, old: i32, new: i32) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_goodix_ts_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    #[link_name = "__kabi_wrap_goodix_ts_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_trylock(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn wake_up_process(tsk: *mut task_struct) -> i32;
    // --- subsystem: time (5 symbols) ---
    pub fn ktime_get() -> i64;
    #[link_name = "__kabi_wrap_goodix_ts_ktime_to_ms"]
    pub fn ktime_to_ms(kt: i64) -> i64;
    pub fn msleep(msecs: u32);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_goodix_ts_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_goodix_ts_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_goodix_ts_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
