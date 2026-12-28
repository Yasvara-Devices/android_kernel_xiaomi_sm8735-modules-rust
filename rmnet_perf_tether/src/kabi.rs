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

// Kernel ABI Surface Summary (39 total, 24 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 2 symbols
//   [log       ] 1 symbols
//   [mm        ] 2 symbols
//   [net       ] 6 symbols
//   [other     ] 21 symbols
//   [string    ] 4 symbols
//   [sync      ] 3 symbols

extern "C" {
    // --- subsystem: driver (2 symbols) ---
    pub fn dev_get_by_name(net: *mut net, name: *const u8) -> *mut net_device;
    #[link_name = "__kabi_wrap_rmnet_perf_tether_dev_put"]
    pub fn dev_put(dev: *mut net_device);
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_perf_tether__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: net (6 symbols) ---
    pub fn __dev_get_by_index(net: *mut net, ifindex: i32) -> *mut net_device;
    #[link_name = "__kabi_wrap_rmnet_perf_tether_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_rmnet_perf_tether_netdev_notifier_info_to_dev"]
    pub fn netdev_notifier_info_to_dev(info: *const netdev_notifier_info) -> *mut net_device;
    pub fn register_netdevice_notifier(nb: *mut notifier_block) -> i32;
    pub fn skb_put(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    pub fn unregister_netdevice_notifier(nb: *mut notifier_block) -> i32;
    // --- subsystem: other (21 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_perf_tether_INIT_HLIST_NODE"]
    pub fn INIT_HLIST_NODE(h: *mut hlist_node);
    #[link_name = "__kabi_wrap_rmnet_perf_tether_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn __compiletime_assert_1155();
    #[link_name = "__kabi_wrap_rmnet_perf_tether___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_rmnet_perf_tether___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_tether___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_tether_hash_32"]
    pub fn hash_32(val: u32, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_perf_tether_hash_64_generic"]
    pub fn hash_64_generic(val: u64, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_perf_tether_hash_del"]
    pub fn hash_del(node: *mut hlist_node);
    #[link_name = "__kabi_wrap_rmnet_perf_tether_hlist_add_head"]
    pub fn hlist_add_head(n: *mut hlist_node, h: *mut hlist_head);
    #[link_name = "__kabi_wrap_rmnet_perf_tether_ip_hdr"]
    pub fn ip_hdr(skb: *const sk_buff) -> *mut iphdr;
    #[link_name = "__kabi_wrap_rmnet_perf_tether_ipv6_hdr"]
    pub fn ipv6_hdr(skb: *const sk_buff) -> *mut ipv6hdr;
    #[link_name = "__kabi_wrap_rmnet_perf_tether_jhash2"]
    pub fn jhash2(k: *const u32, length: u32, initval: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_perf_tether_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_perf_tether_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_perf_tether_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_tether_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn rmnet_module_hook_register(info: *const rmnet_module_hook_register_info, hook_count: i32);
    #[link_name = "__kabi_wrap_rmnet_perf_tether_rmnet_module_hook_unregister"]
    pub fn rmnet_module_hook_unregister(info: *const rmnet_module_hook_register_info, hook_count: i32);
    pub fn rmnet_qmap_send(skb: *mut sk_buff, ch: u8, flush: bool) -> i32;
    #[link_name = "__kabi_wrap_rmnet_perf_tether_tcp_hdr"]
    pub fn tcp_hdr(skb: *const sk_buff) -> *mut tcphdr;
    // --- subsystem: string (4 symbols) ---
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    // --- subsystem: sync (3 symbols) ---
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_rmnet_perf_tether_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_rmnet_perf_tether_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut init_net: net;
    pub static param_array_ops: kernel_param_ops;
    pub static param_ops_charp: kernel_param_ops;
    pub static param_ops_uint: kernel_param_ops;
}
