// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_msm_hdmi_codec_rx_c_36_1_
pub const DP_CONTROLLER0: u32 = 0 as u32;
pub const HDMI_CONTROLLER: u32 = 1 as u32;
pub const DP_CONTROLLER_MAX: u32 = 2 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_msm_hdmi_codec_rx_c_42_1_
pub const DP_STREAM0: u32 = 0 as u32;
pub const DP_STREAM1: u32 = 1 as u32;
pub const HDMI: u32 = 2 as u32;
pub const DP_STREAM_MAX: u32 = 3 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_msm_hdmi_codec_rx_c_53_1_
pub const DP_DAI1: u32 = 1 as u32;
pub const DP_DAI2: u32 = 2 as u32;
pub const HDMI_DAI: u32 = 3 as u32;
pub const HDMI_MS_DAI: u32 = 4 as u32;
pub const DP_DAI_MAX: u32 = 5 as u32;

// enum msm_ext_disp_cable_state
pub const EXT_DISPLAY_CABLE_DISCONNECT: u32 = 0 as u32;
pub const EXT_DISPLAY_CABLE_CONNECT: u32 = 1 as u32;
pub const EXT_DISPLAY_CABLE_STATE_MAX: u32 = 2 as u32;

// enum msm_ext_disp_type
pub const EXT_DISPLAY_TYPE_HDMI: u32 = 40 as u32;
pub const EXT_DISPLAY_TYPE_DP: u32 = 44 as u32;
pub const EXT_DISPLAY_TYPE_MAX: u32 = 4294967295 as u32;

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_22061f50012e {
    pub bytes: __anon_rec_4b8cbdca8623,
    pub integer: __anon_rec_6006e692aa3f,
    pub enumerated: __anon_rec_7eac1c1fad43,
    pub _kforge_size_pad: [u8; 1024],
}
unsafe impl Sync for __anon_rec_22061f50012e {}
const _: [(); 1024] = [(); core::mem::size_of::<__anon_rec_22061f50012e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_22061f50012e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2e077b044e18 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2e077b044e18 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2e077b044e18>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2e077b044e18>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_38df0a54a6c1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_38df0a54a6c1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_38df0a54a6c1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_38df0a54a6c1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_38df0a552998 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_38df0a552998 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_38df0a552998>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_38df0a552998>()];

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_4b8cbdca8623 {
    pub data: [u8; 512],
    pub _kforge_size_pad: [u8; 512],
}
unsafe impl Sync for __anon_rec_4b8cbdca8623 {}
const _: [(); 512] = [(); core::mem::size_of::<__anon_rec_4b8cbdca8623>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_4b8cbdca8623>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_57df2d177927 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_57df2d177927 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_57df2d177927>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_57df2d177927>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_57df2d17fbfe {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_57df2d17fbfe {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_57df2d17fbfe>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_57df2d17fbfe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_57df2d1be4d5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_57df2d1be4d5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_57df2d1be4d5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_57df2d1be4d5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_57df2d1fcdac {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_57df2d1fcdac {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_57df2d1fcdac>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_57df2d1fcdac>()];

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_6006e692aa3f {
    pub value: [i64; 128],
    pub _kforge_size_pad: [u8; 1024],
}
unsafe impl Sync for __anon_rec_6006e692aa3f {}
const _: [(); 1024] = [(); core::mem::size_of::<__anon_rec_6006e692aa3f>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_6006e692aa3f>()];

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_7eac1c1fad43 {
    pub item: [u32; 128],
    pub _kforge_size_pad: [u8; 512],
}
unsafe impl Sync for __anon_rec_7eac1c1fad43 {}
const _: [(); 512] = [(); core::mem::size_of::<__anon_rec_7eac1c1fad43>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_7eac1c1fad43>()];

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
    _pad_0: [u8; 8],
    pub owner: *mut module, // offset=16
    _pad_1: [u8; 8],
    pub suppress_bind_attrs: bool, // offset=32
    _pad_2: [u8; 7],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_3: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
const _: [(); 32] = [(); core::mem::offset_of!(device_driver, suppress_bind_attrs)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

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
    _pad_0: [u8; 8],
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

// module-local | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_audio_codec_rx_data {
    pub ext_disp_core_pdev: *mut platform_device, // offset=0
    pub ext_disp_ops: msm_ext_disp_audio_codec_ops, // offset=8
    pub dp_ops_lock: mutex, // offset=64
    pub cable_status: [i32; 5], // offset=88
    pub stream: [i32; 5], // offset=108
    pub ctl: [i32; 5], // offset=128
    _pad_0: [u8; 4],
}
unsafe impl Sync for msm_ext_disp_audio_codec_rx_data {}
const _: [(); 152] = [(); core::mem::size_of::<msm_ext_disp_audio_codec_rx_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_audio_codec_rx_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_rx_data, ext_disp_core_pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_rx_data, ext_disp_ops)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_rx_data, dp_ops_lock)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_rx_data, cable_status)];
const _: [(); 108] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_rx_data, stream)];
const _: [(); 128] = [(); core::mem::offset_of!(msm_ext_disp_audio_codec_rx_data, ctl)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_audio_edid_blk {
    pub audio_data_blk: *mut u8, // offset=0
    pub audio_data_blk_size: u32, // offset=8
    _pad_0: [u8; 4],
    pub spk_alloc_data_blk: *mut u8, // offset=16
    pub spk_alloc_data_blk_size: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for msm_ext_disp_audio_edid_blk {}
const _: [(); 32] = [(); core::mem::size_of::<msm_ext_disp_audio_edid_blk>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_audio_edid_blk>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_audio_edid_blk, audio_data_blk)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_audio_edid_blk, audio_data_blk_size)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_ext_disp_audio_edid_blk, spk_alloc_data_blk)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_ext_disp_audio_edid_blk, spk_alloc_data_blk_size)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_audio_setup_params {
    pub sample_rate_hz: u32, // offset=0
    pub num_of_channels: u32, // offset=4
    pub channel_allocation: u32, // offset=8
    pub level_shift: u32, // offset=12
    pub down_mix: bool, // offset=16
    _pad_0: [u8; 3],
    pub sample_present: u32, // offset=20
}
unsafe impl Sync for msm_ext_disp_audio_setup_params {}
const _: [(); 24] = [(); core::mem::size_of::<msm_ext_disp_audio_setup_params>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_ext_disp_audio_setup_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_audio_setup_params, sample_rate_hz)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_ext_disp_audio_setup_params, num_of_channels)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_audio_setup_params, channel_allocation)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_ext_disp_audio_setup_params, level_shift)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_ext_disp_audio_setup_params, down_mix)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_ext_disp_audio_setup_params, sample_present)];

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

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_ext_disp_device_mxr_ctl {
    pub dai_idx: u32, // offset=0
    _pad_0: [u8; 4],
    pub bytes_ext: soc_bytes_ext, // offset=8
}
unsafe impl Sync for msm_ext_disp_device_mxr_ctl {}
const _: [(); 96] = [(); core::mem::size_of::<msm_ext_disp_device_mxr_ctl>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_ext_disp_device_mxr_ctl>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_ext_disp_device_mxr_ctl, dai_idx)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_ext_disp_device_mxr_ctl, bytes_ext)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ratelimit_state {
    pub lock: raw_spinlock, // offset=0
    pub interval: i32, // offset=4
    pub burst: i32, // offset=8
    _pad_0: [u8; 8],
    pub flags: u32, // offset=20
    _pad_1: [u8; 8],
}
unsafe impl Sync for ratelimit_state {}
const _: [(); 32] = [(); core::mem::size_of::<ratelimit_state>()];
const _: [(); 8] = [(); core::mem::align_of::<ratelimit_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(ratelimit_state, lock)];
const _: [(); 4] = [(); core::mem::offset_of!(ratelimit_state, interval)];
const _: [(); 8] = [(); core::mem::offset_of!(ratelimit_state, burst)];
const _: [(); 20] = [(); core::mem::offset_of!(ratelimit_state, flags)];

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

