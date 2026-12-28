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

// Kernel ABI Surface Summary (9 total, 4 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [log       ] 1 symbols
//   [mm        ] 2 symbols
//   [of        ] 2 symbols
//   [other     ] 3 symbols
//   [qcom_ipc  ] 1 symbols

extern "C" {
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_typec_analog_acc_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: of (2 symbols) ---
    #[link_name = "__kabi_wrap_typec_analog_acc_dlkm_of_node_put"]
    pub fn of_node_put(node: *mut device_node);
    #[link_name = "__kabi_wrap_typec_analog_acc_dlkm_of_parse_phandle"]
    pub fn of_parse_phandle(np: *const device_node, phandle_name: *const u8, index: i32) -> *mut device_node;
    // --- subsystem: other (3 symbols) ---
    #[link_name = "__kabi_wrap_typec_analog_acc_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn snd_soc_card_jack_new(card: *mut snd_soc_card, id: *const u8, r#type: i32, jack: *mut snd_soc_jack) -> i32;
    pub fn snd_soc_jack_report(jack: *mut snd_soc_jack, status: i32, mask: i32);
    // --- subsystem: qcom_ipc (1 symbols) ---
    pub fn fsa4480_reg_notifier(nb: *mut notifier_block, node: *mut device_node) -> i32;
}
