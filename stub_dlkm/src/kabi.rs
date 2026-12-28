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

// Kernel ABI Surface Summary (6 total, 1 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 3 symbols
//   [log       ] 1 symbols
//   [other     ] 2 symbols

extern "C" {
    // --- subsystem: driver (3 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_stub_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    // --- subsystem: log (1 symbols) ---
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    // --- subsystem: other (2 symbols) ---
    pub fn snd_soc_register_component(dev: *mut device, component_driver: *const snd_soc_component_driver, dai_drv: *mut snd_soc_dai_driver, num_dai: i32) -> i32;
    pub fn snd_soc_unregister_component_by_driver(dev: *mut device, component_driver: *const snd_soc_component_driver);
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