// kernel-abi | clang sizeof=272 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_ctl_elem_info {
    _pad_0: [u8; 64],
    pub r#type: i32, // offset=64
    _pad_1: [u8; 4],
    pub count: u32, // offset=72
    _pad_2: [u8; 196],
}
unsafe impl Sync for snd_ctl_elem_info {}
const _: [(); 272] = [(); core::mem::size_of::<snd_ctl_elem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_ctl_elem_info>()];
const _: [(); 64] = [(); core::mem::offset_of!(snd_ctl_elem_info, r#type)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_ctl_elem_info, count)];

// kernel-abi | clang sizeof=1224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_ctl_elem_value {
    _pad_0: [u8; 72],
    pub value: __anon_rec_22061f50012e, // offset=72
    _pad_1: [u8; 128],
}
unsafe impl Sync for snd_ctl_elem_value {}
const _: [(); 1224] = [(); core::mem::size_of::<snd_ctl_elem_value>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_ctl_elem_value>()];
const _: [(); 72] = [(); core::mem::offset_of!(snd_ctl_elem_value, value)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_kcontrol {
    _pad_0: [u8; 120],
    pub private_value: u64, // offset=120
    pub private_data: *mut core::ffi::c_void, // offset=128
    _pad_1: [u8; 8],
}
unsafe impl Sync for snd_kcontrol {}
const _: [(); 144] = [(); core::mem::size_of::<snd_kcontrol>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol>()];
const _: [(); 120] = [(); core::mem::offset_of!(snd_kcontrol, private_value)];
const _: [(); 128] = [(); core::mem::offset_of!(snd_kcontrol, private_data)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_kcontrol_new {
    pub iface: i32, // offset=0
    _pad_0: [u8; 12],
    pub name: *const u8, // offset=16
    _pad_1: [u8; 4],
    pub access: u32, // offset=28
    _pad_2: [u8; 8],
    pub info: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_info) -> i32>, // offset=40
    pub get: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>, // offset=48
    pub put: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>, // offset=56
    _pad_3: [u8; 8],
    pub private_value: u64, // offset=72
}
unsafe impl Sync for snd_kcontrol_new {}
const _: [(); 80] = [(); core::mem::size_of::<snd_kcontrol_new>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol_new>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_kcontrol_new, iface)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_kcontrol_new, name)];
const _: [(); 28] = [(); core::mem::offset_of!(snd_kcontrol_new, access)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_kcontrol_new, info)];
const _: [(); 48] = [(); core::mem::offset_of!(snd_kcontrol_new, get)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_kcontrol_new, put)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_kcontrol_new, private_value)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_pcm_hardware {
    pub info: u32, // offset=0
    _pad_0: [u8; 36],
    pub buffer_bytes_max: u64, // offset=40
    pub period_bytes_min: u64, // offset=48
    pub period_bytes_max: u64, // offset=56
    pub periods_min: u32, // offset=64
    pub periods_max: u32, // offset=68
    _pad_1: [u8; 8],
}
unsafe impl Sync for snd_pcm_hardware {}
const _: [(); 80] = [(); core::mem::size_of::<snd_pcm_hardware>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_hardware>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_pcm_hardware, info)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_pcm_hardware, buffer_bytes_max)];
const _: [(); 48] = [(); core::mem::offset_of!(snd_pcm_hardware, period_bytes_min)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_pcm_hardware, period_bytes_max)];
const _: [(); 64] = [(); core::mem::offset_of!(snd_pcm_hardware, periods_min)];
const _: [(); 68] = [(); core::mem::offset_of!(snd_pcm_hardware, periods_max)];

