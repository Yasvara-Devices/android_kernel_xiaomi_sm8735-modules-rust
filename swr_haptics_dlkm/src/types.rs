// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_swr_haptics_c_60_1_
pub const HAP_SSR_RECOVERY: u32 = 1 as u32;
pub const HAP_RUNTIME_EN: u32 = 2 as u32;
pub const HAP_ENUM_AFTER_SSR: u32 = 4 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_swr_haptics_c_78_1_
pub const HAPTICS_PCM_PORT_IDX: u32 = 0 as u32;
pub const HAPTICS_VI_PORT_IDX: u32 = 1 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_swr_haptics_c_83_1_
pub const PORT_ID_DT_IDX: u32 = 0 as u32;
pub const NUM_CH_DT_IDX: u32 = 1 as u32;
pub const CH_MASK_DT_IDX: u32 = 2 as u32;
pub const CH_RATE_DT_IDX: u32 = 3 as u32;
pub const PORT_TYPE_DT_IDX: u32 = 4 as u32;
pub const NUM_SWR_PORT_DT_PARAMS: u32 = 5 as u32;

// enum pmic_type
pub const PM8350B: u32 = 1 as u32;
pub const PM8550B: u32 = 2 as u32;
pub const PMIH010X: u32 = 3 as u32;

// enum regcache_type
pub const REGCACHE_NONE: u32 = 0 as u32;
pub const REGCACHE_RBTREE: u32 = 1 as u32;
pub const REGCACHE_FLAT: u32 = 2 as u32;
pub const REGCACHE_MAPLE: u32 = 3 as u32;
pub const REGCACHE_FLAT_S: u32 = 4 as u32;

// enum regmap_endian
pub const REGMAP_ENDIAN_DEFAULT: u32 = 0 as u32;
pub const REGMAP_ENDIAN_BIG: u32 = 1 as u32;
pub const REGMAP_ENDIAN_LITTLE: u32 = 2 as u32;
pub const REGMAP_ENDIAN_NATIVE: u32 = 3 as u32;

