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

// Kernel ABI Surface Summary (137 total, 63 static-inline wrappers in kabi_glue.c, 3 asm helpers):
//   [driver    ] 12 symbols
//   [irq_work  ] 5 symbols
//   [log       ] 3 symbols
//   [mm        ] 21 symbols
//   [other     ] 73 symbols
//   [string    ] 4 symbols
//   [sync      ] 12 symbols
//   [time      ] 5 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (12 symbols) ---
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_create_u32(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u32);
    pub fn debugfs_create_ulong(name: *const u8, mode: u16, parent: *mut dentry, value: *mut u64);
    pub fn debugfs_remove(dentry: *mut dentry);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    // --- subsystem: irq_work (5 symbols) ---
    pub fn __flush_workqueue(wq: *mut workqueue_struct);
    #[link_name = "__kabi_wrap_synx_driver___init_work"]
    pub fn __init_work(work: *mut work_struct, onstack: i32);
    pub fn __warn_flushing_systemwide_wq();
    pub fn alloc_workqueue_noprof(fmt: *const u8, flags: u32, max_active: i32, ...) -> *mut workqueue_struct;
    #[link_name = "__kabi_wrap_synx_driver_queue_work"]
    pub fn queue_work(wq: *mut workqueue_struct, work: *mut work_struct) -> bool;
    // --- subsystem: log (3 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (21 symbols) ---
    #[link_name = "__kabi_wrap_synx_driver__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_synx_driver__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn dma_fence_add_callback(fence: *mut dma_fence, cb: *mut dma_fence_cb, func: Option<unsafe extern "C" fn(*mut dma_fence, *mut dma_fence_cb)>) -> i32;
    pub fn dma_fence_array_create(num_fences: i32, fences: *mut *mut dma_fence, context: u64, seqno: u32) -> *mut dma_fence_array;
    pub fn dma_fence_check_and_signal(fence: *mut dma_fence) -> bool;
    pub fn dma_fence_check_and_signal_locked(fence: *mut dma_fence) -> bool;
    pub fn dma_fence_context_alloc(num: u32) -> u64;
    pub fn dma_fence_default_wait(fence: *mut dma_fence, intr: bool, timeout: i64) -> i64;
    pub fn dma_fence_enable_signaling(fence: *mut dma_fence);
    #[link_name = "__kabi_wrap_synx_driver_dma_fence_get"]
    pub fn dma_fence_get(fence: *mut dma_fence) -> *mut dma_fence;
    pub fn dma_fence_get_status(fence: *mut dma_fence) -> i32;
    #[link_name = "__kabi_wrap_synx_driver_dma_fence_get_status_locked"]
    pub fn dma_fence_get_status_locked(fence: *mut dma_fence) -> i32;
    pub fn dma_fence_init(fence: *mut dma_fence, ops: *const dma_fence_ops, lock: *mut spinlock, context: u64, seqno: u64);
    #[link_name = "__kabi_wrap_synx_driver_dma_fence_is_array"]
    pub fn dma_fence_is_array(fence: *mut dma_fence) -> bool;
    #[link_name = "__kabi_wrap_synx_driver_dma_fence_put"]
    pub fn dma_fence_put(fence: *mut dma_fence);
    pub fn dma_fence_remove_callback(fence: *mut dma_fence, cb: *mut dma_fence_cb) -> bool;
    #[link_name = "__kabi_wrap_synx_driver_dma_fence_set_error"]
    pub fn dma_fence_set_error(fence: *mut dma_fence, error: i32);
    #[link_name = "__kabi_wrap_synx_driver_dma_fence_spinlock"]
    pub fn dma_fence_spinlock(fence: *mut dma_fence) -> *mut spinlock;
    pub fn dma_fence_wait_timeout(arg0: *mut dma_fence, intr: bool, timeout: i64) -> i64;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn vfree(addr: *const core::ffi::c_void);
    // --- subsystem: other (73 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_synx_driver_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_synx_driver_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn __compiletime_assert_544();
    #[link_name = "__kabi_wrap_synx_driver___hash_init"]
    pub fn __hash_init(ht: *mut hlist_head, sz: u32);
    #[link_name = "__kabi_wrap_synx_driver___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_synx_driver___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_synx_driver_clear_bit"]
    pub fn clear_bit(nr: i64, addr: *mut u64);
    #[link_name = "__kabi_wrap_synx_driver_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn fd_install(fd: u32, file: *mut file);
    #[link_name = "__kabi_wrap_synx_driver_find_first_zero_bit"]
    pub fn find_first_zero_bit(addr: *const u64, size: u64) -> u64;
    #[link_name = "__kabi_wrap_synx_driver_find_next_bit"]
    pub fn find_next_bit(addr: *const u64, size: u64, offset: u64) -> u64;
    #[link_name = "__kabi_wrap_synx_driver_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_synx_driver_get_current"]
    pub fn get_current() -> *mut task_struct;
    pub fn get_global_partition_info(global_ipcmem: *mut global_region_info) -> i32;
    pub fn get_unused_fd_flags(flags: u32) -> i32;
    #[link_name = "__kabi_wrap_synx_driver_hash_32"]
    pub fn hash_32(val: u32, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_synx_driver_hash_64_generic"]
    pub fn hash_64_generic(val: u64, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_synx_driver_hash_del"]
    pub fn hash_del(node: *mut hlist_node);
    #[link_name = "__kabi_wrap_synx_driver_hlist_add_head"]
    pub fn hlist_add_head(n: *mut hlist_node, h: *mut hlist_head);
    pub fn hwspin_lock_request_specific(id: u32) -> *mut hwspinlock;
    #[link_name = "__kabi_wrap_synx_driver_hwspin_lock_timeout_irqsave"]
    pub fn hwspin_lock_timeout_irqsave(hwlock: *mut hwspinlock, to: u32, flags: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_synx_driver_hwspin_unlock_irqrestore"]
    pub fn hwspin_unlock_irqrestore(hwlock: *mut hwspinlock, flags: *mut u64);
    #[link_name = "__kabi_wrap_synx_driver_hwspin_unlock_raw"]
    pub fn hwspin_unlock_raw(hwlock: *mut hwspinlock);
    pub fn ipclite_global_test_and_clear_bit(nr: u32, addr: *mut atomic_t) -> u32;
    pub fn ipclite_global_test_and_set_bit(nr: u32, addr: *mut atomic_t) -> u32;
    pub fn ipclite_msg_send(proc_id: i32, data: u64) -> i32;
    pub fn ipclite_recover(core_id: u32);
    pub fn ipclite_register_client(cb_func_ptr: Option<unsafe extern "C" fn(u32, i64, *mut core::ffi::c_void) -> i32>, r#priv: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_synx_driver_kref_get"]
    pub fn kref_get(kref: *mut kref);
    #[link_name = "__kabi_wrap_synx_driver_kref_init"]
    pub fn kref_init(kref: *mut kref);
    #[link_name = "__kabi_wrap_synx_driver_kref_put"]
    pub fn kref_put(kref: *mut kref, release: Option<unsafe extern "C" fn(*mut kref)>) -> i32;
    #[link_name = "__kabi_wrap_synx_driver_kref_read"]
    pub fn kref_read(kref: *const kref) -> u32;
    #[link_name = "__kabi_wrap_synx_driver_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_synx_driver_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_synx_driver_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_synx_driver_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_synx_driver_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_synx_driver_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_synx_driver_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_synx_driver_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_synx_driver_poll_wait"]
    pub fn poll_wait(filp: *mut file, wait_address: *mut wait_queue_head, p: *mut poll_table_struct);
    pub fn put_unused_fd(fd: u32);
    pub fn qcom_register_ssr_notifier(name: *const u8, nb: *mut notifier_block) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_synx_driver_set_bit"]
    pub fn set_bit(nr: i64, addr: *mut u64);
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn sync_file_create(fence: *mut dma_fence) -> *mut sync_file;
    pub fn sync_file_get_fence(fd: i32) -> *mut dma_fence;
    #[link_name = "__kabi_wrap_synx_driver_synx_debug_str"]
    pub fn synx_debug_str(level: i32) -> *mut u8;
    pub fn synx_hwfence_enable_resources(id: u32, resource: u32, enable: bool) -> i32;
    pub fn synx_hwfence_init_interops(synx_ops: *mut synx_hwfence_interops, hwfence_ops: *mut synx_hwfence_interops) -> i32;
    pub fn synx_hwfence_init_ops(ops: *mut synx_ops) -> i32;
    pub fn synx_hwfence_initialize(params: *mut synx_initialization_params) -> *mut synx_session;
    pub fn synx_hwfence_recover(id: u32) -> i32;
    #[link_name = "__kabi_wrap_synx_driver_synx_is_valid_idx"]
    pub fn synx_is_valid_idx(idx: u32) -> bool;
    #[link_name = "__kabi_wrap_synx_driver_synx_util_global_idx"]
    pub fn synx_util_global_idx(h_synx: u32) -> u32;
    #[link_name = "__kabi_wrap_synx_driver_synx_util_is_external_object"]
    pub fn synx_util_is_external_object(synx_obj: *mut synx_coredata) -> bool;
    #[link_name = "__kabi_wrap_synx_driver_synx_util_is_global_handle"]
    pub fn synx_util_is_global_handle(h_synx: u32) -> bool;
    #[link_name = "__kabi_wrap_synx_driver_synx_util_is_global_object"]
    pub fn synx_util_is_global_object(synx_obj: *mut synx_coredata) -> bool;
    #[link_name = "__kabi_wrap_synx_driver_synx_util_is_merged_object"]
    pub fn synx_util_is_merged_object(synx_obj: *mut synx_coredata) -> bool;
    #[link_name = "__kabi_wrap_synx_driver_synx_util_is_valid_bind_type"]
    pub fn synx_util_is_valid_bind_type(r#type: u32) -> bool;
    #[link_name = "__kabi_wrap_synx_driver_synx_util_map_params_to_type"]
    pub fn synx_util_map_params_to_type(flags: u32) -> u32;
    #[link_name = "__kabi_wrap_synx_driver_synx_util_obtain_object"]
    pub fn synx_util_obtain_object(synx_data: *mut synx_handle_coredata) -> *mut synx_coredata;
    #[link_name = "__kabi_wrap_synx_driver_test_and_set_bit"]
    pub fn test_and_set_bit(nr: i64, addr: *mut u64) -> bool;
    pub fn time64_to_tm(totalsecs: i64, offset: i32, result: *mut tm);
    #[link_name = "__kabi_wrap_synx_driver_to_dma_fence_array"]
    pub fn to_dma_fence_array(fence: *mut dma_fence) -> *mut dma_fence_array;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    pub fn vzalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: string (4 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strlen(arg0: *const u8) -> u64;
    // --- subsystem: sync (12 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_synx_driver___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_synx_driver_atomic64_inc_return"]
    pub fn atomic64_inc_return(v: *mut atomic64_t) -> i64;
    #[link_name = "__kabi_wrap_synx_driver_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_synx_driver_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_synx_driver_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_synx_driver_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_synx_driver_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    // --- subsystem: time (5 symbols) ---
    pub fn ktime_get_real_ts64(tv: *mut timespec64);
    pub fn mod_timer(timer: *mut timer_list, expires: u64) -> i32;
    pub fn timer_delete(timer: *mut timer_list) -> i32;
    pub fn timer_delete_sync(timer: *mut timer_list) -> i32;
    pub fn timer_init_key(timer: *mut timer_list, func: Option<unsafe extern "C" fn(*mut timer_list)>, flags: u32, name: *const u8, key: *mut lock_class_key);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_synx_driver_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_synx_driver_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_synx_driver_synx_1();
    pub fn __kabi_asm_synx_driver_synx_2();
    pub fn __kabi_asm_synx_driver_synx_util_3();
    // --- external kernel globals ---
    pub static mut __invalid_size_argument_for_IOC: u32;
    pub static mut __this_module: module;
    pub static mut jiffies: u64;
    pub static mut system_dfl_long_wq: *mut workqueue_struct;
    pub static mut system_dfl_wq: *mut workqueue_struct;
    pub static mut system_freezable_power_efficient_wq: *mut workqueue_struct;
    pub static mut system_freezable_wq: *mut workqueue_struct;
    pub static mut system_highpri_wq: *mut workqueue_struct;
    pub static mut system_long_wq: *mut workqueue_struct;
    pub static mut system_percpu_wq: *mut workqueue_struct;
    pub static mut system_power_efficient_wq: *mut workqueue_struct;
}
