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

// Kernel ABI Surface Summary (175 total, 86 static-inline wrappers in kabi_glue.c, 1 asm helpers):
//   [driver    ] 1 symbols
//   [irq_work  ] 9 symbols
//   [log       ] 2 symbols
//   [mm        ] 6 symbols
//   [net       ] 16 symbols
//   [other     ] 115 symbols
//   [qcom_ipc  ] 2 symbols
//   [string    ] 4 symbols
//   [sync      ] 9 symbols
//   [time      ] 11 symbols

extern "C" {
    // --- subsystem: driver (1 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_shs_dev_core_stats_rx_dropped_inc"]
    pub fn dev_core_stats_rx_dropped_inc(dev: *mut net_device);
    // --- subsystem: irq_work (9 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_shs___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn drain_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_rmnet_shs_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    pub fn queue_work_on(cpu: i32, wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_rmnet_shs_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (2 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (6 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_shs__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_shs__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_shs_get_page"]
    pub fn get_page(page: *mut page);
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_shs_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_shs_vm_flags_set"]
    pub fn vm_flags_set(vma: *mut vm_area_struct, flags: u64);
    // --- subsystem: net (16 symbols) ---
    pub fn consume_skb(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_shs_netdev_notifier_info_to_dev"]
    pub fn netdev_notifier_info_to_dev(info: *const netdev_notifier_info) -> *mut net_device;
    #[link_name = "__kabi_wrap_rmnet_shs_netdev_priv"]
    pub fn netdev_priv(dev: *const net_device) -> *mut core::ffi::c_void;
    pub fn netif_receive_skb(skb: *mut sk_buff) -> i32;
    pub fn netif_rx(skb: *mut sk_buff) -> i32;
    pub fn register_netdevice_notifier(nb: *mut notifier_block) -> i32;
    pub fn skb_copy_bits(skb: *const sk_buff, offset: i32, to: *mut core::ffi::c_void, len: i32) -> i32;
    pub fn skb_dequeue_tail(list: *mut sk_buff_head) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_rmnet_shs_skb_end_pointer"]
    pub fn skb_end_pointer(skb: *const sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_rmnet_shs_skb_frag_address"]
    pub fn skb_frag_address(frag: *const skb_frag) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_shs_skb_frag_size"]
    pub fn skb_frag_size(frag: *const skb_frag) -> u32;
    #[link_name = "__kabi_wrap_rmnet_shs_skb_get_hash"]
    pub fn skb_get_hash(skb: *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_rmnet_shs_skb_header_pointer"]
    pub fn skb_header_pointer(skb: *const sk_buff, offset: i32, len: i32, buffer: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_shs_skb_headlen"]
    pub fn skb_headlen(skb: *const sk_buff) -> u32;
    #[link_name = "__kabi_wrap_rmnet_shs_skb_queue_len"]
    pub fn skb_queue_len(list_: *const sk_buff_head) -> u32;
    pub fn unregister_netdevice_notifier(nb: *mut notifier_block) -> i32;
    // --- subsystem: other (115 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_shs_DATARMNET7fcf8c178f"]
    pub fn DATARMNET7fcf8c178f() -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_DATARMNETed3cac41ac"]
    pub fn DATARMNETed3cac41ac() -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_shs_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn __compiletime_assert_1076();
    pub fn __compiletime_assert_1077();
    pub fn __compiletime_assert_1078();
    pub fn __compiletime_assert_1079();
    pub fn __compiletime_assert_1081();
    pub fn __compiletime_assert_1082();
    pub fn __compiletime_assert_1083();
    pub fn __compiletime_assert_1084();
    pub fn __compiletime_assert_1085();
    pub fn __compiletime_assert_1143();
    pub fn __compiletime_assert_1147();
    pub fn __compiletime_assert_1148();
    pub fn __compiletime_assert_1149();
    pub fn __compiletime_assert_1151();
    #[link_name = "__kabi_wrap_rmnet_shs___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_rmnet_shs___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    pub fn __pm_relax(ws: *mut wakeup_source);
    pub fn __pm_stay_awake(ws: *mut wakeup_source);
    pub fn __skb_gso_segment(skb: *mut sk_buff, features: u64, tx_path: bool, max_segs: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_rmnet_shs_alloc_cpumask_var"]
    pub fn alloc_cpumask_var(mask: *mut [cpumask; 1], flags: u32) -> bool;
    #[link_name = "__kabi_wrap_rmnet_shs_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_rmnet_shs_cpu_active"]
    pub fn cpu_active(cpu: u32) -> bool;
    pub fn cpufreq_cpu_get(cpu: u32) -> *mut cpufreq_policy;
    #[link_name = "__kabi_wrap_rmnet_shs_cpumask_set_cpu"]
    pub fn cpumask_set_cpu(cpu: u32, dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_rmnet_shs_cpumask_test_cpu"]
    pub fn cpumask_test_cpu(cpu: i32, cpumask: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_rmnet_shs_cpumask_weight"]
    pub fn cpumask_weight(srcp: *const cpumask) -> u32;
    pub fn cpus_read_lock();
    pub fn cpus_read_unlock();
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    #[link_name = "__kabi_wrap_rmnet_shs_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    #[link_name = "__kabi_wrap_rmnet_shs_free_cpumask_var"]
    pub fn free_cpumask_var(mask: *mut cpumask);
    pub fn free_pages(addr: u64, order: u32);
    pub fn free_percpu(__pdata: *mut core::ffi::c_void);
    pub fn freq_qos_add_request(qos: *mut freq_constraints, req: *mut freq_qos_request, r#type: u32, value: i32) -> i32;
    pub fn freq_qos_remove_request(req: *mut freq_qos_request) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_freq_qos_request_active"]
    pub fn freq_qos_request_active(req: *mut freq_qos_request) -> i32;
    pub fn freq_qos_update_request(req: *mut freq_qos_request, new_value: i32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_rmnet_shs_genl_info_net"]
    pub fn genl_info_net(info: *const genl_info) -> *mut net;
    pub fn genl_register_family(family: *mut genl_family) -> i32;
    pub fn genl_unregister_family(family: *const genl_family) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_genlmsg_end"]
    pub fn genlmsg_end(skb: *mut sk_buff, hdr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_shs_genlmsg_multicast"]
    pub fn genlmsg_multicast(family: *const genl_family, skb: *mut sk_buff, portid: u32, group: u32, flags: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_genlmsg_new"]
    pub fn genlmsg_new(payload: u64, flags: u32) -> *mut sk_buff;
    pub fn genlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, family: *const genl_family, flags: i32, cmd: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_shs_genlmsg_unicast"]
    pub fn genlmsg_unicast(net: *mut net, skb: *mut sk_buff, portid: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_get_current"]
    pub fn get_current() -> *mut task_struct;
    pub fn get_zeroed_page_noprof(gfp_mask: u32) -> u64;
    #[link_name = "__kabi_wrap_rmnet_shs_gid_valid"]
    pub fn gid_valid(gid: kgid_t) -> bool;
    #[link_name = "__kabi_wrap_rmnet_shs_hash_32"]
    pub fn hash_32(val: u32, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_shs_hash_64_generic"]
    pub fn hash_64_generic(val: u64, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_shs_hash_del_rcu"]
    pub fn hash_del_rcu(node: *mut hlist_node);
    #[link_name = "__kabi_wrap_rmnet_shs_hlist_add_head"]
    pub fn hlist_add_head(n: *mut hlist_node, h: *mut hlist_head);
    #[link_name = "__kabi_wrap_rmnet_shs_hlist_add_head_rcu"]
    pub fn hlist_add_head_rcu(n: *mut hlist_node, h: *mut hlist_head);
    #[link_name = "__kabi_wrap_rmnet_shs_hweight_long"]
    pub fn hweight_long(w: u64) -> u64;
    #[link_name = "__kabi_wrap_rmnet_shs_ip_is_fragment"]
    pub fn ip_is_fragment(iph: *const iphdr) -> bool;
    #[link_name = "__kabi_wrap_rmnet_shs_ipv6_addr_equal"]
    pub fn ipv6_addr_equal(a1: *const in6_addr, a2: *const in6_addr) -> bool;
    pub fn ipv6_skip_exthdr(arg0: *const sk_buff, start: i32, nexthdrp: *mut u8, frag_offp: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_kasan_check_write"]
    pub fn kasan_check_write(p: *const core::ffi::c_void, size: u32) -> bool;
    #[link_name = "__kabi_wrap_rmnet_shs_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_shs_list_add_rcu"]
    pub fn list_add_rcu(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_shs_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_shs_list_del_rcu"]
    pub fn list_del_rcu(entry: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_shs_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_list_move"]
    pub fn list_move(list: *mut list_head, head: *mut list_head);
    pub fn list_sort(r#priv: *mut core::ffi::c_void, head: *mut list_head, cmp: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const list_head, *const list_head) -> i32>);
    #[link_name = "__kabi_wrap_rmnet_shs_local_bh_disable"]
    pub fn local_bh_disable();
    #[link_name = "__kabi_wrap_rmnet_shs_local_bh_enable"]
    pub fn local_bh_enable();
    #[link_name = "__kabi_wrap_rmnet_shs_make_kgid"]
    pub fn make_kgid(from: *mut user_namespace, gid: u32) -> kgid_t;
    #[link_name = "__kabi_wrap_rmnet_shs_make_kuid"]
    pub fn make_kuid(from: *mut user_namespace, uid: u32) -> kuid_t;
    #[link_name = "__kabi_wrap_rmnet_shs_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_rmnet_shs_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn nla_memcpy(dest: *mut core::ffi::c_void, src: *const nlattr, count: i32) -> i32;
    pub fn nla_put(skb: *mut sk_buff, attrtype: i32, attrlen: i32, data: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_nla_put_u32"]
    pub fn nla_put_u32(skb: *mut sk_buff, attrtype: i32, value: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_ns_to_ktime"]
    pub fn ns_to_ktime(ns: u64) -> i64;
    pub fn pcpu_alloc_noprof(size: u64, align: u64, reserved: bool, gfp: u32) -> *mut core::ffi::c_void;
    pub fn proc_create(name: *const u8, mode: u16, parent: *mut proc_dir_entry, proc_ops: *const proc_ops) -> *mut proc_dir_entry;
    pub fn proc_mkdir(arg0: *const u8, arg1: *mut proc_dir_entry) -> *mut proc_dir_entry;
    pub fn proc_set_user(arg0: *mut proc_dir_entry, arg1: kuid_t, arg2: kgid_t);
    #[link_name = "__kabi_wrap_rmnet_shs_refcount_dec"]
    pub fn refcount_dec(r: *mut refcount_struct);
    #[link_name = "__kabi_wrap_rmnet_shs_refcount_inc"]
    pub fn refcount_inc(r: *mut refcount_struct);
    #[link_name = "__kabi_wrap_rmnet_shs_refcount_read"]
    pub fn refcount_read(r: *const refcount_struct) -> u32;
    #[link_name = "__kabi_wrap_rmnet_shs_refcount_set"]
    pub fn refcount_set(r: *mut refcount_struct, n: i32);
    pub fn register_oom_notifier(nb: *mut notifier_block) -> i32;
    pub fn remove_proc_entry(arg0: *const u8, arg1: *mut proc_dir_entry);
    pub fn rmnet_get_port(real_dev: *mut net_device) -> *mut rmnet_port;
    pub fn rmnet_is_real_dev_registered(real_dev: *const net_device) -> i32;
    pub fn rmnet_map_dl_ind_deregister(port: *mut rmnet_port, dl_ind: *mut rmnet_map_dl_ind) -> i32;
    pub fn rmnet_map_dl_ind_register(port: *mut rmnet_port, dl_ind: *mut rmnet_map_dl_ind) -> i32;
    pub fn rmnet_map_pb_ind_deregister(port: *mut rmnet_port, pb_ind: *mut rmnet_map_pb_ind) -> i32;
    pub fn rmnet_map_pb_ind_register(port: *mut rmnet_port, pb_ind: *mut rmnet_map_pb_ind) -> i32;
    pub fn rmnet_module_hook_is_set(hook: i32) -> bool;
    pub fn rmnet_module_hook_perf_ingress(__ret_code: *mut i32, skb: *mut sk_buff) -> i32;
    pub fn rmnet_module_hook_perf_set_thresh(hash: u32, thresh: u32) -> i32;
    pub fn rmnet_module_hook_register(info: *const rmnet_module_hook_register_info, hook_count: i32);
    pub fn rmnet_module_hook_unregister_no_sync(info: *const rmnet_module_hook_register_info, hook_count: i32);
    pub fn rmnet_rx_handler(pskb: *mut *mut sk_buff) -> u32;
    #[link_name = "__kabi_wrap_rmnet_shs_rps_input_queue_head_incr"]
    pub fn rps_input_queue_head_incr(sd: *mut softnet_data);
    pub fn rtnl_lock();
    pub fn rtnl_unlock();
    #[link_name = "__kabi_wrap_rmnet_shs_uid_valid"]
    pub fn uid_valid(uid: kuid_t) -> bool;
    pub fn unregister_oom_notifier(nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_virt_to_phys"]
    pub fn virt_to_phys(x: *const core::ffi::c_void) -> u64;
    pub fn wakeup_source_register(dev: *mut device, name: *const u8) -> *mut wakeup_source;
    pub fn wakeup_source_unregister(ws: *mut wakeup_source);
    pub fn walt_get_cpus_in_state1(cpus: *mut cpumask) -> i32;
    pub fn walt_get_cpus_taken() -> cpumask;
    pub fn walt_get_halted_cpus() -> cpumask;
    // --- subsystem: qcom_ipc (2 symbols) ---
    pub fn qmi_rmnet_ps_ind_deregister(port: *mut core::ffi::c_void, ps_ind: *mut qmi_rmnet_ps_ind) -> i32;
    pub fn qmi_rmnet_ps_ind_register(port: *mut core::ffi::c_void, ps_ind: *mut qmi_rmnet_ps_ind) -> i32;
    // --- subsystem: string (4 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    // --- subsystem: sync (9 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_shs_atomic_long_dec"]
    pub fn atomic_long_dec(v: *mut atomic64_t);
    #[link_name = "__kabi_wrap_rmnet_shs_atomic_long_inc"]
    pub fn atomic_long_inc(v: *mut atomic64_t);
    #[link_name = "__kabi_wrap_rmnet_shs_atomic_long_read"]
    pub fn atomic_long_read(v: *const atomic64_t) -> i64;
    #[link_name = "__kabi_wrap_rmnet_shs_rcu_read_lock"]
    pub fn rcu_read_lock();
    #[link_name = "__kabi_wrap_rmnet_shs_rcu_read_lock_held"]
    pub fn rcu_read_lock_held() -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_rcu_read_unlock"]
    pub fn rcu_read_unlock();
    #[link_name = "__kabi_wrap_rmnet_shs_spin_is_locked"]
    pub fn spin_is_locked(lock: *mut spinlock) -> i32;
    #[link_name = "__kabi_wrap_rmnet_shs_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_rmnet_shs_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    // --- subsystem: time (11 symbols) ---
    pub fn hrtimer_active(timer: *const hrtimer) -> bool;
    pub fn hrtimer_cancel(timer: *mut hrtimer) -> i32;
    pub fn hrtimer_cb_get_time(timer: *const hrtimer) -> i64;
    pub fn hrtimer_forward(timer: *mut hrtimer, now: i64, interval: i64) -> u64;
    pub fn hrtimer_setup(timer: *mut hrtimer, function: Option<unsafe extern "C" fn(*mut hrtimer) -> u32>, clock_id: i32, mode: u32);
    #[link_name = "__kabi_wrap_rmnet_shs_hrtimer_start"]
    pub fn hrtimer_start(timer: *mut hrtimer, tim: i64, mode: u32);
    #[link_name = "__kabi_wrap_rmnet_shs_ktime_get_boottime_ts64"]
    pub fn ktime_get_boottime_ts64(ts: *mut timespec64);
    pub fn ktime_get_real_ts64(tv: *mut timespec64);
    #[link_name = "__kabi_wrap_rmnet_shs_ktime_ms_delta"]
    pub fn ktime_ms_delta(later: i64, earlier: i64) -> i64;
    #[link_name = "__kabi_wrap_rmnet_shs_ktime_set"]
    pub fn ktime_set(secs: i64, nsecs: u64) -> i64;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_rmnet_shs_rmnet_shs_main_1(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    // --- external kernel globals ---
    pub static mut __cpu_online_mask: cpumask;
    pub static mut __cpu_possible_mask: cpumask;
    pub static mut __per_cpu_offset: [u64; 32];
    pub static mut __this_module: module;
    pub static mut init_net: net;
    pub static mut init_user_ns: user_namespace;
    pub static param_array_ops: kernel_param_ops;
    pub static param_ops_charp: kernel_param_ops;
    pub static param_ops_int: kernel_param_ops;
    pub static param_ops_uint: kernel_param_ops;
    pub static param_ops_ullong: kernel_param_ops;
    pub static param_ops_ulong: kernel_param_ops;
    pub static mut softnet_data: softnet_data;
}
