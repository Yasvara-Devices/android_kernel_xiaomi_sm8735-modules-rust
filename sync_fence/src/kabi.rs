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

// Kernel ABI Surface Summary (64 total, 28 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 8 symbols
//   [log       ] 1 symbols
//   [mm        ] 14 symbols
//   [other     ] 22 symbols
//   [string    ] 2 symbols
//   [sync      ] 15 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (8 symbols) ---
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_alloc() -> *mut cdev;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (14 symbols) ---
    #[link_name = "__kabi_wrap_sync_fence__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_sync_fence__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn dma_fence_array_create(num_fences: i32, fences: *mut *mut dma_fence, context: u64, seqno: u32) -> *mut dma_fence_array;
    pub fn dma_fence_context_alloc(num: u32) -> u64;
    pub fn dma_fence_enable_signaling(fence: *mut dma_fence);
    #[link_name = "__kabi_wrap_sync_fence_dma_fence_get"]
    pub fn dma_fence_get(fence: *mut dma_fence) -> *mut dma_fence;
    pub fn dma_fence_get_status(fence: *mut dma_fence) -> i32;
    pub fn dma_fence_init(fence: *mut dma_fence, ops: *const dma_fence_ops, lock: *mut spinlock, context: u64, seqno: u64);
    #[link_name = "__kabi_wrap_sync_fence_dma_fence_is_signaled"]
    pub fn dma_fence_is_signaled(fence: *mut dma_fence) -> bool;
    #[link_name = "__kabi_wrap_sync_fence_dma_fence_put"]
    pub fn dma_fence_put(fence: *mut dma_fence);
    #[link_name = "__kabi_wrap_sync_fence_dma_fence_set_error"]
    pub fn dma_fence_set_error(fence: *mut dma_fence, error: i32);
    pub fn dma_fence_signal(fence: *mut dma_fence);
    #[link_name = "__kabi_wrap_sync_fence_dma_fence_spinlock"]
    pub fn dma_fence_spinlock(fence: *mut dma_fence) -> *mut spinlock;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: other (22 symbols) ---
    #[link_name = "__kabi_wrap_sync_fence_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn __compiletime_assert_465();
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_sync_fence_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_sync_fence_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn fd_install(fd: u32, file: *mut file);
    pub fn fput(arg0: *mut file);
    #[link_name = "__kabi_wrap_sync_fence_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_sync_fence_get_current"]
    pub fn get_current() -> *mut task_struct;
    pub fn get_unused_fd_flags(flags: u32) -> i32;
    #[link_name = "__kabi_wrap_sync_fence_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_sync_fence_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_sync_fence_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_sync_fence_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_sync_fence_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn put_unused_fd(fd: u32);
    pub fn schedule_timeout(timeout: i64) -> i64;
    #[link_name = "__kabi_wrap_sync_fence_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn sync_file_create(fence: *mut dma_fence) -> *mut sync_file;
    pub fn sync_file_get_fence(fd: i32) -> *mut dma_fence;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    // --- subsystem: string (2 symbols) ---
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    // --- subsystem: sync (15 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_sync_fence___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_sync_fence_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_sync_fence_atomic_dec_and_test"]
    pub fn atomic_dec_and_test(v: *mut atomic_t) -> bool;
    #[link_name = "__kabi_wrap_sync_fence_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_sync_fence_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_sync_fence_spin_lock"]
    pub fn spin_lock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_sync_fence_spin_unlock"]
    pub fn spin_unlock(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_sync_fence_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_sync_fence_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_sync_fence_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
