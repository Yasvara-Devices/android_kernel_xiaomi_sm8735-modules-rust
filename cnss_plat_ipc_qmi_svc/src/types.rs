// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum cnss_plat_ipc_qmi_client_id_v01
pub const CNSS_PLAT_IPC_QMI_CLIENT_ID_MIN_VAL_V01: i32 = -2147483648 as i32;
pub const CNSS_PLAT_IPC_BT_QMI_CLIENT_V01: i32 = 0 as i32;
pub const CNSS_PLAT_IPC_DAEMON_QMI_CLIENT_V01: i32 = 1 as i32;
pub const CNSS_PLAT_IPC_QMI_CLIENT_ID_MAX_VAL_V01: i32 = 2147483647 as i32;

// enum qmi_array_type
pub const NO_ARRAY: u32 = 0 as u32;
pub const STATIC_ARRAY: u32 = 1 as u32;
pub const VAR_LEN_ARRAY: u32 = 2 as u32;

// enum qmi_elem_type
pub const QMI_EOTI: u32 = 0 as u32;
pub const QMI_OPT_FLAG: u32 = 1 as u32;
pub const QMI_DATA_LEN: u32 = 2 as u32;
pub const QMI_UNSIGNED_1_BYTE: u32 = 3 as u32;
pub const QMI_UNSIGNED_2_BYTE: u32 = 4 as u32;
pub const QMI_UNSIGNED_4_BYTE: u32 = 5 as u32;
pub const QMI_UNSIGNED_8_BYTE: u32 = 6 as u32;
pub const QMI_SIGNED_2_BYTE_ENUM: u32 = 7 as u32;
pub const QMI_SIGNED_4_BYTE_ENUM: u32 = 8 as u32;
pub const QMI_STRUCT: u32 = 9 as u32;
pub const QMI_STRING: u32 = 10 as u32;

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __va_list {
    _pad_0: [u8; 32],
}
unsafe impl Sync for __va_list {}
const _: [(); 32] = [(); core::mem::size_of::<__va_list>()];
const _: [(); 8] = [(); core::mem::align_of::<__va_list>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic64_t {
    pub counter: i64, // offset=0
}
unsafe impl Sync for atomic64_t {}
const _: [(); 8] = [(); core::mem::size_of::<atomic64_t>()];
const _: [(); 8] = [(); core::mem::align_of::<atomic64_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic64_t, counter)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct atomic_t {
    _pad_0: [u8; 4],
}
unsafe impl Sync for atomic_t {}
const _: [(); 4] = [(); core::mem::size_of::<atomic_t>()];
const _: [(); 4] = [(); core::mem::align_of::<atomic_t>()];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_daemon_config {
    pub initialized: u8, // offset=0
    pub dms_mac_addr_supported: u8, // offset=1
    pub qdss_hw_trace_override: u8, // offset=2
    _pad_0: [u8; 1],
    pub cal_file_available_bitmask: u32, // offset=4
}
unsafe impl Sync for cnss_plat_ipc_daemon_config {}
const _: [(); 8] = [(); core::mem::size_of::<cnss_plat_ipc_daemon_config>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_plat_ipc_daemon_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_daemon_config, initialized)];
const _: [(); 1] = [(); core::mem::offset_of!(cnss_plat_ipc_daemon_config, dms_mac_addr_supported)];
const _: [(); 2] = [(); core::mem::offset_of!(cnss_plat_ipc_daemon_config, qdss_hw_trace_override)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_plat_ipc_daemon_config, cal_file_available_bitmask)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_file_data {
    pub name: *mut u8, // offset=0
    pub buf: *mut u8, // offset=8
    pub id: u32, // offset=16
    pub buf_size: u32, // offset=20
    pub file_size: u32, // offset=24
    pub seg_index: u32, // offset=28
    pub seg_len: u32, // offset=32
    pub end: u32, // offset=36
    pub complete: completion, // offset=40
    pub timeout: atomic_t, // offset=72
    _pad_0: [u8; 4],
    pub rddm_seg: *mut *mut u8, // offset=80
    pub rddm_entries: u32, // offset=88
    pub rddm_seg_len: u32, // offset=92
}
unsafe impl Sync for cnss_plat_ipc_file_data {}
const _: [(); 96] = [(); core::mem::size_of::<cnss_plat_ipc_file_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_plat_ipc_file_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, name)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, buf)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, id)];
const _: [(); 20] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, buf_size)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, file_size)];
const _: [(); 28] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, seg_index)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, seg_len)];
const _: [(); 36] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, end)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, complete)];
const _: [(); 72] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, timeout)];
const _: [(); 80] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, rddm_seg)];
const _: [(); 88] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, rddm_entries)];
const _: [(); 92] = [(); core::mem::offset_of!(cnss_plat_ipc_file_data, rddm_seg_len)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_qmi_client_ctx {
    pub client_sq: sockaddr_qrtr, // offset=0
    pub client_connected: bool, // offset=12
    _pad_0: [u8; 3],
    pub connection_update_cb: [Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool)>; 1], // offset=16
    pub cb_ctx: [*mut core::ffi::c_void; 1], // offset=24
    pub num_user: u32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for cnss_plat_ipc_qmi_client_ctx {}
const _: [(); 40] = [(); core::mem::size_of::<cnss_plat_ipc_qmi_client_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_plat_ipc_qmi_client_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_client_ctx, client_sq)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_client_ctx, client_connected)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_client_ctx, connection_update_cb)];
const _: [(); 24] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_client_ctx, cb_ctx)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_client_ctx, num_user)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_qmi_file_download_ind_msg_v01 {
    pub file_name: [u8; 33], // offset=0
    _pad_0: [u8; 3],
    pub file_id: u32, // offset=36
}
unsafe impl Sync for cnss_plat_ipc_qmi_file_download_ind_msg_v01 {}
const _: [(); 40] = [(); core::mem::size_of::<cnss_plat_ipc_qmi_file_download_ind_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_plat_ipc_qmi_file_download_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_download_ind_msg_v01, file_name)];
const _: [(); 36] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_download_ind_msg_v01, file_id)];

