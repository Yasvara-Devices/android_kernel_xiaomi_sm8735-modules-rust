// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_securemsm_kernel_hdcp_hdcp_qseecom_c_122_1_
pub const hdcp_cmd_tx_init: u32 = 4097 as u32;
pub const hdcp_cmd_tx_init_v1: u32 = 4097 as u32;
pub const hdcp_cmd_tx_deinit: u32 = 4098 as u32;
pub const hdcp_cmd_rcvd_msg: u32 = 4099 as u32;
pub const hdcp_cmd_send_timeout: u32 = 4100 as u32;
pub const hdcp_cmd_set_hw_key: u32 = 4101 as u32;
pub const hdcp_cmd_query_stream_type: u32 = 4102 as u32;
pub const hdcp_cmd_init_v1: u32 = 4107 as u32;
pub const hdcp_cmd_init: u32 = 4107 as u32;
pub const hdcp_cmd_deinit: u32 = 4108 as u32;
pub const hdcp_cmd_version: u32 = 4110 as u32;
pub const hdcp_cmd_verify_key: u32 = 4111 as u32;
pub const hdcp_cmd_session_init: u32 = 4112 as u32;
pub const hdcp_cmd_session_deinit: u32 = 4113 as u32;
pub const hdcp_cmd_start_auth: u32 = 4114 as u32;
pub const hdcp_cmd_session_open_stream: u32 = 4116 as u32;
pub const hdcp_cmd_session_close_stream: u32 = 4117 as u32;
pub const hdcp_cmd_force_encryption: u32 = 4118 as u32;

// enum hdcp2_app_cmd
pub const HDCP2_CMD_START: u32 = 0 as u32;
pub const HDCP2_CMD_START_AUTH: u32 = 1 as u32;
pub const HDCP2_CMD_STOP: u32 = 2 as u32;
pub const HDCP2_CMD_PROCESS_MSG: u32 = 3 as u32;
pub const HDCP2_CMD_TIMEOUT: u32 = 4 as u32;
pub const HDCP2_CMD_EN_ENCRYPTION: u32 = 5 as u32;
pub const HDCP2_CMD_QUERY_STREAM: u32 = 6 as u32;