// kernel-abi | clang sizeof=608 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_pcm_hw_params {
    _pad_0: [u8; 608],
}
unsafe impl Sync for snd_pcm_hw_params {}
const _: [(); 608] = [(); core::mem::size_of::<snd_pcm_hw_params>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_hw_params>()];

// kernel-abi | clang sizeof=352 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_pcm_substream {
    _pad_0: [u8; 352],
}
unsafe impl Sync for snd_pcm_substream {}
const _: [(); 352] = [(); core::mem::size_of::<snd_pcm_substream>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_substream>()];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 8],
    pub dev: *mut device, // offset=16
    _pad_1: [u8; 232],
}
unsafe impl Sync for snd_soc_component {}
const _: [(); 256] = [(); core::mem::size_of::<snd_soc_component>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_component, name)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_component, dev)];

// kernel-abi | clang sizeof=392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component_driver {
    pub name: *const u8, // offset=0
    pub controls: *const snd_kcontrol_new, // offset=8
    pub num_controls: u32, // offset=16
    _pad_0: [u8; 36],
    pub probe: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=56
    _pad_1: [u8; 8],
    pub remove: Option<unsafe extern "C" fn(*mut snd_soc_component)>, // offset=72
    _pad_2: [u8; 312],
}
unsafe impl Sync for snd_soc_component_driver {}
const _: [(); 392] = [(); core::mem::size_of::<snd_soc_component_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_component_driver, name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_component_driver, controls)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_component_driver, num_controls)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_soc_component_driver, probe)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_soc_component_driver, remove)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai {
    _pad_0: [u8; 8],
    pub id: i32, // offset=8
    _pad_1: [u8; 4],
    pub dev: *mut device, // offset=16
    _pad_2: [u8; 88],
    pub component: *mut snd_soc_component, // offset=112
    _pad_3: [u8; 64],
}
unsafe impl Sync for snd_soc_dai {}
const _: [(); 184] = [(); core::mem::size_of::<snd_soc_dai>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai>()];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dai, id)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_dai, dev)];
const _: [(); 112] = [(); core::mem::offset_of!(snd_soc_dai, component)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_driver {
    pub name: *const u8, // offset=0
    pub id: u32, // offset=8
    _pad_0: [u8; 76],
    pub ops: *const snd_soc_dai_ops, // offset=88
    _pad_1: [u8; 56],
    pub playback: snd_soc_pcm_stream, // offset=152
    _pad_2: [u8; 8],
}
unsafe impl Sync for snd_soc_dai_driver {}
const _: [(); 208] = [(); core::mem::size_of::<snd_soc_dai_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dai_driver, name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dai_driver, id)];
const _: [(); 88] = [(); core::mem::offset_of!(snd_soc_dai_driver, ops)];
const _: [(); 152] = [(); core::mem::offset_of!(snd_soc_dai_driver, playback)];

