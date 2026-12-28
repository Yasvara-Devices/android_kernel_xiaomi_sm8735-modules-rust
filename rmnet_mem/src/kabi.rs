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

// Kernel ABI Surface Summary (46 total, 25 static-inline wrappers in kabi_glue.c, 1 asm helpers):
//   [irq_work  ] 7 symbols
//   [log       ] 1 symbols
//   [mm        ] 3 symbols
//   [net       ] 1 symbols
//   [other     ] 26 symbols
//   [sync      ] 3 symbols
//   [time      ] 5 symbols

extern "C" {
    // --- subsystem: irq_work (7 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_mem___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_delayed_work(dwork: *mut delayed_work) -> bool;
    pub fn cancel_delayed_work_sync(dwork: *mut delayed_work) -> bool;
    pub fn destroy_workqueue(wq: *mut workqueue_struct);
    pub fn drain_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_rmnet_mem_queue_delayed_work"]
    pub fn queue_delayed_work(wq: *mut workqueue_struct, dwork: *mut delayed_work, delay: u64) -> bool;
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_mem__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_mem_put_page"]
    pub fn put_page(page: *mut page);
    // --- subsystem: net (1 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_mem___dev_alloc_pages_noprof"]
    pub fn __dev_alloc_pages_noprof(gfp_mask: u32, order: u32) -> *mut page;
    // --- subsystem: other (26 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_mem_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn __compiletime_assert_774();
    pub fn delayed_work_timer_fn(t: *mut timer_list);
    pub fn genl_register_family(family: *mut genl_family) -> i32;
    pub fn genl_unregister_family(family: *const genl_family) -> i32;
    #[link_name = "__kabi_wrap_rmnet_mem_genlmsg_end"]
    pub fn genlmsg_end(skb: *mut sk_buff, hdr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_mem_genlmsg_new"]
    pub fn genlmsg_new(payload: u64, flags: u32) -> *mut sk_buff;
    pub fn genlmsg_put(skb: *mut sk_buff, portid: u32, seq: u32, family: *const genl_family, flags: i32, cmd: u8) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_rmnet_mem_genlmsg_reply"]
    pub fn genlmsg_reply(skb: *mut sk_buff, info: *mut genl_info) -> i32;
    #[link_name = "__kabi_wrap_rmnet_mem_list_add_rcu"]
    pub fn list_add_rcu(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_mem_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_mem_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_rmnet_mem_list_rotate_left"]
    pub fn list_rotate_left(head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_mem_local_bh_disable"]
    pub fn local_bh_disable();
    #[link_name = "__kabi_wrap_rmnet_mem_local_bh_enable"]
    pub fn local_bh_enable();
    #[link_name = "__kabi_wrap_rmnet_mem_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_rmnet_mem_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_rmnet_mem_nla_get_u32"]
    pub fn nla_get_u32(nla: *const nlattr) -> u32;
    pub fn nla_memcpy(dest: *mut core::ffi::c_void, src: *const nlattr, count: i32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_mem_nla_put_u32"]
    pub fn nla_put_u32(skb: *mut sk_buff, attrtype: i32, value: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_mem_ns_to_ktime"]
    pub fn ns_to_ktime(ns: u64) -> i64;
    #[link_name = "__kabi_wrap_rmnet_mem_page_ref_count"]
    pub fn page_ref_count(page: *const page) -> i32;
    #[link_name = "__kabi_wrap_rmnet_mem_page_ref_inc"]
    pub fn page_ref_inc(page: *mut page);
    pub fn raw_notifier_call_chain(nh: *mut raw_notifier_head, val: u64, v: *mut core::ffi::c_void) -> i32;
    pub fn raw_notifier_chain_register(nh: *mut raw_notifier_head, nb: *mut notifier_block) -> i32;
    pub fn raw_notifier_chain_unregister(nh: *mut raw_notifier_head, nb: *mut notifier_block) -> i32;
    // --- subsystem: sync (3 symbols) ---
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_rmnet_mem_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_rmnet_mem_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: time (5 symbols) ---
    pub fn hrtimer_active(timer: *const hrtimer) -> bool;
    pub fn hrtimer_cancel(timer: *mut hrtimer) -> i32;
    pub fn hrtimer_setup(timer: *mut hrtimer, function: Option<unsafe extern "C" fn(*mut hrtimer) -> u32>, clock_id: i32, mode: u32);
    #[link_name = "__kabi_wrap_rmnet_mem_hrtimer_start"]
    pub fn hrtimer_start(timer: *mut hrtimer, tim: i64, mode: u32);
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_rmnet_mem_rmnet_mem_main_1();
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static param_array_ops: kernel_param_ops;
    pub static param_ops_charp: kernel_param_ops;
    pub static param_ops_int: kernel_param_ops;
    pub static param_ops_uint: kernel_param_ops;
}