// enum hdcp_state
pub const HDCP_STATE_INIT: u32 = 0 as u32;
pub const HDCP_STATE_APP_LOADED: u32 = 1 as u32;
pub const HDCP_STATE_SESSION_INIT: u32 = 2 as u32;
pub const HDCP_STATE_TXMTR_INIT: u32 = 4 as u32;
pub const HDCP_STATE_AUTHENTICATED: u32 = 8 as u32;
pub const HDCP_STATE_ERROR: u32 = 16 as u32;

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Object {
    pub invoke: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>, // offset=0
    pub context: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for Object {}
const _: [(); 16] = [(); core::mem::size_of::<Object>()];
const _: [(); 8] = [(); core::mem::align_of::<Object>()];
const _: [(); 0] = [(); core::mem::offset_of!(Object, invoke)];
const _: [(); 8] = [(); core::mem::offset_of!(Object, context)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union ObjectArg {
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for ObjectArg {}
const _: [(); 16] = [(); core::mem::size_of::<ObjectArg>()];
const _: [(); 8] = [(); core::mem::align_of::<ObjectArg>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_8edb91cd69fe {
    pub val: atomic_t,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_8edb91cd69fe {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_8edb91cd69fe>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_8edb91cd69fe>()];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic_t {
    pub counter: i32, // offset=0
}
unsafe impl Sync for atomic_t {}
const _: [(); 4] = [(); core::mem::size_of::<atomic_t>()];
const _: [(); 4] = [(); core::mem::align_of::<atomic_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic_t, counter)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp1_key_set_req {
    pub commandid: u32, // offset=0
}
unsafe impl Sync for hdcp1_key_set_req {}
const _: [(); 4] = [(); core::mem::size_of::<hdcp1_key_set_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp1_key_set_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp1_key_set_req, commandid)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp1_key_set_rsp {
    pub commandid: u32, // offset=0
    pub ret: u32, // offset=4
    pub ksv: [u8; 8], // offset=8
}
unsafe impl Sync for hdcp1_key_set_rsp {}
const _: [(); 16] = [(); core::mem::size_of::<hdcp1_key_set_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp1_key_set_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp1_key_set_rsp, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp1_key_set_rsp, ret)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp1_key_set_rsp, ksv)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp1_key_verify_req {
    pub commandid: u32, // offset=0
    pub key_type: u32, // offset=4
}
unsafe impl Sync for hdcp1_key_verify_req {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp1_key_verify_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp1_key_verify_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp1_key_verify_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp1_key_verify_req, key_type)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp1_key_verify_rsp {
    pub commandId: u32, // offset=0
    pub ret: u32, // offset=4
}
unsafe impl Sync for hdcp1_key_verify_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp1_key_verify_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp1_key_verify_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp1_key_verify_rsp, commandId)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp1_key_verify_rsp, ret)];

// module-local | clang sizeof=197 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp1_ops_notify_req {
    pub commandid: u32, // offset=0
    pub device_type: u32, // offset=4
    pub recv_id_list: [u8; 160], // offset=8
    pub recv_id_len: i32, // offset=168
    pub topology: hdcp1_topology, // offset=172
    pub is_authenticated: bool, // offset=196
}
unsafe impl Sync for hdcp1_ops_notify_req {}
const _: [(); 197] = [(); core::mem::size_of::<hdcp1_ops_notify_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp1_ops_notify_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp1_ops_notify_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp1_ops_notify_req, device_type)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp1_ops_notify_req, recv_id_list)];
const _: [(); 168] = [(); core::mem::offset_of!(hdcp1_ops_notify_req, recv_id_len)];
const _: [(); 172] = [(); core::mem::offset_of!(hdcp1_ops_notify_req, topology)];
const _: [(); 196] = [(); core::mem::offset_of!(hdcp1_ops_notify_req, is_authenticated)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp1_ops_notify_rsp {
    pub commandid: u32, // offset=0
    pub ret: u32, // offset=4
}
unsafe impl Sync for hdcp1_ops_notify_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp1_ops_notify_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp1_ops_notify_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp1_ops_notify_rsp, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp1_ops_notify_rsp, ret)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdcp1_qsee_handle {
    pub qseecom_handle: *mut qseecom_handle, // offset=0
    pub hdcpops_handle: *mut qseecom_handle, // offset=8
    pub feature_supported: bool, // offset=16
    _pad_0: [u8; 3],
    pub device_type: u32, // offset=20
    pub hdcp_state: u32, // offset=24
    _pad_1: [u8; 4],
    pub app_name: *mut u8, // offset=32
    pub max_hdcp_key_verify_retries: u32, // offset=40
    _pad_2: [u8; 4],
}
unsafe impl Sync for hdcp1_qsee_handle {}
const _: [(); 48] = [(); core::mem::size_of::<hdcp1_qsee_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<hdcp1_qsee_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp1_qsee_handle, qseecom_handle)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp1_qsee_handle, hdcpops_handle)];
const _: [(); 16] = [(); core::mem::offset_of!(hdcp1_qsee_handle, feature_supported)];
const _: [(); 20] = [(); core::mem::offset_of!(hdcp1_qsee_handle, device_type)];
const _: [(); 24] = [(); core::mem::offset_of!(hdcp1_qsee_handle, hdcp_state)];
const _: [(); 32] = [(); core::mem::offset_of!(hdcp1_qsee_handle, app_name)];
const _: [(); 40] = [(); core::mem::offset_of!(hdcp1_qsee_handle, max_hdcp_key_verify_retries)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp1_set_enc_req {
    pub commandid: u32, // offset=0
    pub enable: u32, // offset=4
}
unsafe impl Sync for hdcp1_set_enc_req {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp1_set_enc_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp1_set_enc_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp1_set_enc_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp1_set_enc_req, enable)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp1_set_enc_rsp {
    pub commandid: u32, // offset=0
    pub ret: u32, // offset=4
}
unsafe impl Sync for hdcp1_set_enc_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp1_set_enc_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp1_set_enc_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp1_set_enc_rsp, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp1_set_enc_rsp, ret)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdcp1_smcinvoke_handle {
    pub hdcp1_app_obj: Object, // offset=0
    pub hdcp1_appcontroller_obj: Object, // offset=16
    pub hdcp1ops_app_obj: Object, // offset=32
    pub hdcp1ops_appcontroller_obj: Object, // offset=48
    pub feature_supported: bool, // offset=64
    _pad_0: [u8; 3],
    pub device_type: u32, // offset=68
    pub hdcp_state: u32, // offset=72
    _pad_1: [u8; 4],
}
unsafe impl Sync for hdcp1_smcinvoke_handle {}
const _: [(); 80] = [(); core::mem::size_of::<hdcp1_smcinvoke_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<hdcp1_smcinvoke_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp1_smcinvoke_handle, hdcp1_app_obj)];
const _: [(); 16] = [(); core::mem::offset_of!(hdcp1_smcinvoke_handle, hdcp1_appcontroller_obj)];
const _: [(); 32] = [(); core::mem::offset_of!(hdcp1_smcinvoke_handle, hdcp1ops_app_obj)];
const _: [(); 48] = [(); core::mem::offset_of!(hdcp1_smcinvoke_handle, hdcp1ops_appcontroller_obj)];
const _: [(); 64] = [(); core::mem::offset_of!(hdcp1_smcinvoke_handle, feature_supported)];
const _: [(); 68] = [(); core::mem::offset_of!(hdcp1_smcinvoke_handle, device_type)];
const _: [(); 72] = [(); core::mem::offset_of!(hdcp1_smcinvoke_handle, hdcp_state)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdcp1_topology {
    pub depth: u32, // offset=0
    pub device_count: u32, // offset=4
    pub max_devices_exceeded: u32, // offset=8
    pub max_cascade_exceeded: u32, // offset=12
    pub hdcp2LegacyDeviceDownstream: u32, // offset=16
    pub hdcp1DeviceDownstream: u32, // offset=20
}
unsafe impl Sync for hdcp1_topology {}
const _: [(); 24] = [(); core::mem::size_of::<hdcp1_topology>()];
const _: [(); 4] = [(); core::mem::align_of::<hdcp1_topology>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp1_topology, depth)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp1_topology, device_count)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp1_topology, max_devices_exceeded)];
const _: [(); 12] = [(); core::mem::offset_of!(hdcp1_topology, max_cascade_exceeded)];
const _: [(); 16] = [(); core::mem::offset_of!(hdcp1_topology, hdcp2LegacyDeviceDownstream)];
const _: [(); 20] = [(); core::mem::offset_of!(hdcp1_topology, hdcp1DeviceDownstream)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdcp2_app_data {
    pub timeout: u32, // offset=0
    pub repeater_flag: bool, // offset=4
    _pad_0: [u8; 3],
    pub request: hdcp2_buffer, // offset=8
    pub response: hdcp2_buffer, // offset=24
}
unsafe impl Sync for hdcp2_app_data {}
const _: [(); 40] = [(); core::mem::size_of::<hdcp2_app_data>()];
const _: [(); 8] = [(); core::mem::align_of::<hdcp2_app_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp2_app_data, timeout)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp2_app_data, repeater_flag)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp2_app_data, request)];
const _: [(); 24] = [(); core::mem::offset_of!(hdcp2_app_data, response)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdcp2_buffer {
    pub data: *mut u8, // offset=0
    pub length: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for hdcp2_buffer {}
const _: [(); 16] = [(); core::mem::size_of::<hdcp2_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<hdcp2_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp2_buffer, data)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp2_buffer, length)];

