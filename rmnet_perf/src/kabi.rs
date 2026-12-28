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

// Kernel ABI Surface Summary (96 total, 51 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 3 symbols
//   [irq_work  ] 4 symbols
//   [log       ] 1 symbols
//   [mm        ] 2 symbols
//   [net       ] 5 symbols
//   [other     ] 71 symbols
//   [string    ] 2 symbols
//   [sync      ] 7 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (3 symbols) ---
    pub fn dev_get_by_name(net: *mut net, name: *const u8) -> *mut net_device;
    #[link_name = "__kabi_wrap_rmnet_perf_dev_net"]
    pub fn dev_net(dev: *const net_device) -> *mut net;
    #[link_name = "__kabi_wrap_rmnet_perf_dev_put"]
    pub fn dev_put(dev: *mut net_device);
    // --- subsystem: irq_work (4 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_perf___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    #[link_name = "__kabi_wrap_rmnet_perf_schedule_delayed_work"]
    pub fn schedule_delayed_work(dwork: *mut delayed_work, delay: u64) -> bool;
    #[link_name = "__kabi_wrap_rmnet_perf_to_delayed_work"]
    pub fn to_delayed_work(work: *mut work_struct) -> *mut delayed_work;
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_perf__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: net (5 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_perf_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_rmnet_perf_skb_header_pointer"]
    pub fn skb_header_pointer(skb: *const sk_buff, offset: i32, len: i32, buffer: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_perf_skb_linearize"]
    pub fn skb_linearize(skb: *mut sk_buff) -> i32;
    pub fn skb_put(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_perf_skb_transport_header_was_set"]
    pub fn skb_transport_header_was_set(skb: *const sk_buff) -> bool;
    // --- subsystem: other (71 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_perf_INIT_HLIST_NODE"]
    pub fn INIT_HLIST_NODE(h: *mut hlist_node);
    #[link_name = "__kabi_wrap_rmnet_perf_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_rmnet_perf_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn __compiletime_assert_1151();
    pub fn __compiletime_assert_1152();
    pub fn __compiletime_assert_1153();
    pub fn __compiletime_assert_1154();
    pub fn __compiletime_assert_1155();
    pub fn __compiletime_assert_1157();
    pub fn __compiletime_assert_1159();
    pub fn __compiletime_assert_1160();
    pub fn __compiletime_assert_1161();
    pub fn __compiletime_assert_1162();
    pub fn __compiletime_assert_1163();
    pub fn __compiletime_assert_1164();
    pub fn __compiletime_assert_1165();
    pub fn __compiletime_assert_1166();
    pub fn __compiletime_assert_1167();
    pub fn __compiletime_assert_1169();
    pub fn __compiletime_assert_1171();
    pub fn __compiletime_assert_1172();
    pub fn __compiletime_assert_971();
    pub fn __compiletime_assert_973();
    #[link_name = "__kabi_wrap_rmnet_perf___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_rmnet_perf___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_perf___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    pub fn __inet6_lookup_established(net: *const net, saddr: *const in6_addr, sport: u16, daddr: *const in6_addr, hnum: u16, dif: i32, sdif: i32) -> *mut sock;
    pub fn __udp4_lib_lookup(net: *const net, saddr: u32, sport: u16, daddr: u32, dport: u16, dif: i32, sdif: i32, skb: *mut sk_buff) -> *mut sock;
    pub fn __udp6_lib_lookup(net: *const net, saddr: *const in6_addr, sport: u16, daddr: *const in6_addr, dport: u16, dif: i32, sdif: i32, skb: *mut sk_buff) -> *mut sock;
    #[link_name = "__kabi_wrap_rmnet_perf_before"]
    pub fn before(seq1: u32, seq2: u32) -> bool;
    pub fn call_rcu(head: *mut callback_head, func: Option<unsafe extern "C" fn(*mut callback_head)>);
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    pub fn genl_register_family(family: *mut genl_family) -> i32;
    pub fn genl_unregister_family(family: *const genl_family) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_genlmsg_end"]
    pub fn genlmsg_end(skb: *mut sk_buff, hdr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_perf_genlmsg_multicast"]
    pub fn genlmsg_multicast(family: *const genl_family, skb: *mut sk_buff, portid: u32, group: u32, flags: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_genlmsg_new"]
    pub fn genlmsg_new(payload: u64, flags: u32) -> *mut sk_buff;
    pub fn genlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, family: *const genl_family, flags: i32, cmd: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_perf_genlmsg_reply"]
    pub fn genlmsg_reply(skb: *mut sk_buff, info: *mut genl_info) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_hash_32"]
    pub fn hash_32(val: u32, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_perf_hash_64_generic"]
    pub fn hash_64_generic(val: u64, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_perf_hash_del_rcu"]
    pub fn hash_del_rcu(node: *mut hlist_node);
    #[link_name = "__kabi_wrap_rmnet_perf_hlist_add_head_rcu"]
    pub fn hlist_add_head_rcu(n: *mut hlist_node, h: *mut hlist_head);
    #[link_name = "__kabi_wrap_rmnet_perf_inet6_iif"]
    pub fn inet6_iif(skb: *const sk_buff) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_inet_csk_schedule_ack"]
    pub fn inet_csk_schedule_ack(sk: *mut sock);
    #[link_name = "__kabi_wrap_rmnet_perf_inet_iif"]
    pub fn inet_iif(skb: *const sk_buff) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_inet_lookup_established"]
    pub fn inet_lookup_established(net: *mut net, saddr: u32, sport: u16, daddr: u32, dport: u16, dif: i32) -> *mut sock;
    #[link_name = "__kabi_wrap_rmnet_perf_ip_hdr"]
    pub fn ip_hdr(skb: *const sk_buff) -> *mut iphdr;
    #[link_name = "__kabi_wrap_rmnet_perf_ip_is_fragment"]
    pub fn ip_is_fragment(iph: *const iphdr) -> bool;
    #[link_name = "__kabi_wrap_rmnet_perf_ipv6_addr_cmp"]
    pub fn ipv6_addr_cmp(a1: *const in6_addr, a2: *const in6_addr) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_ipv6_hdr"]
    pub fn ipv6_hdr(skb: *const sk_buff) -> *mut ipv6hdr;
    pub fn ipv6_skip_exthdr(arg0: *const sk_buff, start: i32, nexthdrp: *mut u8, frag_offp: *mut u16) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_rmnet_perf_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn nla_memcpy(dest: *mut core::ffi::c_void, src: *const nlattr, count: i32) -> i32;
    pub fn nla_put(skb: *mut sk_buff, attrtype: i32, attrlen: i32, data: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_nlmsg_free"]
    pub fn nlmsg_free(skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_perf_refcount_inc_not_zero"]
    pub fn refcount_inc_not_zero(r: *mut refcount_struct) -> bool;
    pub fn rmnet_module_hook_register(info: *const rmnet_module_hook_register_info, hook_count: i32);
    #[link_name = "__kabi_wrap_rmnet_perf_rmnet_module_hook_unregister"]
    pub fn rmnet_module_hook_unregister(info: *const rmnet_module_hook_register_info, hook_count: i32);
    pub fn rmnet_qmap_send(skb: *mut sk_buff, ch: u8, flush: bool) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_sk_fullsock"]
    pub fn sk_fullsock(sk: *const sock) -> bool;
    #[link_name = "__kabi_wrap_rmnet_perf_sk_unhashed"]
    pub fn sk_unhashed(sk: *const sock) -> bool;
    #[link_name = "__kabi_wrap_rmnet_perf_sock_flag"]
    pub fn sock_flag(sk: *const sock, flag: u32) -> bool;
    pub fn sock_gen_put(sk: *mut sock);
    #[link_name = "__kabi_wrap_rmnet_perf_sock_put"]
    pub fn sock_put(sk: *mut sock);
    #[link_name = "__kabi_wrap_rmnet_perf_tcp_hdr"]
    pub fn tcp_hdr(skb: *const sk_buff) -> *mut tcphdr;
    #[link_name = "__kabi_wrap_rmnet_perf_udp_hdr"]
    pub fn udp_hdr(skb: *const sk_buff) -> *mut udphdr;
    // --- subsystem: string (2 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (7 symbols) ---
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_rmnet_perf_rcu_read_lock"]
    pub fn rcu_read_lock();
    #[link_name = "__kabi_wrap_rmnet_perf_rcu_read_unlock"]
    pub fn rcu_read_unlock();
    #[link_name = "__kabi_wrap_rmnet_perf_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_rmnet_perf_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_rmnet_perf_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_rmnet_perf_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: time (1 symbols) ---
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut init_net: net;
    pub static mut jiffies: u64;
    pub static param_array_ops: kernel_param_ops;
    pub static param_ops_bool: kernel_param_ops;
    pub static param_ops_charp: kernel_param_ops;
    pub static param_ops_uint: kernel_param_ops;
    pub static param_ops_ullong: kernel_param_ops;
}
