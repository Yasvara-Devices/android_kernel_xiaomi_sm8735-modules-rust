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

// Kernel ABI Surface Summary (88 total, 30 static-inline wrappers in kabi_glue.c, 4 asm helpers):
//   [driver    ] 11 symbols
//   [irq_work  ] 1 symbols
//   [log       ] 3 symbols
//   [mm        ] 9 symbols
//   [of        ] 4 symbols
//   [other     ] 31 symbols
//   [qcom_ipc  ] 1 symbols
//   [string    ] 6 symbols
//   [sync      ] 15 symbols
//   [time      ] 1 symbols
//   [uaccess   ] 6 symbols

extern "C" {
    // --- subsystem: driver (11 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    #[link_name = "__kabi_wrap_spcom_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_spcom_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    // --- subsystem: irq_work (1 symbols) ---
    #[link_name = "__kabi_wrap_spcom_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (3 symbols) ---
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (9 symbols) ---
    #[link_name = "__kabi_wrap_spcom__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn dma_buf_attach(dmabuf: *mut dma_buf, dev: *mut device) -> *mut dma_buf_attachment;
    pub fn dma_buf_detach(dmabuf: *mut dma_buf, attach: *mut dma_buf_attachment);
    pub fn dma_buf_get(fd: i32) -> *mut dma_buf;
    pub fn dma_buf_map_attachment_unlocked(attach: *mut dma_buf_attachment, direction: u32) -> *mut sg_table;
    pub fn dma_buf_put(dmabuf: *mut dma_buf);
    pub fn dma_buf_unmap_attachment(arg0: *mut dma_buf_attachment, arg1: *mut sg_table, arg2: u32);
    pub fn dma_buf_unmap_attachment_unlocked(attach: *mut dma_buf_attachment, sg_table: *mut sg_table, direction: u32);
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (4 symbols) ---
    pub fn of_find_property(np: *const device_node, name: *const u8, lenp: *mut i32) -> *mut property;
    #[link_name = "__kabi_wrap_spcom_of_property_count_strings"]
    pub fn of_property_count_strings(np: *const device_node, propname: *const u8) -> i32;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    #[link_name = "__kabi_wrap_spcom_of_property_read_string_index"]
    pub fn of_property_read_string_index(np: *const device_node, propname: *const u8, index: i32, output: *mut *const u8) -> i32;
    // --- subsystem: other (31 symbols) ---
    #[link_name = "__kabi_wrap_spcom_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_spcom_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    #[link_name = "__kabi_wrap_spcom___be32_to_cpup"]
    pub fn __be32_to_cpup(p: *const u32) -> u32;
    pub fn __compiletime_assert_543();
    pub fn __compiletime_assert_544();
    pub fn __compiletime_assert_545();
    pub fn __compiletime_assert_546();
    pub fn __pm_relax(ws: *mut wakeup_source);
    pub fn __register_rpmsg_driver(drv: *mut rpmsg_driver, owner: *mut module) -> i32;
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    #[link_name = "__kabi_wrap_spcom_get_current"]
    pub fn get_current() -> *mut task_struct;
    pub fn ipc_log_context_create(max_num_pages: i32, modname: *const u8, feature_version: u32) -> *mut core::ffi::c_void;
    pub fn ipc_log_context_destroy(ctxt: *mut core::ffi::c_void) -> i32;
    pub fn ipc_log_string(ilctxt: *mut core::ffi::c_void, fmt: *const u8, ...) -> i32;
    pub fn kasprintf(gfp: u32, fmt: *const u8, ...) -> *mut u8;
    #[link_name = "__kabi_wrap_spcom_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_spcom_list_del"]
    pub fn list_del(entry: *mut list_head);
    #[link_name = "__kabi_wrap_spcom_list_empty"]
    pub fn list_empty(head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_spcom_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_spcom_might_fault"]
    pub fn might_fault();
    #[link_name = "__kabi_wrap_spcom_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    pub fn pm_wakeup_ws_event(ws: *mut wakeup_source, msec: u32, hard: bool);
    pub fn rproc_boot(rproc: *mut rproc) -> i32;
    pub fn rproc_get_by_phandle(phandle: u32) -> *mut rproc;
    pub fn rproc_shutdown(rproc: *mut rproc) -> i32;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    pub fn unregister_rpmsg_driver(drv: *mut rpmsg_driver);
    pub fn wakeup_source_register(dev: *mut device, name: *const u8) -> *mut wakeup_source;
    pub fn wakeup_source_unregister(ws: *mut wakeup_source);
    // --- subsystem: qcom_ipc (1 symbols) ---
    pub fn rpmsg_trysend(ept: *mut rpmsg_endpoint, data: *const core::ffi::c_void, len: i32) -> i32;
    // --- subsystem: string (6 symbols) ---
    pub fn kmemdup_noprof(src: *const core::ffi::c_void, len: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strnlen(arg0: *const u8, arg1: u64) -> u64;
    // --- subsystem: sync (15 symbols) ---
    #[link_name = "__kabi_wrap_spcom___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn _raw_spin_lock_irqsave(lock: *mut raw_spinlock) -> u64;
    #[link_name = "__kabi_wrap_spcom_atomic_dec_and_test"]
    pub fn atomic_dec_and_test(v: *mut atomic_t) -> bool;
    #[link_name = "__kabi_wrap_spcom_atomic_inc"]
    pub fn atomic_inc(v: *mut atomic_t);
    #[link_name = "__kabi_wrap_spcom_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_spcom_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn complete_all(arg0: *mut completion);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    #[link_name = "__kabi_wrap_spcom_reinit_completion"]
    pub fn reinit_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_spcom_spin_unlock_irqrestore"]
    pub fn spin_unlock_irqrestore(lock: *mut spinlock, flags: u64);
    #[link_name = "__kabi_wrap_spcom_spinlock_check"]
    pub fn spinlock_check(lock: *mut spinlock) -> *mut raw_spinlock;
    pub fn wait_for_completion_interruptible(x: *mut completion) -> i32;
    pub fn wait_for_completion_killable(x: *mut completion) -> i32;
    pub fn wait_for_completion_killable_timeout(x: *mut completion, timeout: u64) -> i64;
    // --- subsystem: time (1 symbols) ---
    pub fn msleep(msecs: u32);
    // --- subsystem: uaccess (6 symbols) ---
    #[link_name = "__kabi_wrap_spcom___uaccess_mask_ptr"]
    pub fn __uaccess_mask_ptr(ptr: *const core::ffi::c_void) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_spcom_access_ok"]
    pub fn access_ok(addr: *const core::ffi::c_void, size: u64) -> i32;
    #[link_name = "__kabi_wrap_spcom_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_spcom_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_spcom_uaccess_ttbr0_disable"]
    pub fn uaccess_ttbr0_disable() -> bool;
    #[link_name = "__kabi_wrap_spcom_uaccess_ttbr0_enable"]
    pub fn uaccess_ttbr0_enable() -> bool;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_goto_spcom_spcom_1(__kf_in0: i32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_spcom_spcom_2(__kf_in0: i32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_spcom_spcom_3(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    pub fn __kabi_asm_goto_spcom_spcom_4(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    // --- external kernel globals ---
    pub static mut __invalid_size_argument_for_IOC: u32;
    pub static mut __this_module: module;
}