// module-local | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdcp2_qsee_handle {
    pub app_data: hdcp2_app_data, // offset=0
    pub tz_ctxhandle: u32, // offset=40
    pub feature_supported: bool, // offset=44
    _pad_0: [u8; 3],
    pub hdcp_state: u32, // offset=48
    _pad_1: [u8; 4],
    pub qseecom_handle: *mut qseecom_handle, // offset=56
    pub hdcpsrm_qseecom_handle: *mut qseecom_handle, // offset=64
    pub session_id: u32, // offset=72
    pub legacy_app: bool, // offset=76
    _pad_2: [u8; 3],
    pub device_type: u32, // offset=80
    _pad_3: [u8; 4],
    pub app_name: *mut u8, // offset=88
    pub req_buf: *mut u8, // offset=96
    pub res_buf: *mut u8, // offset=104
    pub app_init: Option<unsafe extern "C" fn(*mut hdcp2_qsee_handle) -> i32>, // offset=112
    pub tx_init: Option<unsafe extern "C" fn(*mut hdcp2_qsee_handle) -> i32>, // offset=120
    pub max_hdcp_key_verify_retries: u32, // offset=128
    _pad_4: [u8; 4],
}
unsafe impl Sync for hdcp2_qsee_handle {}
const _: [(); 136] = [(); core::mem::size_of::<hdcp2_qsee_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<hdcp2_qsee_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp2_qsee_handle, app_data)];
const _: [(); 40] = [(); core::mem::offset_of!(hdcp2_qsee_handle, tz_ctxhandle)];
const _: [(); 44] = [(); core::mem::offset_of!(hdcp2_qsee_handle, feature_supported)];
const _: [(); 48] = [(); core::mem::offset_of!(hdcp2_qsee_handle, hdcp_state)];
const _: [(); 56] = [(); core::mem::offset_of!(hdcp2_qsee_handle, qseecom_handle)];
const _: [(); 64] = [(); core::mem::offset_of!(hdcp2_qsee_handle, hdcpsrm_qseecom_handle)];
const _: [(); 72] = [(); core::mem::offset_of!(hdcp2_qsee_handle, session_id)];
const _: [(); 76] = [(); core::mem::offset_of!(hdcp2_qsee_handle, legacy_app)];
const _: [(); 80] = [(); core::mem::offset_of!(hdcp2_qsee_handle, device_type)];
const _: [(); 88] = [(); core::mem::offset_of!(hdcp2_qsee_handle, app_name)];
const _: [(); 96] = [(); core::mem::offset_of!(hdcp2_qsee_handle, req_buf)];
const _: [(); 104] = [(); core::mem::offset_of!(hdcp2_qsee_handle, res_buf)];
const _: [(); 112] = [(); core::mem::offset_of!(hdcp2_qsee_handle, app_init)];
const _: [(); 120] = [(); core::mem::offset_of!(hdcp2_qsee_handle, tx_init)];
const _: [(); 128] = [(); core::mem::offset_of!(hdcp2_qsee_handle, max_hdcp_key_verify_retries)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdcp2_smcinvoke_handle {
    pub app_data: hdcp2_app_data, // offset=0
    pub tz_ctxhandle: u32, // offset=40
    pub feature_supported: bool, // offset=44
    _pad_0: [u8; 3],
    pub hdcp_state: u32, // offset=48
    _pad_1: [u8; 4],
    pub hdcp2_app_obj: Object, // offset=56
    pub hdcp2_appcontroller_obj: Object, // offset=72
    pub hdcpsrm_app_obj: Object, // offset=88
    pub hdcpsrm_appcontroller_obj: Object, // offset=104
    pub session_id: u32, // offset=120
    pub device_type: u32, // offset=124
}
unsafe impl Sync for hdcp2_smcinvoke_handle {}
const _: [(); 128] = [(); core::mem::size_of::<hdcp2_smcinvoke_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<hdcp2_smcinvoke_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp2_smcinvoke_handle, app_data)];
const _: [(); 40] = [(); core::mem::offset_of!(hdcp2_smcinvoke_handle, tz_ctxhandle)];
const _: [(); 44] = [(); core::mem::offset_of!(hdcp2_smcinvoke_handle, feature_supported)];
const _: [(); 48] = [(); core::mem::offset_of!(hdcp2_smcinvoke_handle, hdcp_state)];
const _: [(); 56] = [(); core::mem::offset_of!(hdcp2_smcinvoke_handle, hdcp2_app_obj)];
const _: [(); 72] = [(); core::mem::offset_of!(hdcp2_smcinvoke_handle, hdcp2_appcontroller_obj)];
const _: [(); 88] = [(); core::mem::offset_of!(hdcp2_smcinvoke_handle, hdcpsrm_app_obj)];
const _: [(); 104] = [(); core::mem::offset_of!(hdcp2_smcinvoke_handle, hdcpsrm_appcontroller_obj)];
const _: [(); 120] = [(); core::mem::offset_of!(hdcp2_smcinvoke_handle, session_id)];
const _: [(); 124] = [(); core::mem::offset_of!(hdcp2_smcinvoke_handle, device_type)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_deinit_req {
    pub commandid: u32, // offset=0
}
unsafe impl Sync for hdcp_deinit_req {}
const _: [(); 4] = [(); core::mem::size_of::<hdcp_deinit_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_deinit_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_deinit_req, commandid)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_deinit_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
}
unsafe impl Sync for hdcp_deinit_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_deinit_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_deinit_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_deinit_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_deinit_rsp, commandid)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_force_encryption_req {
    pub commandid: u32, // offset=0
    pub ctxhandle: u32, // offset=4
    pub enable: u32, // offset=8
}
unsafe impl Sync for hdcp_force_encryption_req {}
const _: [(); 12] = [(); core::mem::size_of::<hdcp_force_encryption_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_force_encryption_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_force_encryption_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_force_encryption_req, ctxhandle)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_force_encryption_req, enable)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_force_encryption_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
}
unsafe impl Sync for hdcp_force_encryption_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_force_encryption_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_force_encryption_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_force_encryption_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_force_encryption_rsp, commandid)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_init_req {
    pub commandid: u32, // offset=0
    pub clientversion: u32, // offset=4
}
unsafe impl Sync for hdcp_init_req {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_init_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_init_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_init_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_init_req, clientversion)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_init_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
    pub appversion: u32, // offset=8
}
unsafe impl Sync for hdcp_init_rsp {}
const _: [(); 12] = [(); core::mem::size_of::<hdcp_init_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_init_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_init_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_init_rsp, commandid)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_init_rsp, appversion)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_init_v1_req {
    pub commandid: u32, // offset=0
}
unsafe impl Sync for hdcp_init_v1_req {}
const _: [(); 4] = [(); core::mem::size_of::<hdcp_init_v1_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_init_v1_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_init_v1_req, commandid)];

