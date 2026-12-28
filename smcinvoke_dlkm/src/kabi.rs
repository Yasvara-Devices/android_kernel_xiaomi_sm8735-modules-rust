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

// Kernel ABI Surface Summary (85 total, 31 static-inline wrappers in kabi_glue.c, 1 asm helpers):
//   [driver    ] 8 symbols
//   [log       ] 2 symbols
//   [mm        ] 6 symbols
//   [other     ] 48 symbols
//   [string    ] 5 symbols
//   [sync      ] 10 symbols
//   [uaccess   ] 6 symbols

extern "C" {
    // --- subsystem: driver (8 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    // --- subsystem: log (2 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (6 symbols) ---
    #[link_name = "__kabi_wrap_smcinvoke_dlkm__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn dma_buf_fd(dmabuf: *mut dma_buf, flags: i32) -> i32;
    pub fn dma_buf_get(fd: i32) -> *mut dma_buf;
    pub fn dma_buf_put(dmabuf: *mut dma_buf);
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: other (48 symbols) ---
    pub fn ERR_PTR(error: i64) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_IClientEnv_open"]
    pub fn IClientEnv_open(__kw_self: Object, uid_val: u32, obj_ptr: *mut Object) -> i32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_IClientEnv_registerWithCredentials"]
    pub fn IClientEnv_registerWithCredentials(__kw_self: Object, credentials_val: Object, clientEnv_ptr: *mut Object) -> i32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_IQSEEComCompatAppLoader_loadFromBuffer"]
    pub fn IQSEEComCompatAppLoader_loadFromBuffer(__kw_self: Object, appElf_ptr: *const core::ffi::c_void, appElf_len: u64, filename_ptr: *const core::ffi::c_void, filename_len: u64, distName_ptr: *mut core::ffi::c_void, distName_len: u64, distName_lenout: *mut u64, appCompat: *mut Object) -> i32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_IQSEEComCompatAppLoader_lookupTA"]
    pub fn IQSEEComCompatAppLoader_lookupTA(__kw_self: Object, appName_ptr: *const core::ffi::c_void, appName_len: u64, appCompat: *mut Object, appArchType_ptr: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_IQSEEComCompat_sendRequest"]
    pub fn IQSEEComCompat_sendRequest(__kw_self: Object, reqIn_ptr: *const core::ffi::c_void, reqIn_len: u64, rspIn_ptr: *const core::ffi::c_void, rspIn_len: u64, reqOut_ptr: *mut core::ffi::c_void, reqOut_len: u64, reqOut_lenout: *mut u64, rspOut_ptr: *mut core::ffi::c_void, rspOut_len: u64, rspOut_lenout: *mut u64, embeddedBufOffsets_ptr: *const u32, embeddedBufOffsets_len: u64, is64_val: u32, smo1_val: Object, smo2_val: Object, smo3_val: Object, smo4_val: Object) -> i32;
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_Object_release"]
    pub fn Object_release(o: Object) -> i32;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn __compiletime_assert_545();
    pub fn __compiletime_assert_546();
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    pub fn anon_inode_getfile(name: *const u8, fops: *const file_operations, r#priv: *mut core::ffi::c_void, flags: i32) -> *mut file;
    pub fn fd_install(fd: u32, file: *mut file);
    pub fn fget(fd: u32) -> *mut file;
    pub fn firmware_request_nowarn(fw: *mut *const firmware, name: *const u8, device: *mut device) -> i32;
    pub fn fput(arg0: *mut file);
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_get_current"]
    pub fn get_current() -> *mut task_struct;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_get_dma_buf"]
    pub fn get_dma_buf(dmabuf: *mut dma_buf);
    pub fn get_si_object(object: *mut si_object) -> i32;
    pub fn get_unused_fd_flags(flags: u32) -> i32;
    pub fn init_si_mem_object_user(dma_buf: *mut dma_buf, release: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, private: *mut core::ffi::c_void) -> *mut si_object;
    pub fn init_si_object_user(object: *mut si_object, ot: u32, ops: *mut si_object_operations, fmt: *const u8, ...) -> i32;
    pub fn is_mem_object(object: *mut si_object) -> i32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_kref_get"]
    pub fn kref_get(kref: *mut kref);
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_kref_get_unless_zero"]
    pub fn kref_get_unless_zero(kref: *mut kref) -> i32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_kref_init"]
    pub fn kref_init(kref: *mut kref);
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_kref_put"]
    pub fn kref_put(kref: *mut kref, release: Option<unsafe extern "C" fn(*mut kref)>) -> i32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_kref_read"]
    pub fn kref_read(kref: *const kref) -> u32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_list_add"]
    pub fn list_add(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mem_object_to_dma_buf(object: *mut si_object) -> *mut dma_buf;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_might_fault"]
    pub fn might_fault();
    pub fn provide_qseecom_kernel_fun_ops(ops: *const qseecom_drv_ops) -> i32;
    pub fn put_si_object(object: *mut si_object);
    pub fn put_unused_fd(fd: u32);
    pub fn qtee_shmbridge_allocate_shm(size: u64, shm: *mut qtee_shm) -> i32;
    pub fn qtee_shmbridge_free_shm(shm: *mut qtee_shm);
    pub fn release_firmware(fw: *const firmware);
    pub fn si_object_do_invoke(oic: *mut si_object_invoke_ctx, object: *mut si_object, op: u64, u: *mut si_arg, result: *mut i32) -> i32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_si_object_name"]
    pub fn si_object_name(object: *mut si_object) -> *const u8;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_signal_pending"]
    pub fn signal_pending(p: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_size_of_arg"]
    pub fn size_of_arg(u: *mut si_arg) -> i32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_typeof_si_object"]
    pub fn typeof_si_object(object: *mut si_object) -> u32;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    // --- subsystem: string (5 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    pub fn strlen(arg0: *const u8) -> u64;
    pub fn strnlen(arg0: *const u8, arg1: u64) -> u64;
    // --- subsystem: sync (10 symbols) ---
    pub fn __init_waitqueue_head(wq_head: *mut wait_queue_head, name: *const u8, arg2: *mut lock_class_key);
    pub fn __wake_up(wq_head: *mut wait_queue_head, mode: u32, nr: i32, key: *mut core::ffi::c_void) -> i32;
    pub fn add_wait_queue(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn complete(arg0: *mut completion);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn remove_wait_queue(wq_head: *mut wait_queue_head, wq_entry: *mut wait_queue_entry);
    pub fn wait_for_completion_state(x: *mut completion, state: u32) -> i32;
    pub fn wait_woken(wq_entry: *mut wait_queue_entry, mode: u32, timeout: i64) -> i64;
    pub fn woken_wake_function(wq_entry: *mut wait_queue_entry, mode: u32, sync: i32, key: *mut core::ffi::c_void) -> i32;
    // --- subsystem: uaccess (6 symbols) ---
    #[link_name = "__kabi_wrap_smcinvoke_dlkm___uaccess_mask_ptr"]
    pub fn __uaccess_mask_ptr(ptr: *const core::ffi::c_void) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_access_ok"]
    pub fn access_ok(addr: *const core::ffi::c_void, size: u64) -> i32;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_uaccess_ttbr0_disable"]
    pub fn uaccess_ttbr0_disable() -> bool;
    #[link_name = "__kabi_wrap_smcinvoke_dlkm_uaccess_ttbr0_enable"]
    pub fn uaccess_ttbr0_enable() -> bool;
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_goto_smcinvoke_dlkm_smci_1(__kf_in0: u32, __kf_in1: *mut core::ffi::c_void) -> i32;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
