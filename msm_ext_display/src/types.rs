// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum msm_ext_disp_cable_state
pub const EXT_DISPLAY_CABLE_DISCONNECT: u32 = 0 as u32;
pub const EXT_DISPLAY_CABLE_CONNECT: u32 = 1 as u32;
pub const EXT_DISPLAY_CABLE_STATE_MAX: u32 = 2 as u32;

// enum msm_ext_disp_type
pub const EXT_DISPLAY_TYPE_HDMI: u32 = 40 as u32;
pub const EXT_DISPLAY_TYPE_DP: u32 = 44 as u32;
pub const EXT_DISPLAY_TYPE_MAX: u32 = 4294967295 as u32;

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 712],
    pub of_node: *mut device_node, // offset=712
    _pad_1: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 32],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node { _opaque: [u8; 0] }
unsafe impl Sync for device_node {}

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct extcon_dev { _opaque: [u8; 0] }
unsafe impl Sync for extcon_dev {}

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
    _pad_0: [u8; 8],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp {
    pub ext_disp_data: msm_ext_disp_data, // offset=0
    pub pdev: *mut platform_device, // offset=16
    pub current_codec: msm_ext_disp_codec_id, // offset=24
    _pad_0: [u8; 4],
    pub ops: *mut msm_ext_disp_audio_codec_ops, // offset=40
    pub audio_sdev: [*mut extcon_dev; 2], // offset=48
    pub audio_session_on: bool, // offset=64
    _pad_1: [u8; 7],
    pub display_list: list_head, // offset=72
    pub lock: mutex, // offset=88
    pub update_audio: bool, // offset=112
    _pad_2: [u8; 7],
}
unsafe impl Sync for msm_ext_disp {}
const _: [(); 120] = [(); core::mem::size_of::<msm_ext_disp>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp, ext_disp_data)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_ext_disp, pdev)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_ext_disp, current_codec)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_ext_disp, ops)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_ext_disp, audio_sdev)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_ext_disp, audio_session_on)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_ext_disp, display_list)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_ext_disp, lock)];
const _: [(); 112] = [(); core::mem::offset_of!(msm_ext_disp, update_audio)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_audio_codec_ops {
    pub audio_info_setup: Option<unsafe extern "C" fn(*mut platform_device, *mut msm_ext_disp_audio_setup_params) -> i32>, // offset=0
    pub get_audio_edid_blk: Option<unsafe extern "C" fn(*mut platform_device, *mut msm_ext_disp_audio_edid_blk) -> i32>, // offset=8
    pub cable_status: Option<unsafe extern "C" fn(*mut platform_device, u32) -> i32>, // offset=16
    pub get_intf_id: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=24
    pub teardown_done: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=32
    pub acknowledge: Option<unsafe extern "C" fn(*mut platform_device, u32) -> i32>, // offset=40
    pub ready: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=48
}
unsafe impl Sync for msm_ext_disp_audio_codec_ops {}
const _: [(); 56] = [(); core::mem::size_of::<msm_ext_disp_audio_codec_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_audio_codec_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, audio_info_setup)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, get_audio_edid_blk)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, cable_status)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, get_intf_id)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, teardown_done)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, acknowledge)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_ops, ready)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_audio_edid_blk {
    _pad_0: [u8; 32],
}
unsafe impl Sync for msm_ext_disp_audio_edid_blk {}
const _: [(); 32] = [(); core::mem::size_of::<msm_ext_disp_audio_edid_blk>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_audio_edid_blk>()];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_audio_setup_params {
    _pad_0: [u8; 24],
}
unsafe impl Sync for msm_ext_disp_audio_setup_params {}
const _: [(); 24] = [(); core::mem::size_of::<msm_ext_disp_audio_setup_params>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_ext_disp_audio_setup_params>()];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_codec_id {
    pub r#type: u32, // offset=0
    pub ctrl_id: i32, // offset=4
    pub stream_id: i32, // offset=8
}
unsafe impl Sync for msm_ext_disp_codec_id {}
const _: [(); 12] = [(); core::mem::size_of::<msm_ext_disp_codec_id>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_ext_disp_codec_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_codec_id, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_ext_disp_codec_id, ctrl_id)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_codec_id, stream_id)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_data {
    pub intf_pdev: *mut platform_device, // offset=0
    pub intf_data: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for msm_ext_disp_data {}
const _: [(); 16] = [(); core::mem::size_of::<msm_ext_disp_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_data, intf_pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_data, intf_data)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_init_data {
    pub codec: msm_ext_disp_codec_id, // offset=0
    _pad_0: [u8; 4],
    pub intf_ops: msm_ext_disp_intf_ops, // offset=16
    pub codec_ops: msm_ext_disp_audio_codec_ops, // offset=40
    pub pdev: *mut platform_device, // offset=96
    pub intf_data: *mut core::ffi::c_void, // offset=104
}
unsafe impl Sync for msm_ext_disp_init_data {}
const _: [(); 112] = [(); core::mem::size_of::<msm_ext_disp_init_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_init_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_init_data, codec)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_ext_disp_init_data, intf_ops)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_ext_disp_init_data, codec_ops)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_ext_disp_init_data, pdev)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_ext_disp_init_data, intf_data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_intf_ops {
    pub audio_config: Option<unsafe extern "C" fn(*mut platform_device, *mut msm_ext_disp_codec_id, u32) -> i32>, // offset=0
    pub audio_notify: Option<unsafe extern "C" fn(*mut platform_device, *mut msm_ext_disp_codec_id, u32) -> i32>, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for msm_ext_disp_intf_ops {}
const _: [(); 24] = [(); core::mem::size_of::<msm_ext_disp_intf_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_intf_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_intf_ops, audio_config)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_intf_ops, audio_notify)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_list {
    pub data: *mut msm_ext_disp_init_data, // offset=0
    pub list: list_head, // offset=8
}
unsafe impl Sync for msm_ext_disp_list {}
const _: [(); 24] = [(); core::mem::size_of::<msm_ext_disp_list>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_list, data)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_list, list)];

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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_dev_auxdata {
    _pad_0: [u8; 32],
}
unsafe impl Sync for of_dev_auxdata {}
const _: [(); 32] = [(); core::mem::size_of::<of_dev_auxdata>()];
const _: [(); 8] = [(); core::mem::align_of::<of_dev_auxdata>()];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    _pad_1: [u8; 8],
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_device {
    _pad_0: [u8; 16],
    pub dev: device, // offset=16
    _pad_1: [u8; 56],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];
const _: [(); 16] = [(); core::mem::offset_of!(platform_device, dev)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_driver {
    pub probe: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=8
    _pad_0: [u8; 24],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