// module-local | clang sizeof=149 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_init_v1_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
    pub ctxhandle: u32, // offset=8
    pub timeout: u32, // offset=12
    pub msglen: u32, // offset=16
    pub message: [u8; 129], // offset=20
}
unsafe impl Sync for hdcp_init_v1_rsp {}
const _: [(); 149] = [(); core::mem::size_of::<hdcp_init_v1_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_init_v1_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_init_v1_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_init_v1_rsp, commandid)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_init_v1_rsp, ctxhandle)];
const _: [(); 12] = [(); core::mem::offset_of!(hdcp_init_v1_rsp, timeout)];
const _: [(); 16] = [(); core::mem::offset_of!(hdcp_init_v1_rsp, msglen)];
const _: [(); 20] = [(); core::mem::offset_of!(hdcp_init_v1_rsp, message)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_query_stream_type_req {
    pub commandid: u32, // offset=0
    pub ctxhandle: u32, // offset=4
}
unsafe impl Sync for hdcp_query_stream_type_req {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_query_stream_type_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_query_stream_type_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_query_stream_type_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_query_stream_type_req, ctxhandle)];

// module-local | clang sizeof=145 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_query_stream_type_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
    pub timeout: u32, // offset=8
    pub msglen: u32, // offset=12
    pub msg: [u8; 129], // offset=16
}
unsafe impl Sync for hdcp_query_stream_type_rsp {}
const _: [(); 145] = [(); core::mem::size_of::<hdcp_query_stream_type_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_query_stream_type_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_query_stream_type_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_query_stream_type_rsp, commandid)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_query_stream_type_rsp, timeout)];
const _: [(); 12] = [(); core::mem::offset_of!(hdcp_query_stream_type_rsp, msglen)];
const _: [(); 16] = [(); core::mem::offset_of!(hdcp_query_stream_type_rsp, msg)];

