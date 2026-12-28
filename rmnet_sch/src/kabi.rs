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

// Kernel ABI Surface Summary (11 total, 8 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [log       ] 1 symbols
//   [mm        ] 1 symbols
//   [other     ] 9 symbols

extern "C" {
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (1 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_sch_kfree_skb_list"]
    pub fn kfree_skb_list(segs: *mut sk_buff);
    // --- subsystem: other (9 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_sch___qdisc_dequeue_head"]
    pub fn __qdisc_dequeue_head(qh: *mut qdisc_skb_head) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_rmnet_sch___qdisc_enqueue_tail"]
    pub fn __qdisc_enqueue_tail(skb: *mut sk_buff, qh: *mut qdisc_skb_head);
    #[link_name = "__kabi_wrap_rmnet_sch_qdisc_dev"]
    pub fn qdisc_dev(qdisc: *const Qdisc) -> *mut net_device;
    #[link_name = "__kabi_wrap_rmnet_sch_qdisc_drop"]
    pub fn qdisc_drop(skb: *mut sk_buff, sch: *mut Qdisc, to_free: *mut *mut sk_buff) -> i32;
    #[link_name = "__kabi_wrap_rmnet_sch_qdisc_pkt_len"]
    pub fn qdisc_pkt_len(skb: *const sk_buff) -> u32;
    #[link_name = "__kabi_wrap_rmnet_sch_qdisc_update_stats_at_dequeue"]
    pub fn qdisc_update_stats_at_dequeue(sch: *mut Qdisc, skb: *mut sk_buff);
    #[link_name = "__kabi_wrap_rmnet_sch_qdisc_update_stats_at_enqueue"]
    pub fn qdisc_update_stats_at_enqueue(sch: *mut Qdisc, pkt_len: u32);
    pub fn register_qdisc(qops: *mut Qdisc_ops) -> i32;
    pub fn unregister_qdisc(qops: *mut Qdisc_ops);
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static param_array_ops: kernel_param_ops;
    pub static param_ops_charp: kernel_param_ops;
}
