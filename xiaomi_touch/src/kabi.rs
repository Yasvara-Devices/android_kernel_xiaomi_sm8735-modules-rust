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

// Kernel ABI Surface Summary (149 total, 46 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 16 symbols
//   [irq_work  ] 10 symbols
//   [log       ] 4 symbols
//   [mm        ] 6 symbols
//   [net       ] 2 symbols
//   [of        ] 6 symbols
//   [other     ] 75 symbols
//   [qcom_ipc  ] 2 symbols
//   [string    ] 6 symbols
//   [sync      ] 15 symbols
//   [time      ] 5 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (16 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_tevent_add_int(event: *mut misight_mievent, key: *const u8, value: i64) -> i32;
    pub fn cdev_tevent_add_str(event: *mut misight_mievent, key: *const u8, value: *const u8) -> i32;
    pub fn cdev_tevent_alloc(eventid: u32) -> *mut misight_mievent;
    pub fn cdev_tevent_destroy(event: *mut misight_mievent);
    pub fn cdev_tevent_write(event: *mut misight_mievent) -> i32;
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    pub fn misc_deregister(misc: *mut miscdevice);
    pub fn misc_register(misc: *mut miscdevice) -> i32;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    pub fn sysfs_create_group(kobj: *mut kobject, grp: *const attribute_group) -> i32;
    pub fn sysfs_notify(kobj: *mut kobject, dir: *const u8, attr: *const u8);
    pub fn sysfs_remove_group(kobj: *mut kobject, grp: *const attribute_group);
    // --- subsystem: irq_work (10 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_xiaomi_touch___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_xiaomi_touch_mod_delayed_work"]
    pub fn mod_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_xiaomi_touch_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_xiaomi_touch_schedule_delayed_work"]
    pub fn schedule_delayed_work(dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_xiaomi_touch_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (4 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (6 symbols) ---
    pub fn __kvmalloc_node_noprof(size: u64, b: *mut [*mut kmem_cache; 14], align: u64, flags: u32, node: i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_xiaomi_touch__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_xiaomi_touch_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    pub fn kvfree(addr: *const core::ffi::c_void);
    pub fn remap_pfn_range(vma: *mut vm_area_struct, addr: u64, pfn: u64, size: u64, pgprot: pgprot_t) -> i32;
    // --- subsystem: net (2 symbols) ---
    #[link_name = "__kabi_wrap_xiaomi_touch_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_xiaomi_touch_skb_get"]
    pub fn skb_get(skb: *mut sk_buff) -> *mut sk_buff;
    // --- subsystem: of (6 symbols) ---
    pub fn of_count_phandle_with_args(np: *const device_node, list_name: *const u8, cells_name: *const u8) -> i32;
    pub fn of_drm_find_panel(np: *const device_node) -> *mut drm_panel;
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    #[link_name = "__kabi_wrap_xiaomi_touch_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_xiaomi_touch_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    #[link_name = "__kabi_wrap_xiaomi_touch_of_property_read_u32_array"]
    pub fn of_property_read_u32_array(np: *const device_node, propname: *const u8, out_values: *mut u32, sz: u64) -> i32;
    // --- subsystem: other (75 symbols) ---
    #[link_name = "__kabi_wrap_xiaomi_touch_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn __compiletime_assert_551();
    pub fn __compiletime_assert_552();
    pub fn __compiletime_assert_580();
    pub fn __compiletime_assert_585();
    pub fn __compiletime_assert_586();
    pub fn __compiletime_assert_587();
    pub fn __compiletime_assert_881();
    pub fn __compiletime_assert_882();
    pub fn cpu_latency_qos_add_request(req: *mut pm_qos_request, value: i32);
    pub fn cpu_latency_qos_remove_request(req: *mut pm_qos_request);
    pub fn cpu_latency_qos_update_request(req: *mut pm_qos_request, new_value: i32);
    pub fn cpufreq_cpu_get(cpu: u32) -> *mut cpufreq_policy;
    pub fn cpufreq_cpu_put(policy: *mut cpufreq_policy);
    #[link_name = "__kabi_wrap_xiaomi_touch_current_user_ns"]
    pub fn current_user_ns() -> *mut user_namespace;
    pub fn default_llseek(file: *mut file, offset: i64, whence: i32) -> i64;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    #[link_name = "__kabi_wrap_xiaomi_touch_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    pub fn freq_qos_add_request(qos: *mut freq_constraints, req: *mut freq_qos_request, r#type: u32, value: i32) -> i32;
    pub fn freq_qos_remove_request(req: *mut freq_qos_request) -> i32;
    pub fn freq_qos_update_request(req: *mut freq_qos_request, new_value: i32) -> i32;
    #[link_name = "__kabi_wrap_xiaomi_touch_generic___clear_bit"]
    pub fn generic___clear_bit(nr: u64, addr: *mut u64);
    #[link_name = "__kabi_wrap_xiaomi_touch_generic___set_bit"]
    pub fn generic___set_bit(nr: u64, addr: *mut u64);
    #[link_name = "__kabi_wrap_xiaomi_touch_gid_valid"]
    pub fn gid_valid(gid: kgid_t) -> bool;
    #[link_name = "__kabi_wrap_xiaomi_touch_input_abs_get_max"]
    pub fn input_abs_get_max(dev: *mut input_dev, axis: u32) -> i32;
    pub fn input_allocate_device() -> *mut input_dev;
    pub fn input_close_device(arg0: *mut input_handle);
    pub fn input_free_device(dev: *mut input_dev);
    pub fn input_mt_init_slots(dev: *mut input_dev, num_slots: u32, flags: u32) -> i32;
    pub fn input_mt_report_slot_state(dev: *mut input_dev, tool_type: u32, active: bool) -> bool;
    #[link_name = "__kabi_wrap_xiaomi_touch_input_mt_slot"]
    pub fn input_mt_slot(dev: *mut input_dev, slot: i32);
    pub fn input_open_device(arg0: *mut input_handle) -> i32;
    pub fn input_register_device(arg0: *mut input_dev) -> i32;
    pub fn input_register_handle(arg0: *mut input_handle) -> i32;
    pub fn input_register_handler(arg0: *mut input_handler) -> i32;
    #[link_name = "__kabi_wrap_xiaomi_touch_input_report_abs"]
    pub fn input_report_abs(dev: *mut input_dev, code: u32, value: i32);
    #[link_name = "__kabi_wrap_xiaomi_touch_input_report_key"]
    pub fn input_report_key(dev: *mut input_dev, code: u32, value: i32);
    pub fn input_set_abs_params(dev: *mut input_dev, axis: u32, min: i32, max: i32, fuzz: i32, flat: i32);
    #[link_name = "__kabi_wrap_xiaomi_touch_input_sync"]
    pub fn input_sync(dev: *mut input_dev);
    pub fn input_unregister_device(arg0: *mut input_dev);
    pub fn input_unregister_handle(arg0: *mut input_handle);
    pub fn input_unregister_handler(arg0: *mut input_handler);
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    pub fn kthread_create_on_node(threadfn: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, node: i32, namefmt: *mut u8, ...) -> *mut task_struct;
    pub fn kthread_should_stop() -> bool;
    pub fn kthread_stop(k: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_xiaomi_touch_list_add_tail_rcu"]
    pub fn list_add_tail_rcu(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_xiaomi_touch_list_del_rcu"]
    pub fn list_del_rcu(entry: *mut list_head);
    #[link_name = "__kabi_wrap_xiaomi_touch_make_kgid"]
    pub fn make_kgid(from: *mut user_namespace, gid: u32) -> kgid_t;
    #[link_name = "__kabi_wrap_xiaomi_touch_make_kuid"]
    pub fn make_kuid(from: *mut user_namespace, uid: u32) -> kuid_t;
    #[link_name = "__kabi_wrap_xiaomi_touch_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_xiaomi_touch_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_xiaomi_touch_netlink_kernel_create"]
    pub fn netlink_kernel_create(net: *mut net, unit: i32, cfg: *mut netlink_kernel_cfg) -> *mut sock;
    pub fn netlink_kernel_release(sk: *mut sock);
    pub fn netlink_unicast(ssk: *mut sock, skb: *mut sk_buff, portid: u32, nonblock: i32) -> i32;
    #[link_name = "__kabi_wrap_xiaomi_touch_nlmsg_hdr"]
    pub fn nlmsg_hdr(skb: *const sk_buff) -> *mut nlmsghdr;
    #[link_name = "__kabi_wrap_xiaomi_touch_nlmsg_put"]
    pub fn nlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, r#type: i32, payload: i32, flags: i32) -> *mut nlmsghdr;
    #[link_name = "__kabi_wrap_xiaomi_touch_pde_data"]
    pub fn pde_data(inode: *const inode) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_xiaomi_touch_poll_wait"]
    pub fn poll_wait(filp: *mut file, wait_address: *mut wait_queue_head, p: *mut poll_table_struct);
    pub fn power_supply_get_by_name(name: *const u8) -> *mut power_supply;
    pub fn power_supply_get_property(psy: *mut power_supply, psp: u32, val: *mut power_supply_propval) -> i32;
    pub fn power_supply_reg_notifier(nb: *mut notifier_block) -> i32;
    pub fn power_supply_unreg_notifier(nb: *mut notifier_block);
    pub fn proc_create_data(arg0: *const u8, arg1: u16, arg2: *mut proc_dir_entry, arg3: *const proc_ops, arg4: *mut core::ffi::c_void) -> *mut proc_dir_entry;
    pub fn proc_create_seq_private(name: *const u8, mode: u16, parent: *mut proc_dir_entry, ops: *const seq_operations, state_size: u32, data: *mut core::ffi::c_void) -> *mut proc_dir_entry;
    pub fn proc_remove(arg0: *mut proc_dir_entry);
    pub fn proc_set_user(arg0: *mut proc_dir_entry, arg1: kuid_t, arg2: kgid_t);
    pub fn rtc_time64_to_tm(time: i64, tm: *mut rtc_time);
    pub fn schedule();
    pub fn sscanf(arg0: *const u8, arg1: *const u8, ...) -> i32;
    pub fn synchronize_rcu();
    pub fn time64_to_tm(totalsecs: i64, offset: i32, result: *mut tm);
    #[link_name = "__kabi_wrap_xiaomi_touch_uid_valid"]
    pub fn uid_valid(uid: kuid_t) -> bool;
    #[link_name = "__kabi_wrap_xiaomi_touch_virt_to_phys"]
    pub fn virt_to_phys(x: *const core::ffi::c_void) -> u64;
    // --- subsystem: qcom_ipc (2 symbols) ---
    pub fn panel_event_notifier_register(tag: u32, client_handle: u32, panel: *mut drm_panel, notif_handler: Option<unsafe extern "C" fn(u32, *mut panel_event_notification, *mut core::ffi::c_void)>, pvt_data: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn panel_event_notifier_unregister(cookie: *mut core::ffi::c_void);
    // --- subsystem: string (6 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (15 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_xiaomi_touch___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_xiaomi_touch_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_xiaomi_touch_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_xiaomi_touch_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_xiaomi_touch_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_xiaomi_touch_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_xiaomi_touch_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wake_up_process(tsk: *mut task_struct) -> i32;
    // --- subsystem: time (5 symbols) ---
    pub fn ktime_get() -> i64;
    #[link_name = "__kabi_wrap_xiaomi_touch_ktime_get_ns"]
    pub fn ktime_get_ns() -> u64;
    pub fn ktime_get_real_ts64(tv: *mut timespec64);
    pub fn msleep(msecs: u32);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_xiaomi_touch_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_xiaomi_touch_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut init_net: net;
    pub static mut system_dfl_long_wq: *mut workqueue_struct;
    pub static mut system_dfl_wq: *mut workqueue_struct;
    pub static mut system_freezable_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_freezable_wq: *mut workqueue_struct;
    pub static mut system_highpri_wq: *mut workqueue_struct;
    pub static mut system_long_wq: *mut workqueue_struct;
    pub static mut system_percpu_wq: *mut workqueue_struct;
    pub static mut system_power_efficient_wq: *mut workqueue_struct;
}