// module-local | clang sizeof=546 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_rcvd_msg_req {
    pub commandid: u32, // offset=0
    pub ctxhandle: u32, // offset=4
    pub msglen: u32, // offset=8
    pub msg: [u8; 534], // offset=12
}
unsafe impl Sync for hdcp_rcvd_msg_req {}
const _: [(); 546] = [(); core::mem::size_of::<hdcp_rcvd_msg_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_rcvd_msg_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_rcvd_msg_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_rcvd_msg_req, ctxhandle)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_rcvd_msg_req, msglen)];
const _: [(); 12] = [(); core::mem::offset_of!(hdcp_rcvd_msg_req, msg)];

// module-local | clang sizeof=153 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_rcvd_msg_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
    pub state: u32, // offset=8
    pub timeout: u32, // offset=12
    pub flag: u32, // offset=16
    pub msglen: u32, // offset=20
    pub msg: [u8; 129], // offset=24
}
unsafe impl Sync for hdcp_rcvd_msg_rsp {}
const _: [(); 153] = [(); core::mem::size_of::<hdcp_rcvd_msg_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_rcvd_msg_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_rcvd_msg_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_rcvd_msg_rsp, commandid)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_rcvd_msg_rsp, state)];
const _: [(); 12] = [(); core::mem::offset_of!(hdcp_rcvd_msg_rsp, timeout)];
const _: [(); 16] = [(); core::mem::offset_of!(hdcp_rcvd_msg_rsp, flag)];
const _: [(); 20] = [(); core::mem::offset_of!(hdcp_rcvd_msg_rsp, msglen)];
const _: [(); 24] = [(); core::mem::offset_of!(hdcp_rcvd_msg_rsp, msg)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_send_timeout_req {
    pub commandid: u32, // offset=0
    pub ctxhandle: u32, // offset=4
}
unsafe impl Sync for hdcp_send_timeout_req {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_send_timeout_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_send_timeout_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_send_timeout_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_send_timeout_req, ctxhandle)];