// enum snd_soc_dapm_type
pub const snd_soc_dapm_input: u32 = 0 as u32;
pub const snd_soc_dapm_output: u32 = 1 as u32;
pub const snd_soc_dapm_mux: u32 = 2 as u32;
pub const snd_soc_dapm_mux_named_ctl: u32 = 3 as u32;
pub const snd_soc_dapm_demux: u32 = 4 as u32;
pub const snd_soc_dapm_mixer: u32 = 5 as u32;
pub const snd_soc_dapm_mixer_named_ctl: u32 = 6 as u32;
pub const snd_soc_dapm_pga: u32 = 7 as u32;
pub const snd_soc_dapm_out_drv: u32 = 8 as u32;
pub const snd_soc_dapm_adc: u32 = 9 as u32;
pub const snd_soc_dapm_dac: u32 = 10 as u32;
pub const snd_soc_dapm_micbias: u32 = 11 as u32;
pub const snd_soc_dapm_mic: u32 = 12 as u32;
pub const snd_soc_dapm_hp: u32 = 13 as u32;
pub const snd_soc_dapm_spk: u32 = 14 as u32;
pub const snd_soc_dapm_line: u32 = 15 as u32;
pub const snd_soc_dapm_switch: u32 = 16 as u32;
pub const snd_soc_dapm_vmid: u32 = 17 as u32;
pub const snd_soc_dapm_pre: u32 = 18 as u32;
pub const snd_soc_dapm_post: u32 = 19 as u32;
pub const snd_soc_dapm_supply: u32 = 20 as u32;
pub const snd_soc_dapm_pinctrl: u32 = 21 as u32;
pub const snd_soc_dapm_regulator_supply: u32 = 22 as u32;
pub const snd_soc_dapm_clock_supply: u32 = 23 as u32;
pub const snd_soc_dapm_aif_in: u32 = 24 as u32;
pub const snd_soc_dapm_aif_out: u32 = 25 as u32;
pub const snd_soc_dapm_siggen: u32 = 26 as u32;
pub const snd_soc_dapm_sink: u32 = 27 as u32;
pub const snd_soc_dapm_dai_in: u32 = 28 as u32;
pub const snd_soc_dapm_dai_out: u32 = 29 as u32;
pub const snd_soc_dapm_dai_link: u32 = 30 as u32;
pub const snd_soc_dapm_kcontrol: u32 = 31 as u32;
pub const snd_soc_dapm_buffer: u32 = 32 as u32;
pub const snd_soc_dapm_scheduler: u32 = 33 as u32;
pub const snd_soc_dapm_effect: u32 = 34 as u32;
pub const snd_soc_dapm_src: u32 = 35 as u32;
pub const snd_soc_dapm_asrc: u32 = 36 as u32;
pub const snd_soc_dapm_encoder: u32 = 37 as u32;
pub const snd_soc_dapm_decoder: u32 = 38 as u32;
pub const SND_SOC_DAPM_TYPE_COUNT: u32 = 39 as u32;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0b01529f30d9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0b01529f30d9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0b01529f30d9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0b01529f30d9>()];

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_22061f50012e {
    pub integer: __anon_rec_6006e692aa3f,
    pub _kforge_size_pad: [u8; 1024],
}
unsafe impl Sync for __anon_rec_22061f50012e {}
const _: [(); 1024] = [(); core::mem::size_of::<__anon_rec_22061f50012e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_22061f50012e>()];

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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8af87d8e3cda {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8af87d8e3cda {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8af87d8e3cda>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8af87d8e3cda>()];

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
pub struct __anon_rec_90014496c015 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_90014496c015 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_90014496c015>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_90014496c015>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9001449e91c3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9001449e91c3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9001449e91c3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9001449e91c3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_900144a2fd71 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_900144a2fd71 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_900144a2fd71>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_900144a2fd71>()];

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

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_ops {
    _pad_0: [u8; 16],
    pub suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=16
    pub resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=24
    _pad_1: [u8; 152],
}
unsafe impl Sync for dev_pm_ops {}
const _: [(); 184] = [(); core::mem::size_of::<dev_pm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(dev_pm_ops, suspend)];
const _: [(); 24] = [(); core::mem::offset_of!(dev_pm_ops, resume)];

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
    _pad_1: [u8; 16],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_2: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_3: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct notifier_block {
    pub notifier_call: Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    pub data: *const core::ffi::c_void, // offset=192
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];
const _: [(); 192] = [(); core::mem::offset_of!(of_device_id, data)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct property {
    _pad_0: [u8; 104],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reg_default {
    pub reg: u32, // offset=0
    pub def: u32, // offset=4
}
unsafe impl Sync for reg_default {}
const _: [(); 8] = [(); core::mem::size_of::<reg_default>()];
const _: [(); 4] = [(); core::mem::align_of::<reg_default>()];
const _: [(); 0] = [(); core::mem::offset_of!(reg_default, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(reg_default, def)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap { _opaque: [u8; 0] }
unsafe impl Sync for regmap {}

// kernel-abi | clang sizeof=328 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap_config {
    _pad_0: [u8; 8],
    pub reg_bits: i32, // offset=8
    _pad_1: [u8; 16],
    pub val_bits: i32, // offset=28
    pub writeable_reg: Option<unsafe extern "C" fn(*mut device, u32) -> bool>, // offset=32
    pub readable_reg: Option<unsafe extern "C" fn(*mut device, u32) -> bool>, // offset=40
    pub volatile_reg: Option<unsafe extern "C" fn(*mut device, u32) -> bool>, // offset=48
    _pad_2: [u8; 112],
    pub max_register: u32, // offset=168
    _pad_3: [u8; 52],
    pub reg_defaults: *const reg_default, // offset=224
    pub num_reg_defaults: u32, // offset=232
    _pad_4: [u8; 12],
    pub cache_type: u32, // offset=248
    _pad_5: [u8; 40],
    pub can_multi_write: bool, // offset=292
    _pad_6: [u8; 11],
    pub reg_format_endian: u32, // offset=304
    pub val_format_endian: u32, // offset=308
    _pad_7: [u8; 16],
}
unsafe impl Sync for regmap_config {}
const _: [(); 328] = [(); core::mem::size_of::<regmap_config>()];
const _: [(); 8] = [(); core::mem::align_of::<regmap_config>()];
const _: [(); 8] = [(); core::mem::offset_of!(regmap_config, reg_bits)];
const _: [(); 28] = [(); core::mem::offset_of!(regmap_config, val_bits)];
const _: [(); 32] = [(); core::mem::offset_of!(regmap_config, writeable_reg)];
const _: [(); 40] = [(); core::mem::offset_of!(regmap_config, readable_reg)];
const _: [(); 48] = [(); core::mem::offset_of!(regmap_config, volatile_reg)];
const _: [(); 168] = [(); core::mem::offset_of!(regmap_config, max_register)];
const _: [(); 224] = [(); core::mem::offset_of!(regmap_config, reg_defaults)];
const _: [(); 232] = [(); core::mem::offset_of!(regmap_config, num_reg_defaults)];
const _: [(); 248] = [(); core::mem::offset_of!(regmap_config, cache_type)];
const _: [(); 292] = [(); core::mem::offset_of!(regmap_config, can_multi_write)];
const _: [(); 304] = [(); core::mem::offset_of!(regmap_config, reg_format_endian)];
const _: [(); 308] = [(); core::mem::offset_of!(regmap_config, val_format_endian)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator { _opaque: [u8; 0] }
unsafe impl Sync for regulator {}

// kernel-abi | clang sizeof=272 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_ctl_elem_info {
    _pad_0: [u8; 272],
}
unsafe impl Sync for snd_ctl_elem_info {}
const _: [(); 272] = [(); core::mem::size_of::<snd_ctl_elem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_ctl_elem_info>()];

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
    _pad_0: [u8; 128],
    pub private_data: *mut core::ffi::c_void, // offset=128
    _pad_1: [u8; 8],
}
unsafe impl Sync for snd_kcontrol {}
const _: [(); 144] = [(); core::mem::size_of::<snd_kcontrol>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol>()];
const _: [(); 128] = [(); core::mem::offset_of!(snd_kcontrol, private_data)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_kcontrol_new {
    pub iface: i32, // offset=0
    _pad_0: [u8; 12],
    pub name: *const u8, // offset=16
    _pad_1: [u8; 16],
    pub info: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_info) -> i32>, // offset=40
    pub get: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>, // offset=48
    pub put: Option<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>, // offset=56
    _pad_2: [u8; 8],
    pub private_value: u64, // offset=72
}
unsafe impl Sync for snd_kcontrol_new {}
const _: [(); 80] = [(); core::mem::size_of::<snd_kcontrol_new>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol_new>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_kcontrol_new, iface)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_kcontrol_new, name)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_kcontrol_new, info)];
const _: [(); 48] = [(); core::mem::offset_of!(snd_kcontrol_new, get)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_kcontrol_new, put)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_kcontrol_new, private_value)];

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

