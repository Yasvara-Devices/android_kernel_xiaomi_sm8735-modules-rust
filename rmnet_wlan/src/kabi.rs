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

// Kernel ABI Surface Summary (151 total, 79 static-inline wrappers in kabi_glue.c, 2 asm helpers):
//   [driver    ] 5 symbols
//   [irq_work  ] 4 symbols
//   [log       ] 1 symbols
//   [mm        ] 5 symbols
//   [net       ] 21 symbols
//   [other     ] 103 symbols
//   [string    ] 3 symbols
//   [sync      ] 8 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (5 symbols) ---
    pub fn dev_get_by_name(net: *mut net, name: *const u8) -> *mut net_device;
    pub fn dev_get_by_name_rcu(net: *mut net, name: *const u8) -> *mut net_device;
    #[link_name = "__kabi_wrap_rmnet_wlan_dev_hold"]
    pub fn dev_hold(dev: *mut net_device);
    #[link_name = "__kabi_wrap_rmnet_wlan_dev_put"]
    pub fn dev_put(dev: *mut net_device);
    #[link_name = "__kabi_wrap_rmnet_wlan_dev_queue_xmit"]
    pub fn dev_queue_xmit(skb: *mut sk_buff) -> i32;
    // --- subsystem: irq_work (4 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_wlan___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    #[link_name = "__kabi_wrap_rmnet_wlan_schedule_delayed_work"]
    pub fn schedule_delayed_work(dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_rmnet_wlan_to_delayed_work"]
    pub fn to_delayed_work(work: *mut work_struct) -> *mut delayed_work;
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (5 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_wlan__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_wlan__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_wlan_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    pub fn kvfree_call_rcu(head: *mut kvfree_rcu_head, ptr: *mut core::ffi::c_void);
    // --- subsystem: net (21 symbols) ---
    pub fn __netif_rx(skb: *mut sk_buff) -> i32;
    pub fn __pskb_pull_tail(skb: *mut sk_buff, delta: i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_wlan_netdev_notifier_info_to_dev"]
    pub fn netdev_notifier_info_to_dev(info: *const netdev_notifier_info) -> *mut net_device;
    pub fn netdev_rx_handler_register(dev: *mut net_device, rx_handler: Option<unsafe extern "C" fn(*mut *mut sk_buff) -> u32>, rx_handler_data: *mut core::ffi::c_void) -> i32;
    pub fn netdev_rx_handler_unregister(dev: *mut net_device);
    pub fn netif_receive_skb(skb: *mut sk_buff) -> i32;
    pub fn pskb_expand_head(skb: *mut sk_buff, nhead: i32, ntail: i32, gfp_mask: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_pskb_may_pull"]
    pub fn pskb_may_pull(skb: *mut sk_buff, len: u32) -> bool;
    pub fn register_netdevice_notifier(nb: *mut notifier_block) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_skb_clone_writable"]
    pub fn skb_clone_writable(skb: *const sk_buff, len: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_skb_cloned"]
    pub fn skb_cloned(skb: *const sk_buff) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_skb_dst_set"]
    pub fn skb_dst_set(skb: *mut sk_buff, dst: *mut dst_entry);
    #[link_name = "__kabi_wrap_rmnet_wlan_skb_end_pointer"]
    pub fn skb_end_pointer(skb: *const sk_buff) -> *mut u8;
    #[link_name = "__kabi_wrap_rmnet_wlan_skb_header_pointer"]
    pub fn skb_header_pointer(skb: *const sk_buff, offset: i32, len: i32, buffer: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_wlan_skb_headlen"]
    pub fn skb_headlen(skb: *const sk_buff) -> u32;
    #[link_name = "__kabi_wrap_rmnet_wlan_skb_is_nonlinear"]
    pub fn skb_is_nonlinear(skb: *const sk_buff) -> bool;
    #[link_name = "__kabi_wrap_rmnet_wlan_skb_network_offset"]
    pub fn skb_network_offset(skb: *const sk_buff) -> i32;
    pub fn skb_put(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_wlan_skb_reset_network_header"]
    pub fn skb_reset_network_header(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_wlan_skb_tailroom"]
    pub fn skb_tailroom(skb: *const sk_buff) -> i32;
    pub fn unregister_netdevice_notifier(nb: *mut notifier_block) -> i32;
    // --- subsystem: other (103 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_wlan_INIT_HLIST_NODE"]
    pub fn INIT_HLIST_NODE(h: *mut hlist_node);
    #[link_name = "__kabi_wrap_rmnet_wlan_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_rmnet_wlan_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn __compiletime_assert_1149();
    pub fn __compiletime_assert_1150();
    pub fn __compiletime_assert_1152();
    pub fn __compiletime_assert_1154();
    pub fn __compiletime_assert_1155();
    pub fn __compiletime_assert_1156();
    pub fn __compiletime_assert_1157();
    pub fn __compiletime_assert_1159();
    pub fn __compiletime_assert_1161();
    pub fn __compiletime_assert_1162();
    pub fn __compiletime_assert_1164();
    pub fn __compiletime_assert_1166();
    pub fn __compiletime_assert_1167();
    pub fn __compiletime_assert_1168();
    pub fn __compiletime_assert_1169();
    pub fn __compiletime_assert_1170();
    pub fn __compiletime_assert_1171();
    pub fn __compiletime_assert_1172();
    pub fn __compiletime_assert_1177();
    pub fn __compiletime_assert_1179();
    pub fn __compiletime_assert_1181();
    pub fn __compiletime_assert_968();
    pub fn __compiletime_assert_970();
    pub fn __compiletime_assert_972();
    pub fn __compiletime_assert_974();
    pub fn __compiletime_assert_976();
    pub fn __compiletime_assert_989();
    pub fn __compiletime_assert_991();
    pub fn __compiletime_assert_993();
    pub fn __compiletime_assert_995();
    pub fn __compiletime_assert_997();
    pub fn __compiletime_assert_999();
    #[link_name = "__kabi_wrap_rmnet_wlan___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_rmnet_wlan___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_wlan___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_csum_add"]
    pub fn csum_add(csum: u32, addend: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_wlan_csum_fold"]
    pub fn csum_fold(csum: u32) -> u16;
    #[link_name = "__kabi_wrap_rmnet_wlan_csum_replace2"]
    pub fn csum_replace2(sum: *mut u16, old: u16, new: u16);
    #[link_name = "__kabi_wrap_rmnet_wlan_csum_replace4"]
    pub fn csum_replace4(sum: *mut u16, from: u32, to: u32);
    #[link_name = "__kabi_wrap_rmnet_wlan_csum_sub"]
    pub fn csum_sub(csum: u32, addend: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_wlan_csum_unfold"]
    pub fn csum_unfold(n: u16) -> u32;
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    pub fn do_trace_netlink_extack(msg: *const u8);
    #[link_name = "__kabi_wrap_rmnet_wlan_dst_neigh_lookup"]
    pub fn dst_neigh_lookup(dst: *const dst_entry, daddr: *const core::ffi::c_void) -> *mut neighbour;
    #[link_name = "__kabi_wrap_rmnet_wlan_dst_output"]
    pub fn dst_output(net: *mut net, sk: *mut sock, skb: *mut sk_buff) -> i32;
    pub fn dst_release(dst: *mut dst_entry);
    #[link_name = "__kabi_wrap_rmnet_wlan_flowi4_to_flowi"]
    pub fn flowi4_to_flowi(fl4: *mut flowi4) -> *mut flowi;
    #[link_name = "__kabi_wrap_rmnet_wlan_flowi6_to_flowi"]
    pub fn flowi6_to_flowi(fl6: *mut flowi6) -> *mut flowi;
    #[link_name = "__kabi_wrap_rmnet_wlan_genl_info_net"]
    pub fn genl_info_net(info: *const genl_info) -> *mut net;
    pub fn genl_register_family(family: *mut genl_family) -> i32;
    pub fn genl_unregister_family(family: *const genl_family) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_genlmsg_end"]
    pub fn genlmsg_end(skb: *mut sk_buff, hdr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_wlan_genlmsg_new"]
    pub fn genlmsg_new(payload: u64, flags: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_rmnet_wlan_genlmsg_put_reply"]
    pub fn genlmsg_put_reply(skb: *mut sk_buff, info: *mut genl_info, family: *const genl_family, flags: i32, cmd: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_wlan_genlmsg_reply"]
    pub fn genlmsg_reply(skb: *mut sk_buff, info: *mut genl_info) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_hash_32"]
    pub fn hash_32(val: u32, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_wlan_hash_64_generic"]
    pub fn hash_64_generic(val: u64, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_wlan_hash_del_rcu"]
    pub fn hash_del_rcu(node: *mut hlist_node);
    #[link_name = "__kabi_wrap_rmnet_wlan_hlist_add_head_rcu"]
    pub fn hlist_add_head_rcu(n: *mut hlist_node, h: *mut hlist_head);
    pub fn in4_pton(src: *const u8, srclen: i32, dst: *mut u8, delim: i32, end: *mut *const u8) -> i32;
    pub fn in6_pton(src: *const u8, srclen: i32, dst: *mut u8, delim: i32, end: *mut *const u8) -> i32;
    pub fn ip6_dst_lookup_flow(net: *mut net, sk: *const sock, fl6: *mut flowi6, final_dst: *const in6_addr) -> *mut dst_entry;
    #[link_name = "__kabi_wrap_rmnet_wlan_ip_hdr"]
    pub fn ip_hdr(skb: *const sk_buff) -> *mut iphdr;
    #[link_name = "__kabi_wrap_rmnet_wlan_ip_is_fragment"]
    pub fn ip_is_fragment(iph: *const iphdr) -> bool;
    #[link_name = "__kabi_wrap_rmnet_wlan_ip_route_output_key"]
    pub fn ip_route_output_key(net: *mut net, flp: *mut flowi4) -> *mut rtable;
    #[link_name = "__kabi_wrap_rmnet_wlan_ip_rt_put"]
    pub fn ip_rt_put(rt: *mut rtable);
    #[link_name = "__kabi_wrap_rmnet_wlan_ipv6_addr_cmp"]
    pub fn ipv6_addr_cmp(a1: *const in6_addr, a2: *const in6_addr) -> i32;
    pub fn ipv6_ext_hdr(nexthdr: u8) -> bool;
    #[link_name = "__kabi_wrap_rmnet_wlan_ipv6_hdr"]
    pub fn ipv6_hdr(skb: *const sk_buff) -> *mut ipv6hdr;
    #[link_name = "__kabi_wrap_rmnet_wlan_ipv6_masked_addr_cmp"]
    pub fn ipv6_masked_addr_cmp(a1: *const in6_addr, m: *const in6_addr, a2: *const in6_addr) -> bool;
    pub fn ipv6_skip_exthdr(arg0: *const sk_buff, start: i32, nexthdrp: *mut u8, frag_offp: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_kasan_check_write"]
    pub fn kasan_check_write(p: *const core::ffi::c_void, size: u32) -> bool;
    #[link_name = "__kabi_wrap_rmnet_wlan_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_wlan_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_wlan_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    pub fn lockdep_is_held(arg0: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_rmnet_wlan_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_rmnet_wlan_neigh_release"]
    pub fn neigh_release(neigh: *mut neighbour);
    pub fn neigh_resolve_output(neigh: *mut neighbour, skb: *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_nf_ct_set"]
    pub fn nf_ct_set(skb: *mut sk_buff, ct: *mut nf_conn, info: u32);
    #[link_name = "__kabi_wrap_rmnet_wlan_nla_data"]
    pub fn nla_data(nla: *const nlattr) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_wlan_nla_get_be16"]
    pub fn nla_get_be16(nla: *const nlattr) -> u16;
    #[link_name = "__kabi_wrap_rmnet_wlan_nla_get_u8"]
    pub fn nla_get_u8(nla: *const nlattr) -> u8;
    #[link_name = "__kabi_wrap_rmnet_wlan_nla_len"]
    pub fn nla_len(nla: *const nlattr) -> u16;
    #[link_name = "__kabi_wrap_rmnet_wlan_nla_nest_cancel"]
    pub fn nla_nest_cancel(skb: *mut sk_buff, start: *mut nlattr);
    #[link_name = "__kabi_wrap_rmnet_wlan_nla_nest_end"]
    pub fn nla_nest_end(skb: *mut sk_buff, start: *mut nlattr) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_nla_nest_start"]
    pub fn nla_nest_start(skb: *mut sk_buff, attrtype: i32) -> *mut nlattr;
    #[link_name = "__kabi_wrap_rmnet_wlan_nla_next"]
    pub fn nla_next(nla: *const nlattr, remaining: *mut i32) -> *mut nlattr;
    #[link_name = "__kabi_wrap_rmnet_wlan_nla_ok"]
    pub fn nla_ok(nla: *const nlattr, remaining: i32) -> i32;
    pub fn nla_put(skb: *mut sk_buff, attrtype: i32, attrlen: i32, data: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_nla_total_size"]
    pub fn nla_total_size(payload: i32) -> i32;
    pub fn rmnet_module_hook_register(info: *const rmnet_module_hook_register_info, hook_count: i32);
    #[link_name = "__kabi_wrap_rmnet_wlan_rmnet_module_hook_unregister"]
    pub fn rmnet_module_hook_unregister(info: *const rmnet_module_hook_register_info, hook_count: i32);
    pub fn synchronize_rcu();
    #[link_name = "__kabi_wrap_rmnet_wlan_udp_hdr"]
    pub fn udp_hdr(skb: *const sk_buff) -> *mut udphdr;
    pub fn xfrm_lookup(net: *mut net, dst_orig: *mut dst_entry, fl: *const flowi, sk: *const sock, flags: i32) -> *mut dst_entry;
    // --- subsystem: string (3 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strnchr(arg0: *const u8, arg1: u64, arg2: i32) -> *mut u8;
    // --- subsystem: sync (8 symbols) ---
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_rmnet_wlan_rcu_read_lock"]
    pub fn rcu_read_lock();
    #[link_name = "__kabi_wrap_rmnet_wlan_rcu_read_lock_held"]
    pub fn rcu_read_lock_held() -> i32;
    #[link_name = "__kabi_wrap_rmnet_wlan_rcu_read_unlock"]
    pub fn rcu_read_unlock();
    #[link_name = "__kabi_wrap_rmnet_wlan_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_rmnet_wlan_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: time (1 symbols) ---
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_rmnet_wlan_rmnet_wlan_main_1(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_rmnet_wlan_rmnet_wlan_main_2(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut init_net: net;
    pub static mut jiffies: u64;
    pub static param_array_ops: kernel_param_ops;
    pub static param_ops_charp: kernel_param_ops;
    pub static param_ops_ullong: kernel_param_ops;
}
