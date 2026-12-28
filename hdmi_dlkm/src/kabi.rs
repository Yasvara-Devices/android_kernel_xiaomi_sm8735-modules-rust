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

// Kernel ABI Surface Summary (32 total, 15 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [driver    ] 5 symbols
//   [log       ] 3 symbols
//   [mm        ] 2 symbols
//   [of        ] 2 symbols
//   [other     ] 15 symbols
//   [string    ] 1 symbols
//   [sync      ] 4 symbols

extern "C" {
    // --- subsystem: driver (5 symbols) ---
    pub fn __platform_driver_register(arg0: *mut platform_driver, arg1: *mut module, mod_name: *const u8) -> i32;
    #[link_name = "__kabi_wrap_hdmi_dlkm_dev_get_drvdata"]
    pub fn dev_get_drvdata(dev: *const device) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_hdmi_dlkm_dev_name"]
    pub fn dev_name(dev: *const device) -> *const u8;
    #[link_name = "__kabi_wrap_hdmi_dlkm_dev_set_drvdata"]
    pub fn dev_set_drvdata(dev: *mut device, data: *mut core::ffi::c_void);
    pub fn platform_driver_unregister(arg0: *mut platform_driver);
    // --- subsystem: log (3 symbols) ---
    pub fn _dev_err(dev: *const device, fmt: *const u8, ...);
    pub fn _dev_printk(level: *const u8, dev: *const device, fmt: *const u8, ...);
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_hdmi_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (2 symbols) ---
    pub fn of_find_device_by_node(np: *mut device_node) -> *mut platform_device;
    pub fn of_get_parent(node: *const device_node) -> *mut device_node;
    // --- subsystem: other (15 symbols) ---
    pub fn ___ratelimit(rs: *mut ratelimit_state, func: *const u8) -> i32;
    #[link_name = "__kabi_wrap_hdmi_dlkm___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_hdmi_dlkm___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    #[link_name = "__kabi_wrap_hdmi_dlkm___roundup_pow_of_two"]
    pub fn __roundup_pow_of_two(n: u64) -> u64;
    #[link_name = "__kabi_wrap_hdmi_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn msm_ext_disp_register_audio_codec(pdev: *mut platform_device, ops: *mut msm_ext_disp_audio_codec_ops) -> i32;
    pub fn msm_ext_disp_select_audio_codec(pdev: *mut platform_device, codec: *mut msm_ext_disp_codec_id) -> i32;
    #[link_name = "__kabi_wrap_hdmi_dlkm_params_channels"]
    pub fn params_channels(p: *const snd_pcm_hw_params) -> u32;
    #[link_name = "__kabi_wrap_hdmi_dlkm_params_rate"]
    pub fn params_rate(p: *const snd_pcm_hw_params) -> u32;
    #[link_name = "__kabi_wrap_hdmi_dlkm_snd_soc_component_get_drvdata"]
    pub fn snd_soc_component_get_drvdata(c: *mut snd_soc_component) -> *mut core::ffi::c_void;
    pub fn snd_soc_info_enum_double(kcontrol: *mut snd_kcontrol, uinfo: *mut snd_ctl_elem_info) -> i32;
    pub fn snd_soc_register_component(dev: *mut device, component_driver: *const snd_soc_component_driver, dai_drv: *mut snd_soc_dai_driver, num_dai: i32) -> i32;
    #[link_name = "__kabi_wrap_hdmi_dlkm_snd_soc_set_runtime_hwparams"]
    pub fn snd_soc_set_runtime_hwparams(substream: *mut snd_pcm_substream, hw: *const snd_pcm_hardware) -> i32;
    #[link_name = "__kabi_wrap_hdmi_dlkm_snd_soc_substream_to_rtd"]
    pub fn snd_soc_substream_to_rtd(substream: *const snd_pcm_substream) -> *mut snd_soc_pcm_runtime;
    pub fn snd_soc_unregister_component_by_driver(dev: *mut device, component_driver: *const snd_soc_component_driver);
    // --- subsystem: string (1 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (4 symbols) ---
    #[link_name = "__kabi_wrap_hdmi_dlkm___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_hdmi_dlkm_mutex_destroy"]
    pub fn mutex_destroy(lock: *mut mutex);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- external kernel globals ---
    pub static mut __this_module: module;
}
