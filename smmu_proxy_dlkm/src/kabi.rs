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

// Kernel ABI Surface Summary (37 total, 9 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 7 symbols
//   [log       ] 2 symbols
//   [mm        ] 2 symbols
//   [of        ] 1 symbols
//   [other     ] 19 symbols
//   [string    ] 1 symbols
//   [sync      ] 2 symbols
//   [time      ] 1 symbols
//   [uaccess   ] 2 symbols

extern "C" {
    // --- subsystem: driver (7 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_add(arg0: *mut cdev, arg1: u32, arg2: u32) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    // --- subsystem: log (2 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_smmu_proxy_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (1 symbols) ---
    #[link_name = "__kabi_wrap_smmu_proxy_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (19 symbols) ---
    #[link_name = "__kabi_wrap_smmu_proxy_dlkm_IClientEnv_open"]
    pub fn IClientEnv_open(__kw_self: Object, uid_val: u32, obj_ptr: *mut Object) -> i32;
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_smmu_proxy_dlkm_ITrustedCameraDriver_getVersion"]
    pub fn ITrustedCameraDriver_getVersion(__kw_self: Object, arch_ver_ptr: *mut u32, max_ver_ptr: *mut u32, min_ver_ptr: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_smmu_proxy_dlkm_Object_release"]
    pub fn Object_release(o: Object) -> i32;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn alloc_chrdev_region(arg0: *mut u32, arg1: u32, arg2: u32, arg3: *const u8) -> i32;
    pub fn get_client_env_object(clientEnvObj: *mut Object) -> i32;
    pub fn gh_msgq_recv(msgq_client_desc: *mut core::ffi::c_void, buff: *mut core::ffi::c_void, buff_size: u64, recv_size: *mut u64, flags: u64) -> i32;
    pub fn gh_msgq_register(label: i32) -> *mut core::ffi::c_void;
    pub fn gh_msgq_send(msgq_client_desc: *mut core::ffi::c_void, buff: *mut core::ffi::c_void, size: u64, flags: u64) -> i32;
    pub fn gh_msgq_unregister(msgq_client_desc: *mut core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_smmu_proxy_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn mem_buf_dma_buf_exclusive_owner(dmabuf: *mut dma_buf) -> bool;
    pub fn mem_buf_dma_buf_get_memparcel_hdl(dmabuf: *mut dma_buf, memparcel_hdl: *mut u32) -> i32;
    pub fn mem_buf_dma_buf_set_destructor(dmabuf: *mut dma_buf, dtor: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, dtor_data: *mut core::ffi::c_void) -> i32;
    pub fn mem_buf_lend(dmabuf: *mut dma_buf, arg: *mut mem_buf_lend_kernel_arg) -> i32;
    pub fn qti_smmu_proxy_register_callbacks(map_sgtable_fn_ptr: Option<unsafe extern "C" fn(*mut device, *mut sg_table, *mut dma_buf) -> i32>, unmap_sgtable_fn_ptr: Option<unsafe extern "C" fn(*mut device, *mut sg_table, *mut dma_buf)>) -> i32;
    pub fn unregister_chrdev_region(arg0: u32, arg1: u32);
    // --- subsystem: string (1 symbols) ---
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (2 symbols) ---
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_smmu_proxy_dlkm_udelay"]
    pub fn udelay(usec: u64);
    // --- subsystem: uaccess (2 symbols) ---
    #[link_name = "__kabi_wrap_smmu_proxy_dlkm_copy_from_user"]
    pub fn copy_from_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    #[link_name = "__kabi_wrap_smmu_proxy_dlkm_copy_to_user"]
    pub fn copy_to_user(to: *mut core::ffi::c_void, from: *const core::ffi::c_void, n: u64) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