// module-local | clang sizeof=61460 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_qmi_file_download_req_msg_v01 {
    pub file_id: u32, // offset=0
    pub file_size: u32, // offset=4
    pub end: u8, // offset=8
    _pad_0: [u8; 3],
    pub seg_index: u32, // offset=12
    pub seg_buf_len: u32, // offset=16
    pub seg_buf: [u8; 61440], // offset=20
}
unsafe impl Sync for cnss_plat_ipc_qmi_file_download_req_msg_v01 {}
const _: [(); 61460] = [(); core::mem::size_of::<cnss_plat_ipc_qmi_file_download_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_plat_ipc_qmi_file_download_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_download_req_msg_v01, file_id)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_download_req_msg_v01, file_size)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_download_req_msg_v01, end)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_download_req_msg_v01, seg_index)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_download_req_msg_v01, seg_buf_len)];
const _: [(); 20] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_download_req_msg_v01, seg_buf)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_qmi_file_download_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub file_id: u32, // offset=4
    pub seg_index: u32, // offset=8
}
unsafe impl Sync for cnss_plat_ipc_qmi_file_download_resp_msg_v01 {}
const _: [(); 12] = [(); core::mem::size_of::<cnss_plat_ipc_qmi_file_download_resp_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_plat_ipc_qmi_file_download_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_download_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_download_resp_msg_v01, file_id)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_download_resp_msg_v01, seg_index)];

// module-local | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_qmi_file_upload_ind_msg_v01 {
    pub file_name: [u8; 33], // offset=0
    _pad_0: [u8; 3],
    pub file_id: u32, // offset=36
    pub file_size: u32, // offset=40
}
unsafe impl Sync for cnss_plat_ipc_qmi_file_upload_ind_msg_v01 {}
const _: [(); 44] = [(); core::mem::size_of::<cnss_plat_ipc_qmi_file_upload_ind_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_plat_ipc_qmi_file_upload_ind_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_upload_ind_msg_v01, file_name)];
const _: [(); 36] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_upload_ind_msg_v01, file_id)];
const _: [(); 40] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_upload_ind_msg_v01, file_size)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_qmi_file_upload_req_msg_v01 {
    pub file_id: u32, // offset=0
    pub seg_index: u32, // offset=4
}
unsafe impl Sync for cnss_plat_ipc_qmi_file_upload_req_msg_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<cnss_plat_ipc_qmi_file_upload_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_plat_ipc_qmi_file_upload_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_upload_req_msg_v01, file_id)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_upload_req_msg_v01, seg_index)];