// kernel-abi | clang sizeof=392 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component_driver {
    pub name: *const u8, // offset=0
    pub controls: *const snd_kcontrol_new, // offset=8
    pub num_controls: u32, // offset=16
    _pad_0: [u8; 4],
    pub dapm_widgets: *const snd_soc_dapm_widget, // offset=24
    pub num_dapm_widgets: u32, // offset=32
    _pad_1: [u8; 4],
    pub dapm_routes: *const snd_soc_dapm_route, // offset=40
    pub num_dapm_routes: u32, // offset=48
    _pad_2: [u8; 4],
    pub probe: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=56
    _pad_3: [u8; 8],
    pub remove: Option<unsafe extern "C" fn(*mut snd_soc_component)>, // offset=72
    _pad_4: [u8; 312],
}
unsafe impl Sync for snd_soc_component_driver {}
const _: [(); 392] = [(); core::mem::size_of::<snd_soc_component_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_component_driver, name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_component_driver, controls)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_component_driver, num_controls)];
const _: [(); 24] = [(); core::mem::offset_of!(snd_soc_component_driver, dapm_widgets)];
const _: [(); 32] = [(); core::mem::offset_of!(snd_soc_component_driver, num_dapm_widgets)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_soc_component_driver, dapm_routes)];
const _: [(); 48] = [(); core::mem::offset_of!(snd_soc_component_driver, num_dapm_routes)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_soc_component_driver, probe)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_soc_component_driver, remove)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 144],
    pub playback: snd_soc_pcm_stream, // offset=152
    _pad_1: [u8; 8],
}
unsafe impl Sync for snd_soc_dai_driver {}
const _: [(); 208] = [(); core::mem::size_of::<snd_soc_dai_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dai_driver, name)];
const _: [(); 152] = [(); core::mem::offset_of!(snd_soc_dai_driver, playback)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dapm_context { _opaque: [u8; 0] }
unsafe impl Sync for snd_soc_dapm_context {}

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dapm_route {
    pub sink: *const u8, // offset=0
    pub control: *const u8, // offset=8
    pub source: *const u8, // offset=16
    _pad_0: [u8; 72],
}
unsafe impl Sync for snd_soc_dapm_route {}
const _: [(); 96] = [(); core::mem::size_of::<snd_soc_dapm_route>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dapm_route>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dapm_route, sink)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dapm_route, control)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_dapm_route, source)];

