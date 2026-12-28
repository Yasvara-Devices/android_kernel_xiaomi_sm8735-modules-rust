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

// Kernel ABI Surface Summary (99 total, 31 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 16 symbols
//   [irq_work  ] 3 symbols
//   [log       ] 3 symbols
//   [mm        ] 14 symbols
//   [of        ] 6 symbols
//   [other     ] 30 symbols
//   [power_clk ] 2 symbols
//   [string    ] 4 symbols
//   [sync      ] 18 symbols
//   [time      ] 1 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (16 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn debugfs_create_dir(name: *const u8, parent: *mut dentry) -> *mut dentry;
    pub fn debugfs_create_file_full(name: *const u8, mode: u16, parent: *mut dentry, data: *mut core::ffi::c_void, aux: *const core::ffi::c_void, fops: *const file_operations) -> *mut dentry;
    pub fn debugfs_remove(dentry: *mut dentry);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    // --- subsystem: irq_work (3 symbols) ---
    pub fn tasklet_init(t: *mut tasklet_struct, func: Option<unsafe extern "C" fn(u64)>, data: u64);
    pub fn tasklet_kill(t: *mut tasklet_struct);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_tasklet_schedule"]
    pub fn tasklet_schedule(t: *mut tasklet_struct);
    // --- subsystem: log (3 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (14 symbols) ---
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn devm_kfree(dev: *mut device, p: *const core::ffi::c_void);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn dma_buf_attach(dmabuf: *mut dma_buf, dev: *mut device) -> *mut dma_buf_attachment;
    pub fn dma_buf_detach(dmabuf: *mut dma_buf, attach: *mut dma_buf_attachment);
    pub fn dma_buf_get(fd: i32) -> *mut dma_buf;
    pub fn dma_buf_map_attachment_unlocked(attach: *mut dma_buf_attachment, direction: u32) -> *mut sg_table;
    pub fn dma_buf_put(dmabuf: *mut dma_buf);
    pub fn dma_buf_unmap_attachment_unlocked(attach: *mut dma_buf_attachment, sg_table: *mut sg_table, direction: u32);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_dma_set_max_seg_size"]
    pub fn dma_set_max_seg_size(dev: *mut device, size: u32);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_dma_set_seg_boundary"]
    pub fn dma_set_seg_boundary(dev: *mut device, mask: u64);
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn kfree_sensitive(objp: *const core::ffi::c_void);
    // --- subsystem: of (6 symbols) ---
    pub fn of_device_is_compatible(device: *const device_node, arg1: *const u8) -> i32;
    pub fn of_icc_get(dev: *mut device, name: *const u8) -> *mut icc_path;
    pub fn of_platform_populate(root: *mut device_node, matches: *const of_device_id, lookup: *const of_dev_auxdata, parent: *mut device) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (30 symbols) ---
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn __compiletime_assert_707();
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mem_buf_dma_buf_exclusive_owner(dmabuf: *mut dma_buf) -> bool;
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn qce_ablk_cipher_req(handle: *mut core::ffi::c_void, req: *mut qce_req) -> i32;
    pub fn qce_close(handle: *mut core::ffi::c_void) -> i32;
    pub fn qce_disable_clk(handle: *mut core::ffi::c_void) -> i32;
    pub fn qce_enable_clk(handle: *mut core::ffi::c_void) -> i32;
    pub fn qce_get_crypto_status(handle: *mut core::ffi::c_void, error: *mut qce_error);
    pub fn qce_hw_support(handle: *mut core::ffi::c_void, support: *mut ce_hw_support) -> i32;
    pub fn qce_manage_timeout(handle: *mut core::ffi::c_void, req_info: i32) -> i32;
    pub fn qce_open(pdev: *mut platform_device, rc: *mut i32) -> *mut core::ffi::c_void;
    pub fn qce_process_sha_req(handle: *mut core::ffi::c_void, s_req: *mut qce_sha_req) -> i32;
    pub fn qce_set_irqs(handle: *mut core::ffi::c_void, enable: bool) -> i32;
    pub fn schedule_timeout(timeout: i64) -> i64;
    pub fn sg_init_one(arg0: *mut scatterlist, arg1: *const core::ffi::c_void, arg2: u32);
    pub fn sg_init_table(arg0: *mut scatterlist, arg1: u32);
    pub fn simple_open(inode: *mut inode, file: *mut file) -> i32;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    // --- subsystem: power_clk (2 symbols) ---
    pub fn icc_put(path: *mut icc_path);
    pub fn icc_set_bw(path: *mut icc_path, avg_bw: u32, peak_bw: u32) -> i32;
    // --- subsystem: string (4 symbols) ---
    pub fn kmemdup_noprof(src: *const core::ffi::c_void, len: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memmove(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (18 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_atomic_dec"]
    pub fn atomic_dec(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    pub fn complete(arg0: *mut completion);
    pub fn finish_wait(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn init_wait_entry(wq_entry: *mut wait_queue_entry, flags: i32);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn prepare_to_wait_event(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry, state: i32) -> i64;
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_spin_lock_irq"]
    pub fn spin_lock_irq(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_spin_unlock_irq"]
    pub fn spin_unlock_irq(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_qcedev_mod_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