// module-local | clang sizeof=145 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_send_timeout_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
    pub timeout: u32, // offset=8
    pub msglen: u32, // offset=12
    pub message: [u8; 129], // offset=16
}
unsafe impl Sync for hdcp_send_timeout_rsp {}
const _: [(); 145] = [(); core::mem::size_of::<hdcp_send_timeout_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_send_timeout_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_send_timeout_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_send_timeout_rsp, commandid)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_send_timeout_rsp, timeout)];
const _: [(); 12] = [(); core::mem::offset_of!(hdcp_send_timeout_rsp, msglen)];
const _: [(); 16] = [(); core::mem::offset_of!(hdcp_send_timeout_rsp, message)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_session_close_stream_req {
    pub commandid: u32, // offset=0
    pub sessionid: u32, // offset=4
    pub streamid: u32, // offset=8
}
unsafe impl Sync for hdcp_session_close_stream_req {}
const _: [(); 12] = [(); core::mem::size_of::<hdcp_session_close_stream_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_session_close_stream_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_session_close_stream_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_session_close_stream_req, sessionid)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_session_close_stream_req, streamid)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_session_close_stream_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
}
unsafe impl Sync for hdcp_session_close_stream_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_session_close_stream_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_session_close_stream_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_session_close_stream_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_session_close_stream_rsp, commandid)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_session_deinit_req {
    pub commandid: u32, // offset=0
    pub sessionid: u32, // offset=4
}
unsafe impl Sync for hdcp_session_deinit_req {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_session_deinit_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_session_deinit_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_session_deinit_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_session_deinit_req, sessionid)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_session_deinit_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
}
unsafe impl Sync for hdcp_session_deinit_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_session_deinit_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_session_deinit_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_session_deinit_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_session_deinit_rsp, commandid)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_session_init_req {
    pub commandid: u32, // offset=0
    pub deviceid: u32, // offset=4
}
unsafe impl Sync for hdcp_session_init_req {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_session_init_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_session_init_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_session_init_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_session_init_req, deviceid)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_session_init_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
    pub sessionid: u32, // offset=8
}
unsafe impl Sync for hdcp_session_init_rsp {}
const _: [(); 12] = [(); core::mem::size_of::<hdcp_session_init_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_session_init_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_session_init_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_session_init_rsp, commandid)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_session_init_rsp, sessionid)];

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_session_open_stream_req {
    pub commandid: u32, // offset=0
    pub sessionid: u32, // offset=4
    pub vcpayloadid: u32, // offset=8
    pub stream_number: u32, // offset=12
    pub streamMediaType: u32, // offset=16
}
unsafe impl Sync for hdcp_session_open_stream_req {}
const _: [(); 20] = [(); core::mem::size_of::<hdcp_session_open_stream_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_session_open_stream_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_session_open_stream_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_session_open_stream_req, sessionid)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_session_open_stream_req, vcpayloadid)];
const _: [(); 12] = [(); core::mem::offset_of!(hdcp_session_open_stream_req, stream_number)];
const _: [(); 16] = [(); core::mem::offset_of!(hdcp_session_open_stream_req, streamMediaType)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_session_open_stream_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
    pub streamid: u32, // offset=8
}
unsafe impl Sync for hdcp_session_open_stream_rsp {}
const _: [(); 12] = [(); core::mem::size_of::<hdcp_session_open_stream_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_session_open_stream_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_session_open_stream_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_session_open_stream_rsp, commandid)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_session_open_stream_rsp, streamid)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_set_hw_key_req {
    pub commandid: u32, // offset=0
    pub ctxhandle: u32, // offset=4
}
unsafe impl Sync for hdcp_set_hw_key_req {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_set_hw_key_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_set_hw_key_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_set_hw_key_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_set_hw_key_req, ctxhandle)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_set_hw_key_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
}
unsafe impl Sync for hdcp_set_hw_key_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_set_hw_key_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_set_hw_key_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_set_hw_key_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_set_hw_key_rsp, commandid)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_start_auth_req {
    pub commandid: u32, // offset=0
    pub ctxHandle: u32, // offset=4
}
unsafe impl Sync for hdcp_start_auth_req {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_start_auth_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_start_auth_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_start_auth_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_start_auth_req, ctxHandle)];

