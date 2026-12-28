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

// Kernel ABI Surface Summary (73 total, 35 static-inline wrappers in kabi_glue.c, 1 asm helpers):
//   [driver    ] 2 symbols
//   [log       ] 2 symbols
//   [mm        ] 2 symbols
//   [other     ] 46 symbols
//   [string    ] 9 symbols
//   [sync      ] 8 symbols
//   [time      ] 2 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (2 symbols) ---
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    // --- subsystem: log (2 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_cameramsger__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: other (46 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn __compiletime_assert_666();
    pub fn __compiletime_assert_697();
    pub fn __compiletime_assert_698();
    pub fn __compiletime_assert_699();
    pub fn __compiletime_assert_701();
    pub fn __compiletime_assert_703();
    pub fn __compiletime_assert_705();
    pub fn __compiletime_assert_707();
    pub fn __compiletime_assert_709();
    pub fn __compiletime_assert_711();
    pub fn __compiletime_assert_713();
    #[link_name = "__kabi_wrap_cameramsger___preempt_count_add"]
    pub fn __preempt_count_add(val: i32);
    #[link_name = "__kabi_wrap_cameramsger___preempt_count_dec_and_test"]
    pub fn __preempt_count_dec_and_test() -> bool;
    #[link_name = "__kabi_wrap_cameramsger_cpu_active"]
    pub fn cpu_active(cpu: u32) -> bool;
    #[link_name = "__kabi_wrap_cameramsger_cpumask_andnot"]
    pub fn cpumask_andnot(dstp: *mut cpumask, src1p: *const cpumask, src2p: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_cameramsger_cpumask_clear"]
    pub fn cpumask_clear(dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_cameramsger_cpumask_copy"]
    pub fn cpumask_copy(dstp: *mut cpumask, srcp: *const cpumask);
    #[link_name = "__kabi_wrap_cameramsger_cpumask_empty"]
    pub fn cpumask_empty(srcp: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_cameramsger_cpumask_first"]
    pub fn cpumask_first(srcp: *const cpumask) -> u32;
    #[link_name = "__kabi_wrap_cameramsger_cpumask_set_cpu"]
    pub fn cpumask_set_cpu(cpu: u32, dstp: *mut cpumask);
    #[link_name = "__kabi_wrap_cameramsger_cpumask_test_cpu"]
    pub fn cpumask_test_cpu(cpu: i32, cpumask: *const cpumask) -> bool;
    #[link_name = "__kabi_wrap_cameramsger_current_user_ns"]
    pub fn current_user_ns() -> *mut user_namespace;
    #[link_name = "__kabi_wrap_cameramsger_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    pub fn find_vpid(nr: i32) -> *mut pid;
    #[link_name = "__kabi_wrap_cameramsger_from_kuid"]
    pub fn from_kuid(to: *mut user_namespace, kuid: kuid_t) -> u32;
    #[link_name = "__kabi_wrap_cameramsger_get_current"]
    pub fn get_current() -> *mut task_struct;
    pub fn get_pid_task(pid: *mut pid, arg1: u32) -> *mut task_struct;
    #[link_name = "__kabi_wrap_cameramsger_kasan_check_write"]
    pub fn kasan_check_write(p: *const core::ffi::c_void, size: u32) -> bool;
    pub fn kstrdup_quotable_cmdline(task: *mut task_struct, gfp: u32) -> *mut u8;
    pub fn kstrtoint(s: *const u8, base: u32, res: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_cameramsger_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_cameramsger_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_cameramsger_pid_alive"]
    pub fn pid_alive(p: *const task_struct) -> i32;
    #[link_name = "__kabi_wrap_cameramsger_poll_wait"]
    pub fn poll_wait(filp: *mut file, wait_address: *mut wait_queue_head, p: *mut poll_table_struct);
    #[link_name = "__kabi_wrap_cameramsger_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn preempt_schedule();
    #[link_name = "__kabi_wrap_cameramsger_put_task_struct"]
    pub fn put_task_struct(t: *mut task_struct);
    #[link_name = "__kabi_wrap_cameramsger_register_chrdev"]
    pub fn register_chrdev(major: u32, name: *const u8, fops: *const file_operations) -> i32;
    #[link_name = "__kabi_wrap_cameramsger_register_trace_android_rvh_can_migrate_task"]
    pub fn register_trace_android_rvh_can_migrate_task(probe: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut task_struct, i32, *mut i32)>, data: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_cameramsger_register_trace_android_rvh_is_cpu_allowed"]
    pub fn register_trace_android_rvh_is_cpu_allowed(probe: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut task_struct, i32, *mut bool)>, data: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_cameramsger_register_trace_android_rvh_sched_newidle_balance"]
    pub fn register_trace_android_rvh_sched_newidle_balance(probe: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut rq, *mut rq_flags, *mut i32, *mut i32)>, data: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_cameramsger_register_trace_android_rvh_select_task_rq_fair"]
    pub fn register_trace_android_rvh_select_task_rq_fair(probe: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut task_struct, i32, i32, i32, *mut i32)>, data: *mut core::ffi::c_void) -> i32;
    pub fn synchronize_rcu();
    #[link_name = "__kabi_wrap_cameramsger_unregister_chrdev"]
    pub fn unregister_chrdev(major: u32, name: *const u8);
    // --- subsystem: string (9 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strcpy(arg0: *mut u8, arg1: *const u8) -> *mut u8;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    pub fn strnlen(arg0: *const u8, arg1: u64) -> u64;
    pub fn strsep(arg0: *mut *mut u8, arg1: *const u8) -> *mut u8;
    pub fn strstr(arg0: *const u8, arg1: *const u8) -> *mut u8;
    // --- subsystem: sync (8 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_cameramsger___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_cameramsger_rcu_read_lock"]
    pub fn rcu_read_lock();
    #[link_name = "__kabi_wrap_cameramsger_rcu_read_lock_held"]
    pub fn rcu_read_lock_held() -> i32;
    #[link_name = "__kabi_wrap_cameramsger_rcu_read_unlock"]
    pub fn rcu_read_unlock();
    // --- subsystem: time (2 symbols) ---
    pub fn ktime_get() -> i64;
    #[link_name = "__kabi_wrap_cameramsger_ktime_to_ns"]
    pub fn ktime_to_ns(kt: i64) -> i64;
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_cameramsger_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_cameramsger_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_cameramsger_cam_sched_1(__kf_out0: *mut *mut core::ffi::c_void, __kf_in0: u64);
    // --- external kernel globals ---
    pub static mut __cpu_possible_mask: cpumask;
    pub static mut __invalid_size_argument_for_IOC: u32;
    pub static mut __this_module: module;
    pub static mut init_task: task_struct;
    pub static mut nr_cpu_ids: u32;
}
