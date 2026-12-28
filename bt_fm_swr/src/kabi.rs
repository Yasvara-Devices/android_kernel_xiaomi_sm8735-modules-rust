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

// Kernel ABI Surface Summary (29 total, 8 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 4 symbols
//   [log       ] 1 symbols
//   [mm        ] 3 symbols
//   [other     ] 18 symbols
//   [string    ] 1 symbols
//   [time      ] 2 symbols

extern "C" {
    // --- subsystem: driver (4 symbols) ---
    pub fn class_create(name: *const u8) -> *mut class;
    pub fn class_destroy(cls: *const class);
    #[link_name = "__kabi_wrap_bt_fm_swr_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    pub fn device_create(cls: *const class, parent: *mut device, devt: u32, drvdata: *mut core::ffi::c_void, fmt: *const u8, ...) -> *mut device;
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (3 symbols) ---
    #[link_name = "__kabi_wrap_bt_fm_swr__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_bt_fm_swr_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: other (18 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    pub fn btfmcodec_register_hw_ep(arg0: *mut hwep_data) -> i32;
    pub fn btfmcodec_unregister_hw_ep(arg0: *mut u8) -> i32;
    pub fn btpower_get_chipset_version() -> i32;
    #[link_name = "__kabi_wrap_bt_fm_swr_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_bt_fm_swr_register_chrdev"]
    pub fn register_chrdev(major: u32, name: *const u8, fops: *const file_operations) -> i32;
    pub fn snd_soc_info_enum_double(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_info_volsw(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn swr_connect_port(dev: *mut swr_device, port_id: *mut u8, num_port: u8, ch_mask: *mut u8, ch_rate: *mut u32, num_ch: *mut u8, port_type: *mut u8) -> i32;
    pub fn swr_disconnect_port(dev: *mut swr_device, port_id: *mut u8, num_port: u8, ch_mask: *mut u8, port_type: *mut u8) -> i32;
    pub fn swr_driver_register(drv: *mut swr_driver) -> i32;
    pub fn swr_driver_unregister(drv: *mut swr_driver);
    pub fn swr_get_logical_dev_num(dev: *mut swr_device, dev_id: u64, dev_num: *mut u8) -> i32;
    pub fn swr_read(dev: *mut swr_device, dev_num: u8, reg_addr: u16, buf: *mut core::ffi::c_void, len: u32) -> i32;
    #[link_name = "__kabi_wrap_bt_fm_swr_swr_set_dev_data"]
    pub fn swr_set_dev_data(dev: *mut swr_device, data: *mut core::ffi::c_void);
    pub fn swr_slvdev_datapath_control(swr_dev: *mut swr_device, dev_num: u8, enable: bool) -> i32;
    pub fn swr_write(dev: *mut swr_device, dev_num: u8, reg_addr: u16, buf: *const core::ffi::c_void) -> i32;
    #[link_name = "__kabi_wrap_bt_fm_swr_unregister_chrdev"]
    pub fn unregister_chrdev(major: u32, name: *const u8);
    // --- subsystem: string (1 symbols) ---
    pub fn sized_strscpy(arg0: *mut u8, arg1: *const u8, arg2: u64) -> i64;
    // --- subsystem: time (2 symbols) ---
    pub fn msleep(msecs: u32);
    #[link_name = "__kabi_wrap_bt_fm_swr_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