// kernel-abi | clang sizeof=216 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_link {
    _pad_0: [u8; 216],
}
unsafe impl Sync for snd_soc_dai_link {}
impl snd_soc_dai_link {
    #[inline(always)]
    pub const unsafe fn __bf_get_no_pcm(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(144);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_no_pcm(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(144);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 216] = [(); core::mem::size_of::<snd_soc_dai_link>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_link>()];

// kernel-abi | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_ops {
    _pad_0: [u8; 144],
    pub startup: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_soc_dai) -> i32>, // offset=144
    pub shutdown: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_soc_dai)>, // offset=152
    pub hw_params: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_pcm_hw_params, *mut snd_soc_dai) -> i32>, // offset=160
    _pad_1: [u8; 56],
}
unsafe impl Sync for snd_soc_dai_ops {}
const _: [(); 224] = [(); core::mem::size_of::<snd_soc_dai_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_ops>()];
const _: [(); 144] = [(); core::mem::offset_of!(snd_soc_dai_ops, startup)];
const _: [(); 152] = [(); core::mem::offset_of!(snd_soc_dai_ops, shutdown)];
const _: [(); 160] = [(); core::mem::offset_of!(snd_soc_dai_ops, hw_params)];

// kernel-abi | clang sizeof=1712 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_pcm_runtime {
    _pad_0: [u8; 16],
    pub dai_link: *mut snd_soc_dai_link, // offset=16
    _pad_1: [u8; 1688],
}
unsafe impl Sync for snd_soc_pcm_runtime {}
const _: [(); 1712] = [(); core::mem::size_of::<snd_soc_pcm_runtime>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_pcm_runtime>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_pcm_runtime, dai_link)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_pcm_stream {
    pub stream_name: *const u8, // offset=0
    pub formats: u64, // offset=8
    _pad_0: [u8; 4],
    pub rates: u32, // offset=20
    pub rate_min: u32, // offset=24
    pub rate_max: u32, // offset=28
    pub channels_min: u32, // offset=32
    pub channels_max: u32, // offset=36
    _pad_1: [u8; 8],
}
unsafe impl Sync for snd_soc_pcm_stream {}
const _: [(); 48] = [(); core::mem::size_of::<snd_soc_pcm_stream>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_pcm_stream>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_pcm_stream, stream_name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_pcm_stream, formats)];
const _: [(); 20] = [(); core::mem::offset_of!(snd_soc_pcm_stream, rates)];
const _: [(); 24] = [(); core::mem::offset_of!(snd_soc_pcm_stream, rate_min)];
const _: [(); 28] = [(); core::mem::offset_of!(snd_soc_pcm_stream, rate_max)];
const _: [(); 32] = [(); core::mem::offset_of!(snd_soc_pcm_stream, channels_min)];
const _: [(); 36] = [(); core::mem::offset_of!(snd_soc_pcm_stream, channels_max)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct soc_bytes_ext {
    pub max: i32, // offset=0
    _pad_0: [u8; 84],
}
unsafe impl Sync for soc_bytes_ext {}
const _: [(); 88] = [(); core::mem::size_of::<soc_bytes_ext>()];
const _: [(); 8] = [(); core::mem::align_of::<soc_bytes_ext>()];
const _: [(); 0] = [(); core::mem::offset_of!(soc_bytes_ext, max)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct soc_enum {
    pub reg: i32, // offset=0
    pub shift_l: u8, // offset=4
    pub shift_r: u8, // offset=5
    _pad_0: [u8; 2],
    pub items: u32, // offset=8
    pub mask: u32, // offset=12
    pub texts: *const *const u8, // offset=16
    _pad_1: [u8; 80],
}
unsafe impl Sync for soc_enum {}
const _: [(); 104] = [(); core::mem::size_of::<soc_enum>()];
const _: [(); 8] = [(); core::mem::align_of::<soc_enum>()];
const _: [(); 0] = [(); core::mem::offset_of!(soc_enum, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(soc_enum, shift_l)];
const _: [(); 5] = [(); core::mem::offset_of!(soc_enum, shift_r)];
const _: [(); 8] = [(); core::mem::offset_of!(soc_enum, items)];
const _: [(); 12] = [(); core::mem::offset_of!(soc_enum, mask)];
const _: [(); 16] = [(); core::mem::offset_of!(soc_enum, texts)];

