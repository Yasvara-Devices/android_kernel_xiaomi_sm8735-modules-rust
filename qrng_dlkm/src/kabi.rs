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

// Kernel ABI Surface Summary (45 total, 16 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 12 symbols
//   [io        ] 4 symbols
//   [log       ] 2 symbols
//   [mm        ] 2 symbols
//   [of        ] 2 symbols
//   [other     ] 12 symbols
//   [power_clk ] 6 symbols
//   [sync      ] 4 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (12 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn cdev_del(arg0: *mut cdev);
    pub fn cdev_init(arg0: *mut cdev, arg1: *const file_operations);
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    #[link_name = "__kabi_wrap_qrng_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    pub fn device_destroy(cls: *const class, devt: u32);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_qrng_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    pub fn platform_get_resource(arg0: *mut platform_device, arg1: u32, arg2: u32) -> *mut resource;
    #[link_name = "__kabi_wrap_qrng_dlkm_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    // --- subsystem: io (4 symbols) ---
    pub fn __ioremap_prot(phys: u64, size: u64, prot: pgprot_t) -> *mut core::ffi::c_void;
    pub fn iounmap(addr: *mut core::ffi::c_void);
    #[link_name = "__kabi_wrap_qrng_dlkm_readl_relaxed"]
    pub fn readl_relaxed(addr: *const core::ffi::c_void) -> u32;
    #[link_name = "__kabi_wrap_qrng_dlkm_writel_relaxed"]
    pub fn writel_relaxed(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: log (2 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_qrng_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree_sensitive(objp: *const core::ffi::c_void);
    // --- subsystem: of (2 symbols) ---
    pub fn of_icc_get(dev: *mut device, name: *const u8) -> *mut icc_path;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    // --- subsystem: other (12 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn crypto_register_rngs(algs: *mut rng_alg, count: i32) -> i32;
    pub fn crypto_unregister_rngs(algs: *mut rng_alg, count: i32);
    #[link_name = "__kabi_wrap_qrng_dlkm_get_current"]
    pub fn get_current() -> *mut task_struct;
    pub fn hwrng_register(rng: *mut hwrng) -> i32;
    pub fn hwrng_unregister(rng: *mut hwrng);
    #[link_name = "__kabi_wrap_qrng_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_qrng_dlkm_register_chrdev"]
    pub fn register_chrdev(major: u32, name: *const u8, fops: *const file_operations) -> i32;
    #[link_name = "__kabi_wrap_qrng_dlkm_resource_size"]
    pub fn resource_size(res: *const resource) -> u64;
    #[link_name = "__kabi_wrap_qrng_dlkm_signal_pending"]
    pub fn signal_pending(p: *mut task_struct) -> i32;
    #[link_name = "__kabi_wrap_qrng_dlkm_unregister_chrdev"]
    pub fn unregister_chrdev(major: u32, name: *const u8);
    // --- subsystem: power_clk (6 symbols) ---
    #[link_name = "__kabi_wrap_qrng_dlkm_clk_disable_unprepare"]
    pub fn clk_disable_unprepare(clk: *mut clk);
    pub fn clk_get(dev: *mut device, id: *const u8) -> *mut clk;
    #[link_name = "__kabi_wrap_qrng_dlkm_clk_prepare_enable"]
    pub fn clk_prepare_enable(clk: *mut clk) -> i32;
    pub fn clk_put(clk: *mut clk);
    pub fn icc_put(path: *mut icc_path);
    pub fn icc_set_bw(path: *mut icc_path, avg_bw: u32, peak_bw: u32) -> i32;
    // --- subsystem: sync (4 symbols) ---
    #[link_name = "__kabi_wrap_qrng_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_lock_interruptible(lock: *mut mutex) -> i32;
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_qrng_dlkm_udelay"]
    pub fn udelay(usec: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut arm64_use_ng_mappings: bool;
}
