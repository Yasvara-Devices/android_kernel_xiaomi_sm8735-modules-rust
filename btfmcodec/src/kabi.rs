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

// Kernel ABI Surface Summary (82 total, 37 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 11 symbols
//   [irq_work  ] 6 symbols
//   [log       ] 1 symbols
//   [mm        ] 3 symbols
//   [net       ] 8 symbols
//   [other     ] 35 symbols
//   [string    ] 5 symbols
//   [sync      ] 12 symbols
//   [uaccess   ] 1 symbols

extern "C" {
    // --- subsystem: driver (11 symbols) ---
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    #[link_name = "__kabi_wrap_btfmcodec_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn dev_set_name(dev: *mut device, name: *const u8, ...) -> i32;
    pub fn device_add(dev: *mut device) -> i32;
    pub fn device_create_file(device: *mut device, entry: *const device_attribute) -> i32;
    pub fn device_initialize(dev: *mut device);
    pub fn device_remove_file(dev: *mut device, attr: *const device_attribute);
    pub fn put_device(dev: *mut device);
    // --- subsystem: irq_work (6 symbols) ---
    #[link_name = "__kabi_wrap_btfmcodec___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    pub fn flush_work(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_btfmcodec_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_btfmcodec_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_btfmcodec__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_btfmcodec_kfree_skb"]
    pub fn kfree_skb(skb: *mut sk_buff);
    // --- subsystem: net (8 symbols) ---
    #[link_name = "__kabi_wrap_btfmcodec_alloc_skb"]
    pub fn alloc_skb(size: u32, priority: u32) -> *mut sk_buff;
    pub fn skb_dequeue(list: *mut sk_buff_head) -> *mut sk_buff;
    pub fn skb_pull(skb: *mut sk_buff, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_btfmcodec_skb_put_data"]
    pub fn skb_put_data(skb: *mut sk_buff, data: *const core::ffi::c_void, len: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_btfmcodec_skb_queue_empty"]
    pub fn skb_queue_empty(list: *const sk_buff_head) -> i32;
    #[link_name = "__kabi_wrap_btfmcodec_skb_queue_head_init"]
    pub fn skb_queue_head_init(list: *mut sk_buff_head);
    #[link_name = "__kabi_wrap_btfmcodec_skb_queue_purge"]
    pub fn skb_queue_purge(list: *mut sk_buff_head);
    pub fn skb_queue_tail(list: *mut sk_buff_head, newsk: *mut sk_buff);
    // --- subsystem: other (35 symbols) ---
    #[link_name = "__kabi_wrap_btfmcodec_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_btfmcodec_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_btfmcodec_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_btfmcodec_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_btfmcodec_get_current"]
    pub fn get_current() -> *mut task_struct;
    pub fn idr_alloc(arg0: *mut idr, ptr: *mut core::ffi::c_void, start: i32, end: i32, arg4: u32) -> i32;
    pub fn idr_remove(arg0: *mut idr, id: u64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_btfmcodec_kstrtol"]
    pub fn kstrtol(s: *const u8, base: u32, res: *mut i64) -> i32;
    #[link_name = "__kabi_wrap_btfmcodec_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_btfmcodec_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_btfmcodec_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_btfmcodec_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_btfmcodec_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_btfmcodec_params_channels"]
    pub fn params_channels(p: *const snd_pcm_hw_params) -> u32;
    #[link_name = "__kabi_wrap_btfmcodec_params_rate"]
    pub fn params_rate(p: *const snd_pcm_hw_params) -> u32;
    #[link_name = "__kabi_wrap_btfmcodec_params_width"]
    pub fn params_width(p: *const snd_pcm_hw_params) -> i32;
    #[link_name = "__kabi_wrap_btfmcodec_poll_wait"]
    pub fn poll_wait(filp: *mut file, wait_address: *mut wait_queue_head, p: *mut poll_table_struct);
    pub fn qcom_register_ssr_notifier(name: *const u8, nb: *mut notifier_block) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_btfmcodec_refcount_dec"]
    pub fn refcount_dec(r: *mut refcount_struct);
    #[link_name = "__kabi_wrap_btfmcodec_refcount_inc"]
    pub fn refcount_inc(r: *mut refcount_struct);
    #[link_name = "__kabi_wrap_btfmcodec_refcount_read"]
    pub fn refcount_read(r: *const refcount_struct) -> u32;
    #[link_name = "__kabi_wrap_btfmcodec_refcount_set"]
    pub fn refcount_set(r: *mut refcount_struct, n: i32);
    pub fn schedule();
    pub fn schedule_timeout(timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_btfmcodec_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn snd_soc_component_add_controls(component: *mut snd_soc_component, controls: *const snd_kcontrol_new, num_controls: u32) -> i32;
    #[link_name = "__kabi_wrap_btfmcodec_snd_soc_component_get_drvdata"]
    pub fn snd_soc_component_get_drvdata(c: *mut snd_soc_component) -> *mut core::ffi::c_void;
    pub fn snd_soc_dai_get_symmetric_rate(dai: *mut snd_soc_dai) -> u32;
    pub fn snd_soc_register_component(dev: *mut device, component_driver: *const snd_soc_component_driver, dai_drv: *mut snd_soc_dai_driver, num_dai: i32) -> i32;
    pub fn snd_soc_unregister_component_by_driver(dev: *mut device, component_driver: *const snd_soc_component_driver);
    #[link_name = "__kabi_wrap_btfmcodec_task_pid_nr"]
    pub fn task_pid_nr(tsk: *mut task_struct) -> i32;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    // --- subsystem: string (5 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memdup_user(arg0: *const core::ffi::c_void, arg1: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    // --- subsystem: sync (12 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_btfmcodec___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_lock_interruptible(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_btfmcodec_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_btfmcodec_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: uaccess (1 symbols) ---
    #[link_name = "__kabi_wrap_btfmcodec_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
