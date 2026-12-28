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

// Kernel ABI Surface Summary (154 total, 47 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 6 symbols
//   [irq_work  ] 17 symbols
//   [log       ] 9 symbols
//   [mm        ] 5 symbols
//   [of        ] 5 symbols
//   [other     ] 85 symbols
//   [string    ] 8 symbols
//   [sync      ] 8 symbols
//   [time      ] 9 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (6 symbols) ---
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    #[link_name = "__kabi_wrap_nt36532_touch_device_init_wakeup"]
    pub fn device_init_wakeup(dev: *mut device, enable: bool) -> i32;
    #[link_name = "__kabi_wrap_nt36532_touch_device_may_wakeup"]
    pub fn device_may_wakeup(dev: *mut device) -> bool;
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn devm_pinctrl_put(p: *mut pinctrl);
    // --- subsystem: irq_work (17 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_nt36532_touch___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn disable_irq(irq: u32);
    #[link_name = "__kabi_wrap_nt36532_touch_disable_irq_wake"]
    pub fn disable_irq_wake(irq: u32) -> i32;
    pub fn enable_irq(irq: u32);
    #[link_name = "__kabi_wrap_nt36532_touch_enable_irq_wake"]
    pub fn enable_irq_wake(irq: u32) -> i32;
    pub fn free_irq(arg0: u32, arg1: *mut core::ffi::c_void) -> *const core::ffi::c_void;
    pub fn irq_set_affinity(irq: u32, cpumask: *const cpumask) -> i32;
    pub fn irq_to_desc(irq: u32) -> *mut irq_desc;
    #[link_name = "__kabi_wrap_nt36532_touch_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_nt36532_touch_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    pub fn request_threaded_irq(irq: u32, handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, thread_fn: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, flags: u64, name: *const u8, dev: *mut core::ffi::c_void) -> i32;
    // --- subsystem: log (9 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn seq_lseek(arg0: *mut file, arg1: i64, arg2: i32) -> i64;
    pub fn seq_open(arg0: *mut file, arg1: *const seq_operations) -> i32;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    #[link_name = "__kabi_wrap_nt36532_touch_seq_puts"]
    pub fn seq_puts(m: *mut seq_file, s: *const u8);
    pub fn seq_read(arg0: *mut file, arg1: *mut u8, arg2: u64, arg3: *mut i64) -> i64;
    pub fn seq_release(arg0: *mut inode, arg1: *mut file) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (5 symbols) ---
    pub fn __kvmalloc_node_noprof(size: u64, b: *mut [*mut kmem_cache; 14], align: u64, flags: u32, node: i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_nt36532_touch__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_nt36532_touch__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn kvfree(addr: *const core::ffi::c_void);
    // --- subsystem: of (5 symbols) ---
    pub fn of_get_named_gpio(np: *const device_node, list_name: *const u8, index: i32) -> i32;
    #[link_name = "__kabi_wrap_nt36532_touch_of_property_count_u32_elems"]
    pub fn of_property_count_u32_elems(np: *const device_node, propname: *const u8) -> i32;
    #[link_name = "__kabi_wrap_nt36532_touch_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_nt36532_touch_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    pub fn of_property_read_u32_index(np: *const device_node, propname: *const u8, index: u32, out_value: *mut u32) -> i32;
    // --- subsystem: other (85 symbols) ---
    #[link_name = "__kabi_wrap_nt36532_touch_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    #[link_name = "__kabi_wrap_nt36532_touch_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn __compiletime_assert_556();
    pub fn __compiletime_assert_557();
    pub fn __compiletime_assert_558();
    pub fn __compiletime_assert_559();
    pub fn __compiletime_assert_560();
    pub fn __compiletime_assert_561();
    pub fn __compiletime_assert_562();
    pub fn __compiletime_assert_563();
    pub fn __compiletime_assert_564();
    pub fn __compiletime_assert_565();
    pub fn __compiletime_assert_566();
    pub fn __compiletime_assert_567();
    pub fn __compiletime_assert_568();
    pub fn __compiletime_assert_569();
    pub fn __compiletime_assert_570();
    pub fn __compiletime_assert_571();
    pub fn __compiletime_assert_572();
    pub fn __compiletime_assert_573();
    pub fn __spi_register_driver(owner: *mut module, sdrv: *mut spi_driver) -> i32;
    pub fn add_common_data_to_buf(touch_id: i8, cmd: u32, mode: u32, length: i32, data: *mut i32);
    #[link_name = "__kabi_wrap_nt36532_touch_cpu_possible"]
    pub fn cpu_possible(cpu: u32) -> bool;
    #[link_name = "__kabi_wrap_nt36532_touch_cpumask_clear"]
    pub fn cpumask_clear(dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_nt36532_touch_cpumask_empty"]
    pub fn cpumask_empty(srcp: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_nt36532_touch_cpumask_set_cpu"]
    pub fn cpumask_set_cpu(cpu: u32, dstp: *mut cpumask);
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    pub fn dsi_panel_gesture_enable(on: bool);
    #[link_name = "__kabi_wrap_nt36532_touch_get_current"]
    pub fn get_current() -> *mut task_struct;
    pub fn get_raw_data_base(touch_id: i8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_nt36532_touch_gpio_direction_input"]
    pub fn gpio_direction_input(gpio: u32) -> i32;
    pub fn gpio_free(gpio: u32);
    #[link_name = "__kabi_wrap_nt36532_touch_gpio_get_value"]
    pub fn gpio_get_value(gpio: u32) -> i32;
    #[link_name = "__kabi_wrap_nt36532_touch_gpio_is_valid"]
    pub fn gpio_is_valid(number: i32) -> bool;
    pub fn gpio_request_one(gpio: u32, flags: u64, label: *const u8) -> i32;
    #[link_name = "__kabi_wrap_nt36532_touch_gpio_to_irq"]
    pub fn gpio_to_irq(gpio: u32) -> i32;
    pub fn input_allocate_device() -> *mut input_dev;
    pub fn input_free_device(dev: *mut input_dev);
    pub fn input_mt_init_slots(dev: *mut input_dev, num_slots: u32, flags: u32) -> i32;
    pub fn input_mt_report_slot_state(dev: *mut input_dev, tool_type: u32, active: bool) -> bool;
    #[link_name = "__kabi_wrap_nt36532_touch_input_mt_slot"]
    pub fn input_mt_slot(dev: *mut input_dev, slot: i32);
    pub fn input_register_device(arg0: *mut input_dev) -> i32;
    #[link_name = "__kabi_wrap_nt36532_touch_input_report_abs"]
    pub fn input_report_abs(dev: *mut input_dev, code: u32, value: i32);
    #[link_name = "__kabi_wrap_nt36532_touch_input_report_key"]
    pub fn input_report_key(dev: *mut input_dev, code: u32, value: i32);
    pub fn input_set_abs_params(dev: *mut input_dev, axis: u32, min: i32, max: i32, fuzz: i32, flat: i32);
    pub fn input_set_capability(dev: *mut input_dev, r#type: u32, code: u32);
    #[link_name = "__kabi_wrap_nt36532_touch_input_set_events_per_packet"]
    pub fn input_set_events_per_packet(dev: *mut input_dev, n_events: i32);
    #[link_name = "__kabi_wrap_nt36532_touch_input_sync"]
    pub fn input_sync(dev: *mut input_dev);
    pub fn input_unregister_device(arg0: *mut input_dev);
    #[link_name = "__kabi_wrap_nt36532_touch_kstrtou32"]
    pub fn kstrtou32(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_nt36532_touch_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mi_dsi_panel_lockdown_info_read(plockdowninfo: *mut u8) -> i64;
    #[link_name = "__kabi_wrap_nt36532_touch_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn notify_gesture_double_tap() -> i32;
    pub fn notify_gesture_single_tap() -> i32;
    pub fn notify_raw_data_update(touch_id: i8);
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    pub fn pm_relax(dev: *mut device);
    pub fn pm_stay_awake(dev: *mut device);
    #[link_name = "__kabi_wrap_nt36532_touch_pm_wakeup_event"]
    pub fn pm_wakeup_event(dev: *mut device, msec: u32);
    pub fn power_supply_is_system_supplied() -> i32;
    pub fn proc_create(name: *const u8, mode: u16, parent: *mut proc_dir_entry, proc_ops: *const proc_ops) -> *mut proc_dir_entry;
    pub fn register_touch_panel(dev: *mut device, touch_id: i8, hardware_param: *mut hardware_param, hardware_operation: *mut hardware_operation) -> i32;
    pub fn release_firmware(fw: *const firmware);
    pub fn remove_proc_entry(arg0: *const u8, arg1: *mut proc_dir_entry);
    pub fn request_firmware(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    pub fn rtc_time64_to_tm(time: i64, tm: *mut rtc_time);
    pub fn sched_setscheduler_nocheck(arg0: *mut task_struct, arg1: i32, arg2: *const sched_param) -> i32;
    pub fn set_cpus_allowed_ptr(p: *mut task_struct, new_mask: *const cpumask) -> i32;
    pub fn simple_strtol(cp: *const u8, endp: *mut *mut u8, base: u32) -> i64;
    #[link_name = "__kabi_wrap_nt36532_touch_spi_message_add_tail"]
    pub fn spi_message_add_tail(t: *mut spi_transfer, m: *mut spi_message);
    #[link_name = "__kabi_wrap_nt36532_touch_spi_message_init"]
    pub fn spi_message_init(m: *mut spi_message);
    #[link_name = "__kabi_wrap_nt36532_touch_spi_set_drvdata"]
    pub fn spi_set_drvdata(spi: *mut spi_device, data: *mut core::ffi::c_void);
    pub fn spi_setup(spi: *mut spi_device) -> i32;
    pub fn spi_sync(spi: *mut spi_device, message: *mut spi_message) -> i32;
    #[link_name = "__kabi_wrap_nt36532_touch_spi_unregister_driver"]
    pub fn spi_unregister_driver(sdrv: *mut spi_driver);
    pub fn sprintf(buf: *mut u8, fmt: *const u8, ...) -> i32;
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn update_fod_press_status(value: i32) -> i32;
    pub fn xiaomi_double_tap_wants_sensor() -> bool;
    pub fn xiaomi_get_gesture_type(touch_id: i8) -> u8;
    pub fn xiaomi_register_panel_notifier(dev: *mut device, touch_id: i8, panel_event_notifier_tag: i32, panel_event_notifier_client: i32);
    pub fn xiaomi_single_tap_wants_sensor() -> bool;
    // --- subsystem: string (8 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strim(arg0: *mut u8) -> *mut u8;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    pub fn strstr(arg0: *const u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (8 symbols) ---
    #[link_name = "__kabi_wrap_nt36532_touch___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn complete(arg0: *mut completion);
    #[link_name = "__kabi_wrap_nt36532_touch_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_lock_interruptible(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_nt36532_touch_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- subsystem: time (9 symbols) ---
    #[link_name = "__kabi_wrap_nt36532_touch_ktime_add_ms"]
    pub fn ktime_add_ms(kt: i64, msec: u64) -> i64;
    #[link_name = "__kabi_wrap_nt36532_touch_ktime_before"]
    pub fn ktime_before(cmp1: i64, cmp2: i64) -> bool;
    pub fn ktime_get() -> i64;
    #[link_name = "__kabi_wrap_nt36532_touch_ktime_get_ns"]
    pub fn ktime_get_ns() -> u64;
    pub fn ktime_get_real_ts64(tv: *mut timespec64);
    pub fn msleep(msecs: u32);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_nt36532_touch_udelay"]
    pub fn udelay(usec: u64);
    #[link_name = "__kabi_wrap_nt36532_touch_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_nt36532_touch_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_nt36532_touch_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut nr_cpu_ids: u32;
    pub static mut sys_tz: timezone;
    pub static mut system_dfl_long_wq: *mut workqueue_struct;
    pub static mut system_dfl_wq: *mut workqueue_struct;
    pub static mut system_freezable_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_freezable_wq: *mut workqueue_struct;
    pub static mut system_highpri_wq: *mut workqueue_struct;
    pub static mut system_long_wq: *mut workqueue_struct;
    pub static mut system_percpu_wq: *mut workqueue_struct;
    pub static mut system_power_efficient_wq: *mut workqueue_struct;
}
