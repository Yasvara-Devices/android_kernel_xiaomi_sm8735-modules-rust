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

// Kernel ABI Surface Summary (42 total, 9 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 2 symbols
//   [log       ] 1 symbols
//   [mm        ] 3 symbols
//   [other     ] 22 symbols
//   [string    ] 4 symbols
//   [sync      ] 8 symbols
//   [time      ] 2 symbols

extern "C" {
    // --- subsystem: driver (2 symbols) ---
    #[link_name = "__kabi_wrap_ipclite_test_sysfs_create_file"]
    pub fn sysfs_create_file(kobj: *mut kobject, attr: *const attribute) -> i32;
    #[link_name = "__kabi_wrap_ipclite_test_sysfs_remove_file"]
    pub fn sysfs_remove_file(kobj: *mut kobject, attr: *const attribute);
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_ipclite_test__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_ipclite_test__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: other (22 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_ipclite_test___ffs"]
    pub fn __ffs(word: u64) -> u32;
    pub fn get_global_partition_info(global_ipcmem: *mut global_region_info) -> i32;
    #[link_name = "__kabi_wrap_ipclite_test_hweight_long"]
    pub fn hweight_long(w: u64) -> u64;
    pub fn ipclite_global_atomic_dec(addr: *mut atomic_t) -> i32;
    pub fn ipclite_global_atomic_inc(addr: *mut atomic_t) -> i32;
    pub fn ipclite_global_test_and_clear_bit(nr: u32, addr: *mut atomic_t) -> u32;
    pub fn ipclite_global_test_and_set_bit(nr: u32, addr: *mut atomic_t) -> u32;
    pub fn ipclite_hw_mutex_acquire() -> i32;
    pub fn ipclite_hw_mutex_release() -> i32;
    pub fn ipclite_register_test_client(cb_func_ptr: Option<unsafe extern "C" fn(u32, i64, *mut core::ffi::c_void) -> i32>, r#priv: *mut core::ffi::c_void) -> i32;
    pub fn ipclite_test_msg_send(proc_id: i32, data: u64) -> i32;
    pub fn kobject_create_and_add(name: *const u8, parent: *mut kobject) -> *mut kobject;
    pub fn kobject_put(kobj: *mut kobject);
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    pub fn kthread_create_on_node(threadfn: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, data: *mut core::ffi::c_void, node: i32, namefmt: *mut u8, ...) -> *mut task_struct;
    pub fn kthread_should_stop() -> bool;
    pub fn kthread_stop(k: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_ipclite_test_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_ipclite_test_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn schedule();
    pub fn schedule_timeout(timeout: i64) -> i64;
    // --- subsystem: string (4 symbols) ---
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (8 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn complete(arg0: *mut completion);
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    pub fn wait_for_completion(arg0: *mut completion);
    pub fn wake_up_process(tsk: *mut task_struct) -> i32;
    // --- subsystem: time (2 symbols) ---
    pub fn msleep_interruptible(msecs: u32) -> u64;
    #[link_name = "__kabi_wrap_ipclite_test_udelay"]
    pub fn udelay(usec: u64);
    // --- external kernel globals ---
    pub static mut kernel_kobj: *mut kobject;
}
