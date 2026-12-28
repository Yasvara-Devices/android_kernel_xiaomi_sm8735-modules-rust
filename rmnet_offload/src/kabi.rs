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

// Kernel ABI Surface Summary (44 total, 21 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [log       ] 1 symbols
//   [mm        ] 2 symbols
//   [net       ] 4 symbols
//   [other     ] 29 symbols
//   [qcom_ipc  ] 2 symbols
//   [string    ] 4 symbols
//   [sync      ] 2 symbols

extern "C" {
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (2 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_offload__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    // --- subsystem: net (4 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_offload_netdev_notifier_info_to_dev"]
    pub fn netdev_notifier_info_to_dev(info: *const netdev_notifier_info) -> *mut net_device;
    #[link_name = "__kabi_wrap_rmnet_offload_netdev_priv"]
    pub fn netdev_priv(dev: *const net_device) -> *mut core::ffi::c_void;
    pub fn register_netdevice_notifier(nb: *mut notifier_block) -> i32;
    pub fn unregister_netdevice_notifier(nb: *mut notifier_block) -> i32;
    // --- subsystem: other (29 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_offload_INIT_HLIST_NODE"]
    pub fn INIT_HLIST_NODE(h: *mut hlist_node);
    #[link_name = "__kabi_wrap_rmnet_offload_INIT_LIST_HEAD"]
    pub fn INIT_LIST_HEAD(list: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_offload___fswab16"]
    pub fn __fswab16(val: u16) -> u16;
    #[link_name = "__kabi_wrap_rmnet_offload___fswab32"]
    pub fn __fswab32(val: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_offload___ilog2_u32"]
    pub fn __ilog2_u32(n: u32) -> i32;
    #[link_name = "__kabi_wrap_rmnet_offload___ilog2_u64"]
    pub fn __ilog2_u64(n: u64) -> i32;
    #[link_name = "__kabi_wrap_rmnet_offload_hash_32"]
    pub fn hash_32(val: u32, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_offload_hash_64_generic"]
    pub fn hash_64_generic(val: u64, bits: u32) -> u32;
    #[link_name = "__kabi_wrap_rmnet_offload_hash_del"]
    pub fn hash_del(node: *mut hlist_node);
    #[link_name = "__kabi_wrap_rmnet_offload_hlist_add_head"]
    pub fn hlist_add_head(n: *mut hlist_node, h: *mut hlist_head);
    #[link_name = "__kabi_wrap_rmnet_offload_jhash2"]
    pub fn jhash2(k: *const u32, length: u32, initval: u32) -> u32;
    pub fn kstrtoull(s: *const u8, base: u32, res: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_rmnet_offload_list_add_tail"]
    pub fn list_add_tail(new: *mut list_head, head: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_offload_list_del_init"]
    pub fn list_del_init(entry: *mut list_head);
    #[link_name = "__kabi_wrap_rmnet_offload_list_is_head"]
    pub fn list_is_head(list: *const list_head, head: *const list_head) -> i32;
    #[link_name = "__kabi_wrap_rmnet_offload_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn param_get_ullong(buffer: *mut u8, kp: *const kernel_param) -> i32;
    #[link_name = "__kabi_wrap_rmnet_offload_rmnet_frag_data_ptr"]
    pub fn rmnet_frag_data_ptr(frag_desc: *mut rmnet_frag_descriptor) -> *mut core::ffi::c_void;
    pub fn rmnet_frag_deliver(frag_desc: *mut rmnet_frag_descriptor, port: *mut rmnet_port);
    pub fn rmnet_frag_descriptor_add_frags_from(to: *mut rmnet_frag_descriptor, from: *mut rmnet_frag_descriptor, off: u32, len: u32) -> i32;
    pub fn rmnet_frag_header_ptr(frag_desc: *mut rmnet_frag_descriptor, off: u32, len: u32, buf: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    pub fn rmnet_frag_ipv6_skip_exthdr(frag_desc: *mut rmnet_frag_descriptor, start: i32, nexthdrp: *mut u8, frag_offp: *mut u16, frag_hdrp: *mut bool) -> i32;
    pub fn rmnet_get_port(real_dev: *mut net_device) -> *mut rmnet_port;
    pub fn rmnet_map_dl_ind_deregister(port: *mut rmnet_port, dl_ind: *mut rmnet_map_dl_ind) -> i32;
    pub fn rmnet_map_dl_ind_register(port: *mut rmnet_port, dl_ind: *mut rmnet_map_dl_ind) -> i32;
    pub fn rmnet_module_hook_register(info: *const rmnet_module_hook_register_info, hook_count: i32);
    pub fn rmnet_module_hook_unregister_no_sync(info: *const rmnet_module_hook_register_info, hook_count: i32);
    pub fn rmnet_recycle_frag_descriptor(frag_desc: *mut rmnet_frag_descriptor, port: *mut rmnet_port);
    pub fn synchronize_rcu();
    // --- subsystem: qcom_ipc (2 symbols) ---
    pub fn qmi_rmnet_ps_ind_deregister(port: *mut core::ffi::c_void, ps_ind: *mut qmi_rmnet_ps_ind) -> i32;
    pub fn qmi_rmnet_ps_ind_register(port: *mut core::ffi::c_void, ps_ind: *mut qmi_rmnet_ps_ind) -> i32;
    // --- subsystem: string (4 symbols) ---
    pub fn memcmp(arg0: *const core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> i32;
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    pub fn strncmp(arg0: *const u8, arg1: *const u8, arg2: u64) -> i32;
    // --- subsystem: sync (2 symbols) ---
    #[link_name = "__kabi_wrap_rmnet_offload_spin_lock_bh"]
    pub fn spin_lock_bh(lock: *mut spinlock);
    #[link_name = "__kabi_wrap_rmnet_offload_spin_unlock_bh"]
    pub fn spin_unlock_bh(lock: *mut spinlock);
    // --- external kernel globals ---
    pub static mut __this_module: module;
    pub static param_array_ops: kernel_param_ops;
    pub static param_ops_charp: kernel_param_ops;
    pub static param_ops_ullong: kernel_param_ops;
}
