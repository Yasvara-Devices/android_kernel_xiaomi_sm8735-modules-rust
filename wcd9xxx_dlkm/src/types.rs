// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_audio_ext_clk_up_c_23_1_
pub const AUDIO_EXT_CLK_PMI: u32 = 0 as u32;
pub const AUDIO_EXT_CLK_LNBB2: u32 = 1 as u32;
pub const AUDIO_EXT_CLK_LPASS: u32 = 2 as u32;
pub const AUDIO_EXT_CLK_LPASS2: u32 = 3 as u32;
pub const AUDIO_EXT_CLK_LPASS3: u32 = 4 as u32;
pub const AUDIO_EXT_CLK_LPASS4: u32 = 5 as u32;
pub const AUDIO_EXT_CLK_LPASS5: u32 = 6 as u32;
pub const AUDIO_EXT_CLK_LPASS6: u32 = 7 as u32;
pub const AUDIO_EXT_CLK_LPASS7: u32 = 8 as u32;
pub const AUDIO_EXT_CLK_LPASS_CORE_HW_VOTE: u32 = 9 as u32;
pub const AUDIO_EXT_CLK_LPASS8: u32 = 10 as u32;
pub const AUDIO_EXT_CLK_LPASS_AUDIO_HW_VOTE: u32 = 11 as u32;
pub const AUDIO_EXT_CLK_LPASS9: u32 = 12 as u32;
pub const AUDIO_EXT_CLK_LPASS10: u32 = 13 as u32;
pub const AUDIO_EXT_CLK_LPASS11: u32 = 14 as u32;
pub const AUDIO_EXT_CLK_LPASS12: u32 = 15 as u32;
pub const AUDIO_EXT_CLK_LPASS13: u32 = 16 as u32;
pub const AUDIO_EXT_CLK_LPASS14: u32 = 17 as u32;
pub const AUDIO_EXT_CLK_LPASS15: u32 = 18 as u32;
pub const AUDIO_EXT_CLK_LPASS16: u32 = 19 as u32;
pub const AUDIO_EXT_CLK_LPASS_MAX: u32 = 20 as u32;
pub const AUDIO_EXT_CLK_EXTERNAL_PLL: u32 = 20 as u32;
pub const AUDIO_EXT_CLK_MAX: u32 = 21 as u32;