// module-local | clang sizeof=149 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_start_auth_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
    pub ctxhandle: u32, // offset=8
    pub timeout: u32, // offset=12
    pub msglen: u32, // offset=16
    pub message: [u8; 129], // offset=20
}
unsafe impl Sync for hdcp_start_auth_rsp {}
const _: [(); 149] = [(); core::mem::size_of::<hdcp_start_auth_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_start_auth_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_start_auth_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_start_auth_rsp, commandid)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_start_auth_rsp, ctxhandle)];
const _: [(); 12] = [(); core::mem::offset_of!(hdcp_start_auth_rsp, timeout)];
const _: [(); 16] = [(); core::mem::offset_of!(hdcp_start_auth_rsp, msglen)];
const _: [(); 20] = [(); core::mem::offset_of!(hdcp_start_auth_rsp, message)];

// module-local | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hdcp_ta_interface {
    pub trusted_app_hdcp1_init: Option<unsafe extern "C" fn() -> *mut core::ffi::c_void>, // offset=0
    pub trusted_app_hdcp1_feature_supported: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> bool>, // offset=8
    pub trusted_app_hdcp1_set_enc: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=16
    pub trusted_app_hdcp1_ops_notify: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, bool) -> i32>, // offset=24
    pub trusted_app_hdcp1_start: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32, *mut u32) -> i32>, // offset=32
    pub trusted_app_hdcp1_stop: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=40
    pub trusted_app_hdcp2_init: Option<unsafe extern "C" fn(u32) -> *mut core::ffi::c_void>, // offset=48
    pub trusted_app_hdcp2_deinit: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=56
    pub trusted_app_hdcp2_app_start: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>, // offset=64
    pub trusted_app_hdcp2_app_start_auth: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>, // offset=72
    pub trusted_app_hdcp2_app_process_msg: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>, // offset=80
    pub trusted_app_hdcp2_app_timeout: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>, // offset=88
    pub trusted_app_hdcp2_app_enable_encryption: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>, // offset=96
    pub trusted_app_hdcp2_app_query_stream: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>, // offset=104
    pub trusted_app_hdcp2_app_stop: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=112
    pub trusted_app_hdcp2_feature_supported: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> bool>, // offset=120
    pub trusted_app_hdcp2_force_encryption: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>, // offset=128
    pub trusted_app_hdcp2_open_stream: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u8, u8, *mut u32) -> i32>, // offset=136
    pub trusted_app_hdcp2_close_stream: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>, // offset=144
    pub trusted_app_hdcp2_update_app_data: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut hdcp2_app_data) -> i32>, // offset=152
}
unsafe impl Sync for hdcp_ta_interface {}
const _: [(); 160] = [(); core::mem::size_of::<hdcp_ta_interface>()];
const _: [(); 8] = [(); core::mem::align_of::<hdcp_ta_interface>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp1_init)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp1_feature_supported)];
const _: [(); 16] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp1_set_enc)];
const _: [(); 24] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp1_ops_notify)];
const _: [(); 32] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp1_start)];
const _: [(); 40] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp1_stop)];
const _: [(); 48] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_init)];
const _: [(); 56] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_deinit)];
const _: [(); 64] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_app_start)];
const _: [(); 72] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_app_start_auth)];
const _: [(); 80] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_app_process_msg)];
const _: [(); 88] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_app_timeout)];
const _: [(); 96] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_app_enable_encryption)];
const _: [(); 104] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_app_query_stream)];
const _: [(); 112] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_app_stop)];
const _: [(); 120] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_feature_supported)];
const _: [(); 128] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_force_encryption)];
const _: [(); 136] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_open_stream)];
const _: [(); 144] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_close_stream)];
const _: [(); 152] = [(); core::mem::offset_of!(hdcp_ta_interface, trusted_app_hdcp2_update_app_data)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_tx_deinit_req {
    pub commandid: u32, // offset=0
    pub ctxhandle: u32, // offset=4
}
unsafe impl Sync for hdcp_tx_deinit_req {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_tx_deinit_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_tx_deinit_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_tx_deinit_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_tx_deinit_req, ctxhandle)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_tx_deinit_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
}
unsafe impl Sync for hdcp_tx_deinit_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_tx_deinit_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_tx_deinit_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_tx_deinit_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_tx_deinit_rsp, commandid)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_tx_init_req {
    pub commandid: u32, // offset=0
    pub sessionid: u32, // offset=4
}
unsafe impl Sync for hdcp_tx_init_req {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_tx_init_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_tx_init_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_tx_init_req, commandid)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_tx_init_req, sessionid)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_tx_init_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
    pub ctxhandle: u32, // offset=8
}
unsafe impl Sync for hdcp_tx_init_rsp {}
const _: [(); 12] = [(); core::mem::size_of::<hdcp_tx_init_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_tx_init_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_tx_init_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_tx_init_rsp, commandid)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_tx_init_rsp, ctxhandle)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_tx_init_v1_req {
    pub commandid: u32, // offset=0
}
unsafe impl Sync for hdcp_tx_init_v1_req {}
const _: [(); 4] = [(); core::mem::size_of::<hdcp_tx_init_v1_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_tx_init_v1_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_tx_init_v1_req, commandid)];

