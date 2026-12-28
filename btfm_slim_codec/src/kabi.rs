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

// Kernel ABI Surface Summary (43 total, 13 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 7 symbols
//   [log       ] 1 symbols
//   [mm        ] 3 symbols
//   [of        ] 1 symbols
//   [other     ] 24 symbols
//   [string    ] 1 symbols
//   [sync      ] 4 symbols
//   [time      ] 2 symbols

extern "C" {
    // --- subsystem: driver (7 symbols) ---
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    #[link_name = "__kabi_wrap_btfm_slim_codec_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_btfm_slim_codec_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    #[link_name = "__kabi_wrap_btfm_slim_codec_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn dev_set_name(dev: *mut device, name: *const u8, ...) -> i32;
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_btfm_slim_codec__kmalloc_array_noprof"]
    pub fn _kmalloc_array_noprof(n: u64, size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_btfm_slim_codec__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (1 symbols) ---
    pub fn of_get_property(node: *const device_node, name: *const u8, lenp: *mut i32) -> *const core::ffi::c_void;
    // --- subsystem: other (24 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_btfm_slim_codec___be32_to_cpup"]
    pub fn __be32_to_cpup(p: *const u32) -> u32;
    pub fn __slim_driver_register(drv: *mut slim_driver, owner: *mut module) -> i32;
    pub fn btfmcodec_register_hw_ep(arg0: *mut hwep_data) -> i32;
    pub fn btfmcodec_unregister_hw_ep(arg0: *mut u8) -> i32;
    pub fn btpower_get_chipset_version() -> i32;
    pub fn btpower_register_slimdev(dev: *mut device) -> i32;
    #[link_name = "__kabi_wrap_btfm_slim_codec_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_btfm_slim_codec_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_btfm_slim_codec_register_chrdev"]
    pub fn register_chrdev(major: u32, name: *const u8, fops: *const file_operations) -> i32;
    pub fn slim_driver_unregister(drv: *mut slim_driver);
    pub fn slim_get_logical_addr(sbdev: *mut slim_device) -> i32;
    pub fn slim_readb(sdev: *mut slim_device, addr: u32) -> i32;
    pub fn slim_stream_allocate(dev: *mut slim_device, sname: *const u8) -> *mut slim_stream_runtime;
    pub fn slim_stream_disable(stream: *mut slim_stream_runtime) -> i32;
    pub fn slim_stream_enable(stream: *mut slim_stream_runtime) -> i32;
    pub fn slim_stream_free(stream: *mut slim_stream_runtime) -> i32;
    pub fn slim_stream_prepare(stream: *mut slim_stream_runtime, c: *mut slim_stream_config) -> i32;
    pub fn slim_stream_unprepare_disconnect_port(stream: *mut slim_stream_runtime, disconnect_ports: bool, is_session_completed: bool) -> i32;
    pub fn slim_writeb(sdev: *mut slim_device, addr: u32, value: u8) -> i32;
    pub fn snd_soc_info_enum_double(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_info_volsw(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_unregister_component_by_driver(dev: *mut device, component_driver: *const snd_soc_component_driver);
    #[link_name = "__kabi_wrap_btfm_slim_codec_unregister_chrdev"]
    pub fn unregister_chrdev(major: u32, name: *const u8);
    // --- subsystem: string (1 symbols) ---
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    // --- subsystem: sync (4 symbols) ---
    #[link_name = "__kabi_wrap_btfm_slim_codec___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_btfm_slim_codec_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (2 symbols) ---
    pub fn msleep(msecs: u32);
    #[link_name = "__kabi_wrap_btfm_slim_codec_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut jiffies: u64;
}
