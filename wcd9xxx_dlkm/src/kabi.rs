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

// Kernel ABI Surface Summary (36 total, 9 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 6 symbols
//   [io        ] 2 symbols
//   [log       ] 4 symbols
//   [mm        ] 1 symbols
//   [of        ] 4 symbols
//   [other     ] 11 symbols
//   [power_clk ] 2 symbols
//   [string    ] 3 symbols
//   [sync      ] 2 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: driver (6 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    pub fn devm_pinctrl_get(dev: *mut device) -> *mut pinctrl;
    pub fn devm_pinctrl_put(p: *mut pinctrl);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    #[link_name = "__kabi_wrap_wcd9xxx_dlkm_platform_get_drvdata"]
    pub fn platform_get_drvdata(pdev: *const platform_device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_wcd9xxx_dlkm_platform_set_drvdata"]
    pub fn platform_set_drvdata(pdev: *mut platform_device, data: *mut core::ffi::c_void);
    // --- subsystem: io (2 symbols) ---
    pub fn __ioremap_prot(phys: u64, size: u64, prot: pgprot_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_wcd9xxx_dlkm_iowrite32"]
    pub fn iowrite32(value: u32, addr: *mut core::ffi::c_void);
    // --- subsystem: log (4 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn snprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (1 symbols) ---
    #[link_name = "__kabi_wrap_wcd9xxx_dlkm_devm_kzalloc"]
    pub fn devm_kzalloc(dev: *mut device, size: u64, gfp: u32) -> *mut core::ffi::c_void;
    // --- subsystem: of (4 symbols) ---
    pub fn of_clk_add_provider(np: *mut device_node, clk_src_get: Option<unsafe extern "C" fn(*mut of_phandle_args, *mut core::ffi::c_void) -> *mut clk>, data: *mut core::ffi::c_void) -> i32;
    pub fn of_clk_src_onecell_get(clkspec: *mut of_phandle_args, data: *mut core::ffi::c_void) -> *mut clk;
    pub fn of_property_read_string(np: *const device_node, propname: *const u8, out_string: *mut *const u8) -> i32;
    #[link_name = "__kabi_wrap_wcd9xxx_dlkm_of_property_read_u32"]
    pub fn of_property_read_u32(np: *const device_node, propname: *const u8, out_value: *mut u32) -> i32;
    // --- subsystem: other (11 symbols) ---
    pub fn IS_ERR(ptr: *const core::ffi::c_void) -> bool;
    #[link_name = "__kabi_wrap_wcd9xxx_dlkm_IS_ERR_OR_NULL"]
    pub fn IS_ERR_OR_NULL(ptr: *const core::ffi::c_void) -> bool;
    pub fn PTR_ERR(ptr: *const core::ffi::c_void) -> i64;
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    pub fn audio_prm_set_lpass_clk_cfg(cfg: *mut clk_cfg, enable: u8) -> i32;
    pub fn audio_prm_set_lpass_hw_core_req(cfg: *mut clk_cfg, hw_core_id: u32, enable: u8) -> i32;
    #[link_name = "__kabi_wrap_wcd9xxx_dlkm_const_test_bit"]
    pub fn const_test_bit(nr: u64, addr: *const u64) -> bool;
    #[link_name = "__kabi_wrap_wcd9xxx_dlkm_generic_test_bit"]
    pub fn generic_test_bit(nr: u64, addr: *const u64) -> bool;
    pub fn pinctrl_lookup_state(p: *mut pinctrl, name: *const u8) -> *mut pinctrl_state;
    pub fn pinctrl_select_state(p: *mut pinctrl, s: *mut pinctrl_state) -> i32;
    pub fn snd_soc_component_update_bits(component: *mut snd_soc_component, reg: u32, mask: u32, val: u32) -> i32;
    // --- subsystem: power_clk (2 symbols) ---
    pub fn clk_hw_get_num_parents(hw: *const clk_hw) -> u32;
    pub fn devm_clk_register(dev: *mut device, hw: *mut clk_hw) -> *mut clk;
    // --- subsystem: string (3 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strcmp(arg0: *const u8, arg1: *const u8) -> i32;
    pub fn strlcat(arg0: *mut u8, arg1: *const u8, arg2: u64) -> u64;
    // --- subsystem: sync (2 symbols) ---
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (1 symbols) ---
    #[link_name = "__kabi_wrap_wcd9xxx_dlkm_usleep_range"]
    pub fn usleep_range(min: u64, max: u64);
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static mut arm64_use_ng_mappings: bool;
}
