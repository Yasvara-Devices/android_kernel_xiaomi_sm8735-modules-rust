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

// Kernel ABI Surface Summary (39 total, 11 static-inline wrappers in kabi_glue.c, 2 asm helpers):
//   [irq_work  ] 2 symbols
//   [log       ] 2 symbols
//   [mm        ] 4 symbols
//   [of        ] 2 symbols
//   [other     ] 15 symbols
//   [qcom_ipc  ] 5 symbols
//   [string    ] 1 symbols
//   [sync      ] 7 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: irq_work (2 symbols) ---
    pub fn cancel_work_sync(work: *mut work_struct) -> bool;
    #[link_name = "__kabi_wrap_cnss_plat_ipc_qmi_svc_schedule_work"]
    pub fn schedule_work(work: *mut work_struct) -> bool;
    // --- subsystem: log (2 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    pub fn scnprintf(buf: *mut u8, size: u64, fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (4 symbols) ---
    #[link_name = "__kabi_wrap_cnss_plat_ipc_qmi_svc__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_cnss_plat_ipc_qmi_svc__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn vfree(addr: *const core::ffi::c_void);
    // --- subsystem: of (2 symbols) ---
    pub fn of_device_is_available(device: *const device_node) -> bool;
    pub fn of_find_node_with_property(from: *mut device_node, prop_name: *const u8) -> *mut device_node;
    // --- subsystem: other (15 symbols) ---
    pub fn __compiletime_assert_475();
    #[link_name = "__kabi_wrap_cnss_plat_ipc_qmi_svc_get_current"]
    pub fn get_current() -> *mut task_struct;
    pub fn idr_alloc_cyclic(arg0: *mut idr, ptr: *mut core::ffi::c_void, start: i32, end: i32, arg4: u32) -> i32;
    pub fn idr_destroy(arg0: *mut idr);
    pub fn idr_find(arg0: *const idr, id: u64) -> *mut core::ffi::c_void;
    pub fn idr_get_next(arg0: *mut idr, nextid: *mut i32) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_cnss_plat_ipc_qmi_svc_idr_init"]
    pub fn idr_init(idr: *mut idr);
    pub fn idr_remove(arg0: *mut idr, id: u64) -> *mut core::ffi::c_void;
    pub fn ipc_log_context_create(max_num_pages: i32, modname: *const u8, feature_version: u32) -> *mut core::ffi::c_void;
    pub fn ipc_log_context_destroy(ctxt: *mut core::ffi::c_void) -> i32;
    pub fn ipc_log_string(ilctxt: *mut core::ffi::c_void, fmt: *const u8, ...) -> i32;
    #[link_name = "__kabi_wrap_cnss_plat_ipc_qmi_svc_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    #[link_name = "__kabi_wrap_cnss_plat_ipc_qmi_svc_msecs_to_jiffies"]
    pub fn msecs_to_jiffies(m: u32) -> u64;
    #[link_name = "__kabi_wrap_cnss_plat_ipc_qmi_svc_preempt_count"]
    pub fn preempt_count() -> i32;
    pub fn vzalloc_noprof(size: u64) -> *mut core::ffi::c_void;
    // --- subsystem: qcom_ipc (5 symbols) ---
    pub fn qmi_add_server(qmi: *mut qmi_handle, service: u32, version: u32, instance: u32) -> i32;
    pub fn qmi_handle_init(qmi: *mut qmi_handle, max_msg_len: u64, ops: *const qmi_ops, handlers: *const qmi_msg_handler) -> i32;
    pub fn qmi_handle_release(qmi: *mut qmi_handle);
    pub fn qmi_send_indication(qmi: *mut qmi_handle, sq: *mut sockaddr_qrtr, msg_id: i32, len: u64, ei: *const qmi_elem_info, c_struct: *const core::ffi::c_void) -> i64;
    pub fn qmi_send_response(qmi: *mut qmi_handle, sq: *mut sockaddr_qrtr, txn: *mut qmi_txn, msg_id: i32, len: u64, ei: *const qmi_elem_info, c_struct: *const core::ffi::c_void) -> i64;
    // --- subsystem: string (1 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (7 symbols) ---
    #[link_name = "__kabi_wrap_cnss_plat_ipc_qmi_svc___mutex_init"]
    pub fn __mutex_init(lock: *mut mutex, name: *const u8, key: *mut lock_class_key);
    #[link_name = "__kabi_wrap_cnss_plat_ipc_qmi_svc_atomic_read"]
    pub fn atomic_read(v: *const atomic_t) -> i32;
    #[link_name = "__kabi_wrap_cnss_plat_ipc_qmi_svc_atomic_set"]
    pub fn atomic_set(v: *mut atomic_t, i: i32);
    pub fn complete(arg0: *mut completion);
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    pub fn wait_for_completion_timeout(x: *mut completion, timeout: u64) -> u64;
    // --- subsystem: time (1 symbols) ---
    pub fn msleep(msecs: u32);
    // --- auto-extracted inline-asm helpers (kabi_glue.c) ---
    pub fn __kabi_asm_cnss_plat_ipc_qmi_svc_cnss_plat_ipc_qmi_1();
    pub fn __kabi_asm_cnss_plat_ipc_qmi_svc_cnss_plat_ipc_qmi_2();
    // --- external kernel globals ---
    pub static qmi_response_type_v01_ei: [qmi_elem_info; 0];
}
