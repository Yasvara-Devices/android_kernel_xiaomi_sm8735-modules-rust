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

// Kernel ABI Surface Summary (104 total, 41 static-inline wrappers in kabi_glue.c, 5 asm helpers):
//   [driver    ] 2 symbols
//   [irq_work  ] 4 symbols
//   [log       ] 2 symbols
//   [mm        ] 4 symbols
//   [net       ] 9 symbols
//   [other     ] 67 symbols
//   [string    ] 4 symbols
//   [sync      ] 5 symbols
//   [time      ] 7 symbols

extern "C" {
    // --- subsystem: driver (2 symbols) ---
    pub fn dev_get_by_index(net: *mut net, ifindex: i32) -> *mut net_device;
    #[link_name = "__kabi_wrap_rmnet_aps_dev_put"]
    pub fn dev_put(dev: *mut net_device);
    // --- subsystem: irq_work (4 symbols) ---
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_rmnet_aps_schedule_delayed_work"]
    pub fn schedule_delayed_work(dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_rmnet_aps_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (2 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn seq_printf(m: *mut seq_file, fmt: *const u8, ...);
    // --- subsystem: mm (4 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_aps__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_aps_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    pub fn kvfree_call_rcu(head: *mut kvfree_rcu_head, ptr: *mut core::ffi::c_void);
    // --- subsystem: net (9 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_aps___skb_header_pointer"]
    pub fn __skb_header_pointer(skb: *const sk_buff, offset: i32, len: i32, data: *const core::ffi::c_void, hlen: i32, buffer: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_aps_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_rmnet_aps_netdev_notifier_info_to_dev"]
    pub fn netdev_notifier_info_to_dev(info: *const netdev_notifier_info) -> *mut net_device;
    #[link_name = "__kabi_wrap_rmnet_aps_netdev_priv"]
    pub fn netdev_priv(dev: *const net_device) -> *mut core::ffi::c_void;
    pub fn register_netdevice_notifier(nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_rmnet_aps_skb_headlen"]
    pub fn skb_headlen(skb: *const sk_buff) -> u32;
    #[link_name = "__kabi_wrap_rmnet_aps_skb_hwtstamps"]
    pub fn skb_hwtstamps(skb: *mut sk_buff) -> *mut skb_shared_hwtstamps;
    pub fn skb_put(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    pub fn unregister_netdevice_notifier(nb: *mut notifier_block) -> i32;
    // --- subsystem: other (67 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_aps_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn __compiletime_assert_1000();
    pub fn __compiletime_assert_1001();
    pub fn __compiletime_assert_971();
    pub fn __compiletime_assert_972();
    pub fn __compiletime_assert_974();
    pub fn __compiletime_assert_975();
    pub fn __compiletime_assert_976();
    pub fn __compiletime_assert_978();
    pub fn __compiletime_assert_979();
    pub fn __compiletime_assert_980();
    pub fn __compiletime_assert_981();
    pub fn __compiletime_assert_982();
    pub fn __compiletime_assert_984();
    pub fn __compiletime_assert_985();
    pub fn __compiletime_assert_987();
    pub fn __compiletime_assert_988();
    pub fn __compiletime_assert_989();
    pub fn __compiletime_assert_990();
    pub fn __compiletime_assert_992();
    pub fn __compiletime_assert_993();
    pub fn __compiletime_assert_994();
    pub fn __compiletime_assert_996();
    pub fn __compiletime_assert_997();
    pub fn __compiletime_assert_998();
    #[link_name = "__kabi_wrap_rmnet_aps___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_rmnet_aps___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    #[link_name = "__kabi_wrap_rmnet_aps_genl_info_net"]
    pub fn genl_info_net(info: *const genl_info) -> *mut net;
    pub fn genl_register_family(family: *mut genl_family) -> i32;
    pub fn genl_unregister_family(family: *const genl_family) -> i32;
    #[link_name = "__kabi_wrap_rmnet_aps_genlmsg_end"]
    pub fn genlmsg_end(skb: *mut sk_buff, hdr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_aps_genlmsg_new"]
    pub fn genlmsg_new(payload: u64, flags: u32) -> *mut sk_buff;
    pub fn genlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, family: *const genl_family, flags: i32, cmd: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_aps_genlmsg_unicast"]
    pub fn genlmsg_unicast(net: *mut net, skb: *mut sk_buff, portid: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_aps_ip6_flowinfo"]
    pub fn ip6_flowinfo(hdr: *const ipv6hdr) -> u32;
    #[link_name = "__kabi_wrap_rmnet_aps_ip6_flowlabel"]
    pub fn ip6_flowlabel(hdr: *const ipv6hdr) -> u32;
    #[link_name = "__kabi_wrap_rmnet_aps_ip6_tclass"]
    pub fn ip6_tclass(flowinfo: u32) -> u8;
    #[link_name = "__kabi_wrap_rmnet_aps_ip_is_fragment"]
    pub fn ip_is_fragment(iph: *const iphdr) -> bool;
    pub fn ipv6_skip_exthdr(arg0: *const sk_buff, start: i32, nexthdrp: *mut u8, frag_offp: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_rmnet_aps_kasan_check_write"]
    pub fn kasan_check_write(p: *const core::ffi::c_void, size: u32) -> bool;
    pub fn kstrtouint(s: *const u8, base: u32, res: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_aps_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_aps_list_add_rcu"]
    pub fn list_add_rcu(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_aps_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_aps_list_del_rcu"]
    pub fn list_del_rcu(entry: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_aps_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_rmnet_aps_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    pub fn list_sort(r#priv: *mut core::ffi::c_void, head: *mut list_head, cmp: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const list_head, *const list_head) -> i32>);
    #[link_name = "__kabi_wrap_rmnet_aps_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_rmnet_aps_ms_to_ktime"]
    pub fn ms_to_ktime(ms: u64) -> i64;
    pub fn nla_memcpy(dest: *mut core::ffi::c_void, src: *const nlattr, count: i32) -> i32;
    pub fn nla_put(skb: *mut sk_buff, attrtype: i32, attrlen: i32, data: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_rmnet_aps_nla_total_size"]
    pub fn nla_total_size(payload: i32) -> i32;
    pub fn param_get_uint(buffer: *mut u8, kp: *const kernel_param) -> i32;
    pub fn param_set_uint(val: *const u8, kp: *const kernel_param) -> i32;
    pub fn proc_create_single_data(name: *const u8, mode: u16, parent: *mut proc_dir_entry, show: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void) -> *mut proc_dir_entry;
    pub fn proc_mkdir(arg0: *const u8, arg1: *mut proc_dir_entry) -> *mut proc_dir_entry;
    pub fn proc_remove(arg0: *mut proc_dir_entry);
    #[link_name = "__kabi_wrap_rmnet_aps_rmnet_frag_data_ptr"]
    pub fn rmnet_frag_data_ptr(frag_desc: *mut rmnet_frag_descriptor) -> *mut core::ffi::c_void;
    pub fn rmnet_frag_header_ptr(frag_desc: *mut rmnet_frag_descriptor, off: u32, len: u32, buf: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn rmnet_frag_ipv6_skip_exthdr(frag_desc: *mut rmnet_frag_descriptor, start: i32, nexthdrp: *mut u8, frag_offp: *mut u16, frag_hdrp: *mut bool) -> i32;
    pub fn rmnet_module_hook_register(info: *const rmnet_module_hook_register_info, hook_count: i32);
    #[link_name = "__kabi_wrap_rmnet_aps_rmnet_module_hook_unregister"]
    pub fn rmnet_module_hook_unregister(info: *const rmnet_module_hook_register_info, hook_count: i32);
    pub fn rmnet_module_hook_unregister_no_sync(info: *const rmnet_module_hook_register_info, hook_count: i32);
    pub fn rmnet_qmap_next_txid() -> i32;
    pub fn rmnet_qmap_send(skb: *mut sk_buff, ch: u8, flush: bool) -> i32;
    // --- subsystem: string (4 symbols) ---
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    // --- subsystem: sync (5 symbols) ---
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_rmnet_aps_rcu_read_lock_held"]
    pub fn rcu_read_lock_held() -> i32;
    #[link_name = "__kabi_wrap_rmnet_aps_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_rmnet_aps_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    // --- subsystem: time (7 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_aps_ktime_divns"]
    pub fn ktime_divns(kt: i64, div: i64) -> i64;
    #[link_name = "__kabi_wrap_rmnet_aps_ktime_get_boottime"]
    pub fn ktime_get_boottime() -> i64;
    #[link_name = "__kabi_wrap_rmnet_aps_ktime_get_coarse_boottime"]
    pub fn ktime_get_coarse_boottime() -> i64;
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    pub fn timer_delete(timer: *mut timer_list) -> i32;
    pub fn timer_delete_sync(timer: *mut timer_list) -> i32;
    #[link_name = "__kabi_wrap_rmnet_aps_timer_pending"]
    pub fn timer_pending(timer: *const timer_list) -> i32;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_rmnet_aps_rmnet_aps_main_1(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_rmnet_aps_rmnet_aps_main_2();
    pub fn __kabi_asm_rmnet_aps_rmnet_aps_main_3(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_rmnet_aps_rmnet_aps_main_4(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_rmnet_aps_rmnet_aps_main_5(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut init_net: net;
    pub static mut jiffies: u64;
    pub static param_array_ops: kernel_param_ops;
    pub static param_ops_charp: kernel_param_ops;
}