// module-local | clang sizeof=61460 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_qmi_file_upload_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    pub file_id: u32, // offset=4
    pub end: u8, // offset=8
    _pad_0: [u8; 3],
    pub seg_index: u32, // offset=12
    pub seg_buf_len: u32, // offset=16
    pub seg_buf: [u8; 61440], // offset=20
}
unsafe impl Sync for cnss_plat_ipc_qmi_file_upload_resp_msg_v01 {}
const _: [(); 61460] = [(); core::mem::size_of::<cnss_plat_ipc_qmi_file_upload_resp_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_plat_ipc_qmi_file_upload_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_upload_resp_msg_v01, resp)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_upload_resp_msg_v01, file_id)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_upload_resp_msg_v01, end)];
const _: [(); 12] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_upload_resp_msg_v01, seg_index)];
const _: [(); 16] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_upload_resp_msg_v01, seg_buf_len)];
const _: [(); 20] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_file_upload_resp_msg_v01, seg_buf)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_qmi_init_setup_req_msg_v01 {
    pub dms_mac_addr_supported: u8, // offset=0
    pub qdss_hw_trace_override: u8, // offset=1
    _pad_0: [u8; 2],
    pub cal_file_available_bitmask: u32, // offset=4
}
unsafe impl Sync for cnss_plat_ipc_qmi_init_setup_req_msg_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<cnss_plat_ipc_qmi_init_setup_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_plat_ipc_qmi_init_setup_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_init_setup_req_msg_v01, dms_mac_addr_supported)];
const _: [(); 1] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_init_setup_req_msg_v01, qdss_hw_trace_override)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_init_setup_req_msg_v01, cal_file_available_bitmask)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_qmi_init_setup_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
    _pad_0: [u8; 4],
    pub drv_status: u64, // offset=8
}
unsafe impl Sync for cnss_plat_ipc_qmi_init_setup_resp_msg_v01 {}
const _: [(); 16] = [(); core::mem::size_of::<cnss_plat_ipc_qmi_init_setup_resp_msg_v01>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_plat_ipc_qmi_init_setup_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_init_setup_resp_msg_v01, resp)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_init_setup_resp_msg_v01, drv_status)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_qmi_reg_client_req_msg_v01 {
    pub client_id_valid: u8, // offset=0
    _pad_0: [u8; 3],
    pub client_id: i32, // offset=4
}
unsafe impl Sync for cnss_plat_ipc_qmi_reg_client_req_msg_v01 {}
const _: [(); 8] = [(); core::mem::size_of::<cnss_plat_ipc_qmi_reg_client_req_msg_v01>()];
const _: [(); 4] = [(); core::mem::align_of::<cnss_plat_ipc_qmi_reg_client_req_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_reg_client_req_msg_v01, client_id_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_reg_client_req_msg_v01, client_id)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_qmi_reg_client_resp_msg_v01 {
    pub resp: qmi_response_type_v01, // offset=0
}
unsafe impl Sync for cnss_plat_ipc_qmi_reg_client_resp_msg_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<cnss_plat_ipc_qmi_reg_client_resp_msg_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<cnss_plat_ipc_qmi_reg_client_resp_msg_v01>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_reg_client_resp_msg_v01, resp)];