// enum wcd_cal_type
pub const WCD9XXX_MIN_CAL: u32 = 0 as u32;
pub const WCD9XXX_ANC_CAL: u32 = 0 as u32;
pub const WCD9XXX_MAD_CAL: u32 = 1 as u32;
pub const WCD9XXX_MBHC_CAL: u32 = 2 as u32;
pub const WCD9XXX_VBAT_CAL: u32 = 3 as u32;
pub const WCD9XXX_MAX_CAL: u32 = 4 as u32;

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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d36aee68328e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d36aee68328e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d36aee68328e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d36aee68328e>()];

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

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_ext_clk {
    pub pnctrl_info: pinctrl_info, // offset=0
    pub fact: clk_fixed_factor, // offset=32
}
unsafe impl Sync for audio_ext_clk {}
const _: [(); 80] = [(); core::mem::size_of::<audio_ext_clk>()];
const _: [(); 8] = [(); core::mem::align_of::<audio_ext_clk>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_ext_clk, pnctrl_info)];
const _: [(); 32] = [(); core::mem::offset_of!(audio_ext_clk, fact)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct audio_ext_clk_priv {
    pub dev: *mut device, // offset=0
    pub clk_src: i32, // offset=8
    pub enable: u32, // offset=12
    pub prm_clk_cfg: clk_cfg, // offset=16
    pub audio_clk: audio_ext_clk, // offset=32
    pub clk_name: *const u8, // offset=112
    pub lpass_core_hwvote_client_handle: u32, // offset=120
    pub lpass_audio_hwvote_client_handle: u32, // offset=124
}
unsafe impl Sync for audio_ext_clk_priv {}
const _: [(); 128] = [(); core::mem::size_of::<audio_ext_clk_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<audio_ext_clk_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(audio_ext_clk_priv, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(audio_ext_clk_priv, clk_src)];
const _: [(); 12] = [(); core::mem::offset_of!(audio_ext_clk_priv, enable)];
const _: [(); 16] = [(); core::mem::offset_of!(audio_ext_clk_priv, prm_clk_cfg)];
const _: [(); 32] = [(); core::mem::offset_of!(audio_ext_clk_priv, audio_clk)];
const _: [(); 112] = [(); core::mem::offset_of!(audio_ext_clk_priv, clk_name)];
const _: [(); 120] = [(); core::mem::offset_of!(audio_ext_clk_priv, lpass_core_hwvote_client_handle)];
const _: [(); 124] = [(); core::mem::offset_of!(audio_ext_clk_priv, lpass_audio_hwvote_client_handle)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_cfg {
    pub clk_id: u32, // offset=0
    pub clk_freq_in_hz: u32, // offset=4
    pub clk_attri: u32, // offset=8
    pub clk_root: u32, // offset=12
}
unsafe impl Sync for clk_cfg {}
const _: [(); 16] = [(); core::mem::size_of::<clk_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<clk_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_cfg, clk_id)];
const _: [(); 4] = [(); core::mem::offset_of!(clk_cfg, clk_freq_in_hz)];
const _: [(); 8] = [(); core::mem::offset_of!(clk_cfg, clk_attri)];
const _: [(); 12] = [(); core::mem::offset_of!(clk_cfg, clk_root)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_fixed_factor {
    pub hw: clk_hw, // offset=0
    pub mult: u32, // offset=24
    pub div: u32, // offset=28
    _pad_0: [u8; 16],
}
unsafe impl Sync for clk_fixed_factor {}
const _: [(); 48] = [(); core::mem::size_of::<clk_fixed_factor>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_fixed_factor>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_fixed_factor, hw)];
const _: [(); 24] = [(); core::mem::offset_of!(clk_fixed_factor, mult)];
const _: [(); 28] = [(); core::mem::offset_of!(clk_fixed_factor, div)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_hw {
    _pad_0: [u8; 16],
    pub init: *const clk_init_data, // offset=16
}
unsafe impl Sync for clk_hw {}
const _: [(); 24] = [(); core::mem::size_of::<clk_hw>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_hw>()];
const _: [(); 16] = [(); core::mem::offset_of!(clk_hw, init)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_init_data {
    pub name: *const u8, // offset=0
    pub ops: *const clk_ops, // offset=8
    pub parent_names: *const *const u8, // offset=16
    _pad_0: [u8; 16],
    pub num_parents: u8, // offset=40
    _pad_1: [u8; 15],
}
unsafe impl Sync for clk_init_data {}
const _: [(); 56] = [(); core::mem::size_of::<clk_init_data>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_init_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_init_data, name)];
const _: [(); 8] = [(); core::mem::offset_of!(clk_init_data, ops)];
const _: [(); 16] = [(); core::mem::offset_of!(clk_init_data, parent_names)];
const _: [(); 40] = [(); core::mem::offset_of!(clk_init_data, num_parents)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_onecell_data {
    pub clks: *mut *mut clk, // offset=0
    pub clk_num: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for clk_onecell_data {}
const _: [(); 16] = [(); core::mem::size_of::<clk_onecell_data>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_onecell_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_onecell_data, clks)];
const _: [(); 8] = [(); core::mem::offset_of!(clk_onecell_data, clk_num)];

// kernel-abi | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_ops {
    pub prepare: Option<unsafe extern "C" fn(*mut clk_hw) -> i32>, // offset=0
    pub unprepare: Option<unsafe extern "C" fn(*mut clk_hw)>, // offset=8
    _pad_0: [u8; 88],
    pub get_parent: Option<unsafe extern "C" fn(*mut clk_hw) -> u8>, // offset=104
    _pad_1: [u8; 104],
}
unsafe impl Sync for clk_ops {}
const _: [(); 216] = [(); core::mem::size_of::<clk_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_ops, prepare)];
const _: [(); 8] = [(); core::mem::offset_of!(clk_ops, unprepare)];
const _: [(); 104] = [(); core::mem::offset_of!(clk_ops, get_parent)];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct firmware_cal {
    _pad_0: [u8; 16],
}
unsafe impl Sync for firmware_cal {}
const _: [(); 16] = [(); core::mem::size_of::<firmware_cal>()];
const _: [(); 8] = [(); core::mem::align_of::<firmware_cal>()];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_info {
    pub fw: [*mut firmware_cal; 4], // offset=0
    _pad_0: [u8; 8],
    pub wcdcal_state: [u64; 4], // offset=40
    pub lock: mutex, // offset=72
}
unsafe impl Sync for fw_info {}
const _: [(); 96] = [(); core::mem::size_of::<fw_info>()];
const _: [(); 8] = [(); core::mem::align_of::<fw_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(fw_info, fw)];
const _: [(); 40] = [(); core::mem::offset_of!(fw_info, wcdcal_state)];
const _: [(); 72] = [(); core::mem::offset_of!(fw_info, lock)];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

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

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_phandle_args {
    _pad_0: [u8; 80],
}
unsafe impl Sync for of_phandle_args {}
const _: [(); 80] = [(); core::mem::size_of::<of_phandle_args>()];
const _: [(); 8] = [(); core::mem::align_of::<of_phandle_args>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pgprot_t {
    pub pgprot: u64, // offset=0
}
unsafe impl Sync for pgprot_t {}
const _: [(); 8] = [(); core::mem::size_of::<pgprot_t>()];
const _: [(); 8] = [(); core::mem::align_of::<pgprot_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(pgprot_t, pgprot)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl {}

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl_info {
    pub pinctrl: *mut pinctrl, // offset=0
    pub sleep: *mut pinctrl_state, // offset=8
    pub active: *mut pinctrl_state, // offset=16
    pub base: *mut u8, // offset=24
}
unsafe impl Sync for pinctrl_info {}
const _: [(); 32] = [(); core::mem::size_of::<pinctrl_info>()];
const _: [(); 8] = [(); core::mem::align_of::<pinctrl_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(pinctrl_info, pinctrl)];
const _: [(); 8] = [(); core::mem::offset_of!(pinctrl_info, sleep)];
const _: [(); 16] = [(); core::mem::offset_of!(pinctrl_info, active)];
const _: [(); 24] = [(); core::mem::offset_of!(pinctrl_info, base)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pinctrl_state { _opaque: [u8; 0] }
unsafe impl Sync for pinctrl_state {}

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

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component {
    _pad_0: [u8; 16],
    pub dev: *mut device, // offset=16
    _pad_1: [u8; 232],
}
unsafe impl Sync for snd_soc_component {}
const _: [(); 256] = [(); core::mem::size_of::<snd_soc_component>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_component, dev)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_clsh_cdc_info {
    pub state: u8, // offset=0
    _pad_0: [u8; 3],
    pub flyback_users: i32, // offset=4
    pub buck_users: i32, // offset=8
    pub interpolator_modes: [i32; 5], // offset=12
}
unsafe impl Sync for wcd_clsh_cdc_info {}
const _: [(); 32] = [(); core::mem::size_of::<wcd_clsh_cdc_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wcd_clsh_cdc_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_clsh_cdc_info, state)];
const _: [(); 4] = [(); core::mem::offset_of!(wcd_clsh_cdc_info, flyback_users)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_clsh_cdc_info, buck_users)];
const _: [(); 12] = [(); core::mem::offset_of!(wcd_clsh_cdc_info, interpolator_modes)];

