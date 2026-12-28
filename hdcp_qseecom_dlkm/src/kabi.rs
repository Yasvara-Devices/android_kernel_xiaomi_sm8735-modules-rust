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

// Kernel ABI Surface Summary (43 total, 27 static-inline wrappers in kabi_glue.c, 0 asm helpers):
//   [log       ] 1 symbols
//   [mm        ] 4 symbols
//   [of        ] 2 symbols
//   [other     ] 31 symbols
//   [string    ] 2 symbols
//   [sync      ] 2 symbols
//   [time      ] 1 symbols

extern "C" {
    // --- subsystem: log (1 symbols) ---
    pub fn _printk(fmt: *const u8, ...) -> i32;
    // --- subsystem: mm (4 symbols) ---
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm__kmalloc_noprof"]
    pub fn _kmalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm__kzalloc_noprof"]
    pub fn _kzalloc_noprof(size: u64, flags: u32, token: kmalloc_token_t) -> *mut core::ffi::c_void;
    pub fn kfree(objp: *const core::ffi::c_void);
    pub fn kfree_sensitive(objp: *const core::ffi::c_void);
    // --- subsystem: of (2 symbols) ---
    pub fn of_find_compatible_node(from: *mut device_node, r#type: *const u8, compat: *const u8) -> *mut device_node;
    pub fn of_property_read_bool(np: *const device_node, propname: *const u8) -> bool;
    // --- subsystem: other (31 symbols) ---
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_IAppController_getAppObject"]
    pub fn IAppController_getAppObject(__kw_self: Object, obj_ptr: *mut Object) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_IAppLoader_loadFromBuffer"]
    pub fn IAppLoader_loadFromBuffer(__kw_self: Object, appElf_ptr: *const core::ffi::c_void, appElf_len: u64, appController_ptr: *mut Object) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_IClientEnv_open"]
    pub fn IClientEnv_open(__kw_self: Object, uid_val: u32, obj_ptr: *mut Object) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_Object_replace"]
    pub fn Object_replace(loc: *mut Object, objNew: Object);
    pub fn firmware_request_from_smcinvoke(appname: *const u8, fw_size: *mut u64, shm: *mut qtee_shm) -> *mut u8;
    pub fn get_client_env_object(clientEnvObj: *mut Object) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp1_ops_notify_topology_change"]
    pub fn hdcp1_ops_notify_topology_change(__kw_self: Object) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp1_set_encryption"]
    pub fn hdcp1_set_encryption(__kw_self: Object, enable_val: u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp1_set_key"]
    pub fn hdcp1_set_key(__kw_self: Object, ksv_ptr: *mut core::ffi::c_void, ksv_len: u64, ksv_lenout: *mut u64) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp1_verify"]
    pub fn hdcp1_verify(__kw_self: Object, deviceType_val: u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_deinit"]
    pub fn hdcp2p2_deinit(__kw_self: Object) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_force_encryption"]
    pub fn hdcp2p2_force_encryption(__kw_self: Object, ctxhandle_val: u32, enable_val: u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_init"]
    pub fn hdcp2p2_init(__kw_self: Object, clientVersion_val: u32, appversion_ptr: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_query_stream_type"]
    pub fn hdcp2p2_query_stream_type(__kw_self: Object, ctxhandle_val: u32, resMsg_ptr: *mut core::ffi::c_void, resMsg_len: u64, resMsg_lenout: *mut u64, timeout_ptr: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_rcvd_msg"]
    pub fn hdcp2p2_rcvd_msg(__kw_self: Object, reqMsg_ptr: *const core::ffi::c_void, reqMsg_len: u64, ctxhandle_val: u32, resMsg_ptr: *mut core::ffi::c_void, resMsg_len: u64, resMsg_lenout: *mut u64, timeout_ptr: *mut u32, flag_ptr: *mut u32, state_ptr: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_send_timeout"]
    pub fn hdcp2p2_send_timeout(__kw_self: Object, ctxhandle_val: u32, resMsg_ptr: *mut core::ffi::c_void, resMsg_len: u64, resMsg_lenout: *mut u64, timeout_ptr: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_session_close_stream"]
    pub fn hdcp2p2_session_close_stream(__kw_self: Object, sessionid_val: u32, streamId_val: u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_session_deinit"]
    pub fn hdcp2p2_session_deinit(__kw_self: Object, sessionId_val: u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_session_init"]
    pub fn hdcp2p2_session_init(__kw_self: Object, deviceId_val: u32, sessionId_ptr: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_session_open_stream"]
    pub fn hdcp2p2_session_open_stream(__kw_self: Object, sessionid_val: u32, vcpayloadid_val: u32, stream_number_val: u32, streamMediaType_val: u32, resStreamId_ptr: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_set_hw_key"]
    pub fn hdcp2p2_set_hw_key(__kw_self: Object, ctxhandle_val: u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_start_auth"]
    pub fn hdcp2p2_start_auth(__kw_self: Object, ctxhandle_val: u32, resMsg_ptr: *mut core::ffi::c_void, resMsg_len: u64, resMsg_lenout: *mut u64, timeout_ptr: *mut u32, flag_ptr: *mut u32, tzctxhandle_ptr: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_tx_deinit"]
    pub fn hdcp2p2_tx_deinit(__kw_self: Object, ctxhandle_val: u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_tx_init"]
    pub fn hdcp2p2_tx_init(__kw_self: Object, sessionid_val: u32, ctxhandle_ptr: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_verify_key"]
    pub fn hdcp2p2_verify_key(__kw_self: Object) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_version"]
    pub fn hdcp2p2_version(__kw_self: Object, appversion_ptr: *mut u32) -> i32;
    #[link_name = "__kabi_wrap_hdcp_qseecom_dlkm_mem_alloc_profiling_enabled"]
    pub fn mem_alloc_profiling_enabled() -> bool;
    pub fn qseecom_send_command(handle: *mut qseecom_handle, send_buf: *mut core::ffi::c_void, sbuf_len: u32, resp_buf: *mut core::ffi::c_void, rbuf_len: u32) -> i32;
    pub fn qseecom_shutdown_app(handle: *mut *mut qseecom_handle) -> i32;
    pub fn qseecom_start_app(handle: *mut *mut qseecom_handle, app_name: *mut u8, size: u32) -> i32;
    pub fn qtee_shmbridge_free_shm(shm: *mut qtee_shm);
    // --- subsystem: string (2 symbols) ---
    pub fn memcpy(arg0: *mut core::ffi::c_void, arg1: *const core::ffi::c_void, arg2: u64) -> *mut core::ffi::c_void;
    pub fn memset(arg0: *mut core::ffi::c_void, arg1: i32, arg2: u64) -> *mut core::ffi::c_void;
    // --- subsystem: sync (2 symbols) ---
    pub fn mutex_lock(lock: *mut mutex);
    pub fn mutex_unlock(lock: *mut mutex);
    // --- subsystem: time (1 symbols) ---
    pub fn msleep(msecs: u32);
}
