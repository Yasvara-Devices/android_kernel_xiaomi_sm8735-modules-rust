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

// Kernel ABI Surface Summary (64 total, 21 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 14 symbols
//   [irq_work  ] 3 symbols
//   [log       ] 3 symbols
//   [mm        ] 3 symbols
//   [net       ] 8 symbols
//   [other     ] 17 symbols
//   [string    ] 2 symbols
//   [sync      ] 13 symbols
//   [uaccess   ] 1 symbols

extern "C" {
    // --- subsystem: driver (14 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn dev_set_name(dev: *mut device, name: *const u8, ...) -> i32;
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    // --- subsystem: irq_work (3 symbols) ---
    #[link_name = "__kabi_wrap_audio_pkt_dlkm___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    // --- subsystem: log (3 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    // --- subsystem: net (8 symbols) ---
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    pub fn skb_dequeue(list: *mut sk_buff_head) -> *mut sk_buff;
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_skb_put_data"]
    pub fn skb_put_data(skb: *mut sk_buff, data: *const core::ffi::c_void, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_skb_queue_empty"]
    pub fn skb_queue_empty(list: *const sk_buff_head) -> i32;
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_skb_queue_head_init"]
    pub fn skb_queue_head_init(list: *mut sk_buff_head);
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_skb_queue_len"]
    pub fn skb_queue_len(list_: *const sk_buff_head) -> u32;
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_skb_queue_purge"]
    pub fn skb_queue_purge(list: *mut sk_buff_head);
    pub fn skb_queue_tail(list: *mut sk_buff_head, newsk: *mut sk_buff);
    // --- subsystem: other (17 symbols) ---
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __gpr_driver_register(drv: *mut gpr_driver, owner: *mut module) -> i32;
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    pub fn gpr_driver_unregister(drv: *mut gpr_driver);
    pub fn gpr_send_pkt(adev: *mut gpr_device, pkt: *mut gpr_pkt) -> i32;
    pub fn ipc_log_context_create(max_num_pages: i32, modname: *const u8, feature_version: u32) -> *mut core::ffi::c_void;
    pub fn ipc_log_context_destroy(ctxt: *mut core::ffi::c_void) -> i32;
    pub fn ipc_log_string(ilctxt: *mut core::ffi::c_void, fmt: *const u8, ...) -> i32;
    pub fn msm_audio_get_phy_addr(fd: i32, paddr: *mut u64, pa_len: *mut u64) -> i32;
    pub fn msm_audio_ion_crash_handler();
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_poll_wait"]
    pub fn poll_wait(filp: *mut file, wait_address: *mut wait_queue_head, p: *mut poll_table_struct);
    pub fn schedule();
    pub fn spf_core_apm_close_all();
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    // --- subsystem: string (2 symbols) ---
    pub fn memdup_user(arg0: *const core::ffi::c_void, arg1: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    // --- subsystem: sync (13 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_audio_pkt_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_lock_interruptible(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: uaccess (1 symbols) ---
    #[link_name = "__kabi_wrap_audio_pkt_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static param_ops_int: kernel_param_ops;
    pub static mut system_unbound_wq: *mut workqueue_struct;
}