// module-local | clang sizeof=149 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_tx_init_v1_rsp {
    pub status: u32, // offset=0
    pub commandid: u32, // offset=4
    pub ctxhandle: u32, // offset=8
    pub timeout: u32, // offset=12
    pub msglen: u32, // offset=16
    pub message: [u8; 129], // offset=20
}
unsafe impl Sync for hdcp_tx_init_v1_rsp {}
const _: [(); 149] = [(); core::mem::size_of::<hdcp_tx_init_v1_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_tx_init_v1_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_tx_init_v1_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_tx_init_v1_rsp, commandid)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_tx_init_v1_rsp, ctxhandle)];
const _: [(); 12] = [(); core::mem::offset_of!(hdcp_tx_init_v1_rsp, timeout)];
const _: [(); 16] = [(); core::mem::offset_of!(hdcp_tx_init_v1_rsp, msglen)];
const _: [(); 20] = [(); core::mem::offset_of!(hdcp_tx_init_v1_rsp, message)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_verify_key_req {
    pub commandid: u32, // offset=0
}
unsafe impl Sync for hdcp_verify_key_req {}
const _: [(); 4] = [(); core::mem::size_of::<hdcp_verify_key_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_verify_key_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_verify_key_req, commandid)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_verify_key_rsp {
    pub status: u32, // offset=0
    pub commandId: u32, // offset=4
}
unsafe impl Sync for hdcp_verify_key_rsp {}
const _: [(); 8] = [(); core::mem::size_of::<hdcp_verify_key_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_verify_key_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_verify_key_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_verify_key_rsp, commandId)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_version_req {
    pub commandid: u32, // offset=0
}
unsafe impl Sync for hdcp_version_req {}
const _: [(); 4] = [(); core::mem::size_of::<hdcp_version_req>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_version_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_version_req, commandid)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hdcp_version_rsp {
    pub status: u32, // offset=0
    pub commandId: u32, // offset=4
    pub appversion: u32, // offset=8
}
unsafe impl Sync for hdcp_version_rsp {}
const _: [(); 12] = [(); core::mem::size_of::<hdcp_version_rsp>()];
const _: [(); 1] = [(); core::mem::align_of::<hdcp_version_rsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(hdcp_version_rsp, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hdcp_version_rsp, commandId)];
const _: [(); 8] = [(); core::mem::offset_of!(hdcp_version_rsp, appversion)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mutex {
    pub owner: atomic64_t, // offset=0
    pub wait_lock: raw_spinlock, // offset=8
    _pad_0: [u8; 4],
    pub first_waiter: *mut mutex_waiter, // offset=16
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];
const _: [(); 0] = [(); core::mem::offset_of!(mutex, owner)];
const _: [(); 8] = [(); core::mem::offset_of!(mutex, wait_lock)];
const _: [(); 16] = [(); core::mem::offset_of!(mutex, first_waiter)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mutex_waiter { _opaque: [u8; 0] }
unsafe impl Sync for mutex_waiter {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qseecom_handle {
    _pad_0: [u8; 8],
    pub sbuf: *mut u8, // offset=8
    _pad_1: [u8; 8],
}
unsafe impl Sync for qseecom_handle {}
const _: [(); 24] = [(); core::mem::size_of::<qseecom_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<qseecom_handle>()];
const _: [(); 8] = [(); core::mem::offset_of!(qseecom_handle, sbuf)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qspinlock {
    pub val: atomic_t, // offset=0
}
unsafe impl Sync for qspinlock {}
const _: [(); 4] = [(); core::mem::size_of::<qspinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<qspinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(qspinlock, val)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qtee_shm {
    pub paddr: u64, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for qtee_shm {}
const _: [(); 24] = [(); core::mem::size_of::<qtee_shm>()];
const _: [(); 8] = [(); core::mem::align_of::<qtee_shm>()];
const _: [(); 0] = [(); core::mem::offset_of!(qtee_shm, paddr)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct raw_spinlock {
    pub raw_lock: qspinlock, // offset=0
}
unsafe impl Sync for raw_spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<raw_spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<raw_spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(raw_spinlock, raw_lock)];