// module-local | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cnss_plat_ipc_qmi_svc_ctx {
    pub svc_hdl: *mut qmi_handle, // offset=0
    pub file_idr: idr, // offset=8
    pub file_idr_lock: mutex, // offset=32
    pub qmi_client_ctx: [cnss_plat_ipc_qmi_client_ctx; 2], // offset=56
}
unsafe impl Sync for cnss_plat_ipc_qmi_svc_ctx {}
const _: [(); 136] = [(); core::mem::size_of::<cnss_plat_ipc_qmi_svc_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<cnss_plat_ipc_qmi_svc_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_svc_ctx, svc_hdl)];
const _: [(); 8] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_svc_ctx, file_idr)];
const _: [(); 32] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_svc_ctx, file_idr_lock)];
const _: [(); 56] = [(); core::mem::offset_of!(cnss_plat_ipc_qmi_svc_ctx, qmi_client_ctx)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct idr {
    _pad_0: [u8; 24],
}
unsafe impl Sync for idr {}
const _: [(); 24] = [(); core::mem::size_of::<idr>()];
const _: [(); 8] = [(); core::mem::align_of::<idr>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct list_head {
    pub next: *mut list_head, // offset=0
    pub prev: *mut list_head, // offset=8
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];
const _: [(); 8] = [(); core::mem::offset_of!(list_head, prev)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_elem_info {
    pub data_type: u32, // offset=0
    pub elem_len: u32, // offset=4
    pub elem_size: u32, // offset=8
    pub array_type: u32, // offset=12
    pub tlv_type: u8, // offset=16
    _pad_0: [u8; 3],
    pub offset: u32, // offset=20
    pub ei_array: *const qmi_elem_info, // offset=24
}
unsafe impl Sync for qmi_elem_info {}
const _: [(); 32] = [(); core::mem::size_of::<qmi_elem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_elem_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_elem_info, data_type)];
const _: [(); 4] = [(); core::mem::offset_of!(qmi_elem_info, elem_len)];
const _: [(); 8] = [(); core::mem::offset_of!(qmi_elem_info, elem_size)];
const _: [(); 12] = [(); core::mem::offset_of!(qmi_elem_info, array_type)];
const _: [(); 16] = [(); core::mem::offset_of!(qmi_elem_info, tlv_type)];
const _: [(); 20] = [(); core::mem::offset_of!(qmi_elem_info, offset)];
const _: [(); 24] = [(); core::mem::offset_of!(qmi_elem_info, ei_array)];

// kernel-abi | clang sizeof=264 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qmi_handle {
    _pad_0: [u8; 264],
}
unsafe impl Sync for qmi_handle {}
const _: [(); 264] = [(); core::mem::size_of::<qmi_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_handle>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_msg_handler {
    pub r#type: u32, // offset=0
    pub msg_id: u32, // offset=4
    pub ei: *const qmi_elem_info, // offset=8
    pub decoded_size: u64, // offset=16
    pub r#fn: Option<unsafe extern "C" fn(*mut qmi_handle, *mut sockaddr_qrtr, *mut qmi_txn, *const core::ffi::c_void)>, // offset=24
}
unsafe impl Sync for qmi_msg_handler {}
const _: [(); 32] = [(); core::mem::size_of::<qmi_msg_handler>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_msg_handler>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmi_msg_handler, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(qmi_msg_handler, msg_id)];
const _: [(); 8] = [(); core::mem::offset_of!(qmi_msg_handler, ei)];
const _: [(); 16] = [(); core::mem::offset_of!(qmi_msg_handler, decoded_size)];
const _: [(); 24] = [(); core::mem::offset_of!(qmi_msg_handler, r#fn)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmi_ops {
    _pad_0: [u8; 32],
    pub bye: Option<unsafe extern "C" fn(*mut qmi_handle, u32)>, // offset=32
    pub del_client: Option<unsafe extern "C" fn(*mut qmi_handle, u32, u32)>, // offset=40
}
unsafe impl Sync for qmi_ops {}
const _: [(); 48] = [(); core::mem::size_of::<qmi_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_ops>()];
const _: [(); 32] = [(); core::mem::offset_of!(qmi_ops, bye)];
const _: [(); 40] = [(); core::mem::offset_of!(qmi_ops, del_client)];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct qmi_response_type_v01 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for qmi_response_type_v01 {}
const _: [(); 4] = [(); core::mem::size_of::<qmi_response_type_v01>()];
const _: [(); 2] = [(); core::mem::align_of::<qmi_response_type_v01>()];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct qmi_txn {
    _pad_0: [u8; 72],
}
unsafe impl Sync for qmi_txn {}
const _: [(); 72] = [(); core::mem::size_of::<qmi_txn>()];
const _: [(); 8] = [(); core::mem::align_of::<qmi_txn>()];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sockaddr_qrtr {
    pub sq_family: u16, // offset=0
    _pad_0: [u8; 2],
    pub sq_node: u32, // offset=4
    pub sq_port: u32, // offset=8
}
unsafe impl Sync for sockaddr_qrtr {}
const _: [(); 12] = [(); core::mem::size_of::<sockaddr_qrtr>()];
const _: [(); 4] = [(); core::mem::align_of::<sockaddr_qrtr>()];
const _: [(); 0] = [(); core::mem::offset_of!(sockaddr_qrtr, sq_family)];
const _: [(); 4] = [(); core::mem::offset_of!(sockaddr_qrtr, sq_node)];
const _: [(); 8] = [(); core::mem::offset_of!(sockaddr_qrtr, sq_port)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 1816],
    pub comm: [u8; 16], // offset=1816
    _pad_1: [u8; 2136],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 1816] = [(); core::mem::offset_of!(task_struct, comm)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct va_format {
    pub fmt: *const u8, // offset=0
    pub va: *mut __va_list, // offset=8
}
unsafe impl Sync for va_format {}
const _: [(); 16] = [(); core::mem::size_of::<va_format>()];
const _: [(); 8] = [(); core::mem::align_of::<va_format>()];
const _: [(); 0] = [(); core::mem::offset_of!(va_format, fmt)];
const _: [(); 8] = [(); core::mem::offset_of!(va_format, va)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct work_struct {
    pub data: atomic64_t, // offset=0
    pub entry: list_head, // offset=8
    pub func: Option<unsafe extern "C" fn(*mut work_struct)>, // offset=24
}
unsafe impl Sync for work_struct {}
const _: [(); 32] = [(); core::mem::size_of::<work_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<work_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(work_struct, data)];
const _: [(); 8] = [(); core::mem::offset_of!(work_struct, entry)];
const _: [(); 24] = [(); core::mem::offset_of!(work_struct, func)];