// kernel-abi | clang sizeof=320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dapm_widget {
    pub id: u32, // offset=0
    _pad_0: [u8; 4],
    pub name: *const u8, // offset=8
    _pad_1: [u8; 24],
    pub dapm: *mut snd_soc_dapm_context, // offset=40
    _pad_2: [u8; 24],
    pub reg: i32, // offset=72
    pub shift: u8, // offset=76
    _pad_3: [u8; 3],
    pub mask: u32, // offset=80
    pub on_val: u32, // offset=84
    pub off_val: u32, // offset=88
    _pad_4: [u8; 20],
    pub event_flags: u16, // offset=112
    _pad_5: [u8; 6],
    pub event: Option<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>, // offset=120
    pub num_kcontrols: i32, // offset=128
    _pad_6: [u8; 4],
    pub kcontrol_news: *const snd_kcontrol_new, // offset=136
    _pad_7: [u8; 176],
}
unsafe impl Sync for snd_soc_dapm_widget {}
const _: [(); 320] = [(); core::mem::size_of::<snd_soc_dapm_widget>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dapm_widget>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dapm_widget, id)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dapm_widget, name)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_soc_dapm_widget, dapm)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_soc_dapm_widget, reg)];
const _: [(); 76] = [(); core::mem::offset_of!(snd_soc_dapm_widget, shift)];
const _: [(); 80] = [(); core::mem::offset_of!(snd_soc_dapm_widget, mask)];
const _: [(); 84] = [(); core::mem::offset_of!(snd_soc_dapm_widget, on_val)];
const _: [(); 88] = [(); core::mem::offset_of!(snd_soc_dapm_widget, off_val)];
const _: [(); 112] = [(); core::mem::offset_of!(snd_soc_dapm_widget, event_flags)];
const _: [(); 120] = [(); core::mem::offset_of!(snd_soc_dapm_widget, event)];
const _: [(); 128] = [(); core::mem::offset_of!(snd_soc_dapm_widget, num_kcontrols)];
const _: [(); 136] = [(); core::mem::offset_of!(snd_soc_dapm_widget, kcontrol_news)];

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

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct soc_mixer_control {
    pub min: i32, // offset=0
    pub max: i32, // offset=4
    _pad_0: [u8; 4],
    pub reg: i32, // offset=12
    pub rreg: i32, // offset=16
    pub shift: u32, // offset=20
    pub rshift: u32, // offset=24
    _pad_1: [u8; 4],
    pub sign_bit: u32, // offset=32
    _pad_2: [u8; 68],
}
unsafe impl Sync for soc_mixer_control {}
impl soc_mixer_control {
    #[inline(always)]
    pub const unsafe fn __bf_get_autodisable(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(36);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_autodisable(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(36);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_invert(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(36);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_invert(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(36);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 104] = [(); core::mem::size_of::<soc_mixer_control>()];
const _: [(); 8] = [(); core::mem::align_of::<soc_mixer_control>()];
const _: [(); 0] = [(); core::mem::offset_of!(soc_mixer_control, min)];
const _: [(); 4] = [(); core::mem::offset_of!(soc_mixer_control, max)];
const _: [(); 12] = [(); core::mem::offset_of!(soc_mixer_control, reg)];
const _: [(); 16] = [(); core::mem::offset_of!(soc_mixer_control, rreg)];
const _: [(); 20] = [(); core::mem::offset_of!(soc_mixer_control, shift)];
const _: [(); 24] = [(); core::mem::offset_of!(soc_mixer_control, rshift)];
const _: [(); 32] = [(); core::mem::offset_of!(soc_mixer_control, sign_bit)];

// kernel-abi | clang sizeof=928 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_device {
    _pad_0: [u8; 64],
    pub dev_num: u8, // offset=64
    _pad_1: [u8; 7],
    pub dev: device, // offset=72
    pub addr: u64, // offset=896
    _pad_2: [u8; 24],
}
unsafe impl Sync for swr_device {}
const _: [(); 928] = [(); core::mem::size_of::<swr_device>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_device>()];
const _: [(); 64] = [(); core::mem::offset_of!(swr_device, dev_num)];
const _: [(); 72] = [(); core::mem::offset_of!(swr_device, dev)];
const _: [(); 896] = [(); core::mem::offset_of!(swr_device, addr)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_device_id {
    pub name: [u8; 32], // offset=0
    pub driver_data: u64, // offset=32
}
unsafe impl Sync for swr_device_id {}
const _: [(); 40] = [(); core::mem::size_of::<swr_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_device_id, name)];
const _: [(); 32] = [(); core::mem::offset_of!(swr_device_id, driver_data)];

// kernel-abi | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_driver {
    pub probe: Option<unsafe extern "C" fn(*mut swr_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut swr_device) -> i32>, // offset=8
    _pad_0: [u8; 24],
    pub device_up: Option<unsafe extern "C" fn(*mut swr_device) -> i32>, // offset=40
    pub device_down: Option<unsafe extern "C" fn(*mut swr_device) -> i32>, // offset=48
    _pad_1: [u8; 8],
    pub driver: device_driver, // offset=64
    pub id_table: *const swr_device_id, // offset=216
}
unsafe impl Sync for swr_driver {}
const _: [(); 224] = [(); core::mem::size_of::<swr_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(swr_driver, remove)];
const _: [(); 40] = [(); core::mem::offset_of!(swr_driver, device_up)];
const _: [(); 48] = [(); core::mem::offset_of!(swr_driver, device_down)];
const _: [(); 64] = [(); core::mem::offset_of!(swr_driver, driver)];
const _: [(); 216] = [(); core::mem::offset_of!(swr_driver, id_table)];

// module-local | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_haptics_dev {
    pub dev: *mut device, // offset=0
    pub swr_slave: *mut swr_device, // offset=8
    pub component: *mut snd_soc_component, // offset=16
    pub regmap: *mut regmap, // offset=24
    pub port: swr_port, // offset=32
    pub vi_port: swr_port, // offset=44
    pub slave_vdd: *mut regulator, // offset=56
    pub hpwr_vreg: *mut regulator, // offset=64
    pub hboost_nb: notifier_block, // offset=72
    pub ssr_nb: notifier_block, // offset=96
    pub play_lock: mutex, // offset=120
    pub ssr_handle: *mut core::ffi::c_void, // offset=144
    pub hpwr_voltage_mv: u32, // offset=152
    pub slave_enabled: bool, // offset=156
    pub in_play: bool, // offset=157
    pub hpwr_vreg_enabled: bool, // offset=158
    pub ssr_recovery: bool, // offset=159
    pub vmax: u8, // offset=160
    pub clamped_vmax: u8, // offset=161
    pub flags: u8, // offset=162
    pub visense_enable: u8, // offset=163
    pub is_ssr: bool, // offset=164
    _pad_0: [u8; 3],
}
unsafe impl Sync for swr_haptics_dev {}
const _: [(); 168] = [(); core::mem::size_of::<swr_haptics_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_haptics_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_haptics_dev, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(swr_haptics_dev, swr_slave)];
const _: [(); 16] = [(); core::mem::offset_of!(swr_haptics_dev, component)];
const _: [(); 24] = [(); core::mem::offset_of!(swr_haptics_dev, regmap)];
const _: [(); 32] = [(); core::mem::offset_of!(swr_haptics_dev, port)];
const _: [(); 44] = [(); core::mem::offset_of!(swr_haptics_dev, vi_port)];
const _: [(); 56] = [(); core::mem::offset_of!(swr_haptics_dev, slave_vdd)];
const _: [(); 64] = [(); core::mem::offset_of!(swr_haptics_dev, hpwr_vreg)];
const _: [(); 72] = [(); core::mem::offset_of!(swr_haptics_dev, hboost_nb)];
const _: [(); 96] = [(); core::mem::offset_of!(swr_haptics_dev, ssr_nb)];
const _: [(); 120] = [(); core::mem::offset_of!(swr_haptics_dev, play_lock)];
const _: [(); 144] = [(); core::mem::offset_of!(swr_haptics_dev, ssr_handle)];
const _: [(); 152] = [(); core::mem::offset_of!(swr_haptics_dev, hpwr_voltage_mv)];
const _: [(); 156] = [(); core::mem::offset_of!(swr_haptics_dev, slave_enabled)];
const _: [(); 157] = [(); core::mem::offset_of!(swr_haptics_dev, in_play)];
const _: [(); 158] = [(); core::mem::offset_of!(swr_haptics_dev, hpwr_vreg_enabled)];
const _: [(); 159] = [(); core::mem::offset_of!(swr_haptics_dev, ssr_recovery)];
const _: [(); 160] = [(); core::mem::offset_of!(swr_haptics_dev, vmax)];
const _: [(); 161] = [(); core::mem::offset_of!(swr_haptics_dev, clamped_vmax)];
const _: [(); 162] = [(); core::mem::offset_of!(swr_haptics_dev, flags)];
const _: [(); 163] = [(); core::mem::offset_of!(swr_haptics_dev, visense_enable)];
const _: [(); 164] = [(); core::mem::offset_of!(swr_haptics_dev, is_ssr)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_port {
    pub port_id: u8, // offset=0
    pub ch_mask: u8, // offset=1
    _pad_0: [u8; 2],
    pub ch_rate: u32, // offset=4
    pub num_ch: u8, // offset=8
    pub port_type: u8, // offset=9
    _pad_1: [u8; 2],
}
unsafe impl Sync for swr_port {}
const _: [(); 12] = [(); core::mem::size_of::<swr_port>()];
const _: [(); 4] = [(); core::mem::align_of::<swr_port>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_port, port_id)];
const _: [(); 1] = [(); core::mem::offset_of!(swr_port, ch_mask)];
const _: [(); 4] = [(); core::mem::offset_of!(swr_port, ch_rate)];
const _: [(); 8] = [(); core::mem::offset_of!(swr_port, num_ch)];
const _: [(); 9] = [(); core::mem::offset_of!(swr_port, port_type)];

