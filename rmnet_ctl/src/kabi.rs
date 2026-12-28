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

// Kernel ABI Surface Summary (44 total, 16 static-inline wrappers in kabi_glue.c, 2 asm helpers):
//   [driver    ] 3 symbols
//   [log       ] 1 symbols
//   [mm        ] 3 symbols
//   [net       ] 2 symbols
//   [other     ] 25 symbols
//   [string    ] 2 symbols
//   [sync      ] 8 symbols

extern "C" {
    // --- subsystem: driver (3 symbols) ---
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_u8(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u8);
    pub fn debugfs_remove(dentry: *mut dentry);
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_ctl__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_rmnet_ctl_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    // --- subsystem: net (2 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_ctl_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_rmnet_ctl_skb_put_data"]
    pub fn skb_put_data(skb: *mut sk_buff, data: *const core::ffi::c_void, len: u32) -> *mut core::ffi::c_void;
    // --- subsystem: other (25 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_ctl_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn __compiletime_assert_594();
    pub fn __compiletime_assert_595();
    pub fn __compiletime_assert_597();
    pub fn __compiletime_assert_599();
    pub fn __compiletime_assert_601();
    pub fn __compiletime_assert_602();
    pub fn __compiletime_assert_603();
    pub fn __compiletime_assert_606();
    pub fn __compiletime_assert_607();
    pub fn __compiletime_assert_610();
    pub fn __compiletime_assert_612();
    pub fn __compiletime_assert_617();
    pub fn __compiletime_assert_620();
    #[link_name = "__kabi_wrap_rmnet_ctl___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    pub fn ipa_register_ipa_ready_cb(ipa_ready_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, user_data: *mut core::ffi::c_void) -> i32;
    pub fn ipa_register_rmnet_ctl_cb(ipa_rmnet_ctl_ready_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, user_data1: *mut core::ffi::c_void, ipa_rmnet_ctl_stop_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, user_data2: *mut core::ffi::c_void, ipa_rmnet_ctl_rx_notify_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)>, user_data3: *mut core::ffi::c_void) -> i32;
    pub fn ipa_rmnet_ctl_xmit(skb: *mut sk_buff) -> i32;
    pub fn ipa_unregister_rmnet_ctl_cb() -> i32;
    pub fn ipc_log_context_create(max_num_pages: i32, modname: *const u8, feature_version: u32) -> *mut core::ffi::c_void;
    pub fn ipc_log_context_destroy(ctxt: *mut core::ffi::c_void) -> i32;
    pub fn ipc_log_string(ilctxt: *mut core::ffi::c_void, fmt: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_rmnet_ctl_kasan_check_write"]
    pub fn kasan_check_write(p: *const core::ffi::c_void, size: u32) -> bool;
    #[link_name = "__kabi_wrap_rmnet_ctl_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn synchronize_rcu();
    // --- subsystem: string (2 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (8 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_ctl_rcu_read_lock"]
    pub fn rcu_read_lock();
    #[link_name = "__kabi_wrap_rmnet_ctl_rcu_read_lock_held"]
    pub fn rcu_read_lock_held() -> i32;
    #[link_name = "__kabi_wrap_rmnet_ctl_rcu_read_unlock"]
    pub fn rcu_read_unlock();
    #[link_name = "__kabi_wrap_rmnet_ctl_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_rmnet_ctl_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_rmnet_ctl_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_rmnet_ctl_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_rmnet_ctl_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_rmnet_ctl_rmnet_ctl_client_1(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    pub fn __kabi_asm_rmnet_ctl_rmnet_ctl_client_2(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
}
