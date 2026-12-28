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

// Kernel ABI Surface Summary (37 total, 10 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 6 symbols
//   [io        ] 2 symbols
//   [log       ] 5 symbols
//   [mm        ] 4 symbols
//   [of        ] 2 symbols
//   [other     ] 16 symbols
//   [string    ] 1 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (6 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn devm_ioremap(dev: *mut device, offset: u64, size: u64) -> *mut core::ffi::c_void;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_tz_log_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    pub fn platform_get_resource(arg0: *mut platform_device, arg1: u32, arg2: u32) -> *mut resource;
    #[link_name = "__kabi_wrap_tz_log_dlkm_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    // --- subsystem: io (2 symbols) ---
    pub fn memcpy_fromio(dst: *mut core::ffi::c_void, src: *const core::ffi::c_void, count: u64);
    #[link_name = "__kabi_wrap_tz_log_dlkm_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    // --- subsystem: log (5 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_info(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (4 symbols) ---
    #[link_name = "__kabi_wrap_tz_log_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_tz_log_dlkm_dma_alloc_coherent"]
    pub fn dma_alloc_coherent(dev: *mut device, size: u64, dma_handle: *mut u64, gfp: u32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_tz_log_dlkm_dma_free_coherent"]
    pub fn dma_free_coherent(dev: *mut device, size: u64, cpu_addr: *mut core::ffi::c_void, dma_handle: u64);
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (2 symbols) ---
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    #[link_name = "__kabi_wrap_tz_log_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (16 symbols) ---
    #[link_name = "__kabi_wrap_tz_log_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_tz_log_dlkm_pde_data"]
    pub fn pde_data(inode: *const inode) -> *mut core::ffi::c_void;
    pub fn proc_create_data(arg0: *const u8, arg1: u16, arg2: *mut proc_dir_entry, arg3: *const proc_ops, arg4: *mut core::ffi::c_void) -> *mut proc_dir_entry;
    pub fn proc_mkdir(arg0: *const u8, arg1: *mut proc_dir_entry) -> *mut proc_dir_entry;
    pub fn qcom_scm_get_tz_feat_id_version(feat_id: u64, version: *mut u64) -> i32;
    pub fn qcom_scm_get_tz_log_feat_id(version: *mut u64) -> i32;
    pub fn qcom_scm_query_encrypted_log_feature(enabled: *mut u64) -> i32;
    pub fn qcom_scm_register_qsee_log_buf(buf: u64, len: u64) -> i32;
    pub fn qcom_scm_request_encrypted_log(buf: u64, len: u64, log_id: u32, is_full_encrypted_tz_logs_supported: bool, is_full_encrypted_tz_logs_enabled: bool) -> i32;
    pub fn qtee_shmbridge_deregister(handle: u64) -> i32;
    pub fn qtee_shmbridge_register(paddr: u64, size: u64, ns_vmid_list: *mut u32, ns_vm_perm_list: *mut u32, ns_vmid_num: u32, tz_perm: u32, handle: *mut u64) -> i32;
    pub fn remove_proc_subtree(arg0: *const u8, arg1: *mut proc_dir_entry) -> i32;
    #[link_name = "__kabi_wrap_tz_log_dlkm_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    pub fn simple_read_from_buffer(to: *mut core::ffi::c_void, count: u64, ppos: *mut i64, from: *const core::ffi::c_void, available: u64) -> i64;
    pub fn single_open(arg0: *mut file, arg1: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, arg2: *mut core::ffi::c_void) -> i32;
    pub fn single_release(arg0: *mut inode, arg1: *mut file) -> i32;
    // --- subsystem: string (1 symbols) ---
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: time (1 symbols) ---
    pub fn msleep_interruptible(msecs: u32) -> u64;
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
