// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_wsa884x_wsa884x_c_161_1_
pub const WSA8840: u32 = 0 as u32;
pub const WSA8845: u32 = 5 as u32;
pub const WSA8845H: u32 = 12 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_wsa884x_wsa884x_c_167_1_
pub const SPKR_STATUS: u32 = 0 as u32;
pub const WSA_SUPPLIES_LPM_MODE: u32 = 1 as u32;
pub const SPKR_ADIE_LB: u32 = 2 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_wsa884x_wsa884x_c_173_1_
pub const COMP_PORT_EN_STATUS_BIT: u32 = 0 as u32;
pub const VI_PORT_EN_STATUS_BIT: u32 = 1 as u32;
pub const PBR_PORT_EN_STATUS_BIT: u32 = 2 as u32;
pub const CPS_PORT_EN_STATUS_BIT: u32 = 3 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_wsa884x_wsa884x_c_179_1_
pub const WSA884X_IRQ_INT_SAF2WAR: u32 = 0 as u32;
pub const WSA884X_IRQ_INT_WAR2SAF: u32 = 1 as u32;
pub const WSA884X_IRQ_INT_DISABLE: u32 = 2 as u32;
pub const WSA884X_IRQ_INT_OCP: u32 = 3 as u32;
pub const WSA884X_IRQ_INT_CLIP: u32 = 4 as u32;
pub const WSA884X_IRQ_INT_PDM_WD: u32 = 5 as u32;
pub const WSA884X_IRQ_INT_CLK_WD: u32 = 6 as u32;
pub const WSA884X_IRQ_INT_INTR_PIN: u32 = 7 as u32;
pub const WSA884X_IRQ_INT_UVLO: u32 = 8 as u32;
pub const WSA884X_IRQ_INT_PA_ON_ERR: u32 = 9 as u32;
pub const WSA884X_NUM_IRQS: u32 = 10 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_wsa884x_wsa884x_c_67_1_
pub const IDLE_DETECT: u32 = 0 as u32;
pub const NG1: u32 = 1 as u32;
pub const NG2: u32 = 2 as u32;
pub const NG3: u32 = 3 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_wsa884x_wsa884x_c_83_1_
pub const COMP_OFFSET0: u32 = 0 as u32;
pub const COMP_OFFSET1: u32 = 1 as u32;
pub const COMP_OFFSET2: u32 = 2 as u32;
pub const COMP_OFFSET3: u32 = 3 as u32;
pub const COMP_OFFSET4: u32 = 4 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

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

// enum snd_soc_bias_level
pub const SND_SOC_BIAS_OFF: u32 = 0 as u32;
pub const SND_SOC_BIAS_STANDBY: u32 = 1 as u32;
pub const SND_SOC_BIAS_PREPARE: u32 = 2 as u32;
pub const SND_SOC_BIAS_ON: u32 = 3 as u32;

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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_22525d2bad60 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_22525d2bad60 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_22525d2bad60>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_22525d2bad60>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3ac64bfd1f49 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3ac64bfd1f49 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3ac64bfd1f49>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3ac64bfd1f49>()];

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
pub struct __anon_rec_8136a6eea939 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8136a6eea939 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8136a6eea939>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8136a6eea939>()];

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
pub struct __anon_rec_903f5048d9fc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_903f5048d9fc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_903f5048d9fc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_903f5048d9fc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aa36aab0b0e4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aa36aab0b0e4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aa36aab0b0e4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aa36aab0b0e4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aa36aad9d4a6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aa36aad9d4a6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aa36aad9d4a6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aa36aad9d4a6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ca1991063ea6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ca1991063ea6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ca1991063ea6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ca1991063ea6>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_e44448789352 {
    pub ops: *const snd_info_entry_ops,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_e44448789352 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_e44448789352>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_e44448789352>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cdc_regulator {
    _pad_0: [u8; 32],
}
unsafe impl Sync for cdc_regulator {}
const _: [(); 32] = [(); core::mem::size_of::<cdc_regulator>()];
const _: [(); 8] = [(); core::mem::align_of::<cdc_regulator>()];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_ops {
    _pad_0: [u8; 64],
    pub suspend_late: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=64
    pub resume_early: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=72
    _pad_1: [u8; 104],
}
unsafe impl Sync for dev_pm_ops {}
const _: [(); 184] = [(); core::mem::size_of::<dev_pm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_ops>()];
const _: [(); 64] = [(); core::mem::offset_of!(dev_pm_ops, suspend_late)];
const _: [(); 72] = [(); core::mem::offset_of!(dev_pm_ops, resume_early)];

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

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 24],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 144],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    _pad_0: [u8; 24],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 64],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 168],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 552],
    pub i_private: *mut core::ffi::c_void, // offset=552
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 552] = [(); core::mem::offset_of!(inode, i_private)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct irq_domain {
    _pad_0: [u8; 176],
}
unsafe impl Sync for irq_domain {}
const _: [(); 176] = [(); core::mem::size_of::<irq_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<irq_domain>()];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_dir_entry { _opaque: [u8; 0] }
unsafe impl Sync for proc_dir_entry {}

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct proc_ops {
    _pad_0: [u8; 16],
    pub proc_read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=16
    _pad_1: [u8; 64],
}
unsafe impl Sync for proc_ops {}
const _: [(); 88] = [(); core::mem::size_of::<proc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<proc_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(proc_ops, proc_read)];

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
    _pad_5: [u8; 37],
    pub use_single_read: bool, // offset=289
    _pad_6: [u8; 2],
    pub can_multi_write: bool, // offset=292
    _pad_7: [u8; 11],
    pub reg_format_endian: u32, // offset=304
    pub val_format_endian: u32, // offset=308
    _pad_8: [u8; 16],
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
const _: [(); 289] = [(); core::mem::offset_of!(regmap_config, use_single_read)];
const _: [(); 292] = [(); core::mem::offset_of!(regmap_config, can_multi_write)];
const _: [(); 304] = [(); core::mem::offset_of!(regmap_config, reg_format_endian)];
const _: [(); 308] = [(); core::mem::offset_of!(regmap_config, val_format_endian)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap_irq {
    pub reg_offset: u32, // offset=0
    pub mask: u32, // offset=4
    _pad_0: [u8; 28],
}
unsafe impl Sync for regmap_irq {}
const _: [(); 36] = [(); core::mem::size_of::<regmap_irq>()];
const _: [(); 4] = [(); core::mem::align_of::<regmap_irq>()];
const _: [(); 0] = [(); core::mem::offset_of!(regmap_irq, reg_offset)];
const _: [(); 4] = [(); core::mem::offset_of!(regmap_irq, mask)];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap_irq_chip {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 28],
    pub status_base: u32, // offset=36
    pub mask_base: u32, // offset=40
    _pad_1: [u8; 4],
    pub ack_base: u32, // offset=48
    _pad_2: [u8; 20],
    pub num_regs: i32, // offset=72
    _pad_3: [u8; 4],
    pub irqs: *const regmap_irq, // offset=80
    pub num_irqs: i32, // offset=88
    _pad_4: [u8; 20],
    pub handle_post_irq: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=112
    _pad_5: [u8; 40],
    pub irq_drv_data: *mut core::ffi::c_void, // offset=160
}
unsafe impl Sync for regmap_irq_chip {}
impl regmap_irq_chip {
    #[inline(always)]
    pub const unsafe fn __bf_get_runtime_pm(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(69);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_runtime_pm(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(69);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_use_ack(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(68);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_use_ack(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(68);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 168] = [(); core::mem::size_of::<regmap_irq_chip>()];
const _: [(); 8] = [(); core::mem::align_of::<regmap_irq_chip>()];
const _: [(); 0] = [(); core::mem::offset_of!(regmap_irq_chip, name)];
const _: [(); 36] = [(); core::mem::offset_of!(regmap_irq_chip, status_base)];
const _: [(); 40] = [(); core::mem::offset_of!(regmap_irq_chip, mask_base)];
const _: [(); 48] = [(); core::mem::offset_of!(regmap_irq_chip, ack_base)];
const _: [(); 72] = [(); core::mem::offset_of!(regmap_irq_chip, num_regs)];
const _: [(); 80] = [(); core::mem::offset_of!(regmap_irq_chip, irqs)];
const _: [(); 88] = [(); core::mem::offset_of!(regmap_irq_chip, num_irqs)];
const _: [(); 112] = [(); core::mem::offset_of!(regmap_irq_chip, handle_post_irq)];
const _: [(); 160] = [(); core::mem::offset_of!(regmap_irq_chip, irq_drv_data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct regulator_bulk_data {
    _pad_0: [u8; 24],
}
unsafe impl Sync for regulator_bulk_data {}
const _: [(); 24] = [(); core::mem::size_of::<regulator_bulk_data>()];
const _: [(); 8] = [(); core::mem::align_of::<regulator_bulk_data>()];

// kernel-abi | clang sizeof=1520 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_card {
    _pad_0: [u8; 1520],
}
unsafe impl Sync for snd_card {}
const _: [(); 1520] = [(); core::mem::size_of::<snd_card>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_card>()];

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
pub struct snd_info_entry {
    _pad_0: [u8; 8],
    pub mode: u16, // offset=8
    _pad_1: [u8; 6],
    pub size: i64, // offset=16
    pub content: u16, // offset=24
    _pad_2: [u8; 6],
    pub c: __anon_rec_e44448789352, // offset=32
    _pad_3: [u8; 8],
    pub module: *mut module, // offset=56
    pub private_data: *mut core::ffi::c_void, // offset=64
    _pad_4: [u8; 72],
}
unsafe impl Sync for snd_info_entry {}
const _: [(); 144] = [(); core::mem::size_of::<snd_info_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_info_entry>()];
const _: [(); 8] = [(); core::mem::offset_of!(snd_info_entry, mode)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_info_entry, size)];
const _: [(); 24] = [(); core::mem::offset_of!(snd_info_entry, content)];
const _: [(); 32] = [(); core::mem::offset_of!(snd_info_entry, c)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_info_entry, module)];
const _: [(); 64] = [(); core::mem::offset_of!(snd_info_entry, private_data)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_info_entry_ops {
    _pad_0: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut snd_info_entry, *mut core::ffi::c_void, *mut file, *mut u8, u64, i64) -> i64>, // offset=16
    _pad_1: [u8; 40],
}
unsafe impl Sync for snd_info_entry_ops {}
const _: [(); 64] = [(); core::mem::size_of::<snd_info_entry_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_info_entry_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_info_entry_ops, read)];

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

// kernel-abi | clang sizeof=624 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_card {
    _pad_0: [u8; 56],
    pub snd_card: *mut snd_card, // offset=56
    _pad_1: [u8; 560],
}
unsafe impl Sync for snd_soc_card {}
const _: [(); 624] = [(); core::mem::size_of::<snd_soc_card>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_card>()];
const _: [(); 56] = [(); core::mem::offset_of!(snd_soc_card, snd_card)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component {
    _pad_0: [u8; 8],
    pub name_prefix: *const u8, // offset=8
    pub dev: *mut device, // offset=16
    pub card: *mut snd_soc_card, // offset=24
    _pad_1: [u8; 224],
}
unsafe impl Sync for snd_soc_component {}
const _: [(); 256] = [(); core::mem::size_of::<snd_soc_component>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component>()];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_component, name_prefix)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_component, dev)];
const _: [(); 24] = [(); core::mem::offset_of!(snd_soc_component, card)];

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
    pub suspend: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=80
    pub resume: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=88
    _pad_4: [u8; 296],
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
const _: [(); 80] = [(); core::mem::offset_of!(snd_soc_component_driver, suspend)];
const _: [(); 88] = [(); core::mem::offset_of!(snd_soc_component_driver, resume)];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct soc_enum {
    _pad_0: [u8; 8],
    pub items: u32, // offset=8
    _pad_1: [u8; 4],
    pub texts: *const *const u8, // offset=16
    _pad_2: [u8; 80],
}
unsafe impl Sync for soc_enum {}
const _: [(); 104] = [(); core::mem::size_of::<soc_enum>()];
const _: [(); 8] = [(); core::mem::align_of::<soc_enum>()];
const _: [(); 8] = [(); core::mem::offset_of!(soc_enum, items)];
const _: [(); 16] = [(); core::mem::offset_of!(soc_enum, texts)];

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

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_dev_frame_config {
    pub pp: *mut swr_port_params, // offset=0
}
unsafe impl Sync for swr_dev_frame_config {}
const _: [(); 8] = [(); core::mem::size_of::<swr_dev_frame_config>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_dev_frame_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_dev_frame_config, pp)];

// kernel-abi | clang sizeof=928 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_device {
    _pad_0: [u8; 64],
    pub dev_num: u8, // offset=64
    _pad_1: [u8; 7],
    pub dev: device, // offset=72
    pub addr: u64, // offset=896
    _pad_2: [u8; 8],
    pub slave_irq: *mut irq_domain, // offset=912
    pub slave_irq_pending: bool, // offset=920
    _pad_3: [u8; 7],
}
unsafe impl Sync for swr_device {}
const _: [(); 928] = [(); core::mem::size_of::<swr_device>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_device>()];
const _: [(); 64] = [(); core::mem::offset_of!(swr_device, dev_num)];
const _: [(); 72] = [(); core::mem::offset_of!(swr_device, dev)];
const _: [(); 896] = [(); core::mem::offset_of!(swr_device, addr)];
const _: [(); 912] = [(); core::mem::offset_of!(swr_device, slave_irq)];
const _: [(); 920] = [(); core::mem::offset_of!(swr_device, slave_irq_pending)];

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
    _pad_0: [u8; 48],
    pub driver: device_driver, // offset=64
    pub id_table: *const swr_device_id, // offset=216
}
unsafe impl Sync for swr_driver {}
const _: [(); 224] = [(); core::mem::size_of::<swr_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<swr_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(swr_driver, remove)];
const _: [(); 64] = [(); core::mem::offset_of!(swr_driver, driver)];
const _: [(); 216] = [(); core::mem::offset_of!(swr_driver, id_table)];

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

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swr_port_params {
    pub offset1: u32, // offset=0
    pub lane_ctrl: u32, // offset=4
}
unsafe impl Sync for swr_port_params {}
const _: [(); 8] = [(); core::mem::size_of::<swr_port_params>()];
const _: [(); 4] = [(); core::mem::align_of::<swr_port_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(swr_port_params, offset1)];
const _: [(); 4] = [(); core::mem::offset_of!(swr_port_params, lane_ctrl)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_irq_info {
    pub wcd_regmap_irq_chip: *mut regmap_irq_chip, // offset=0
    pub codec_name: *mut u8, // offset=8
    pub regmap: *mut regmap, // offset=16
    _pad_0: [u8; 8],
    pub dev: *mut device, // offset=32
}
unsafe impl Sync for wcd_irq_info {}
const _: [(); 40] = [(); core::mem::size_of::<wcd_irq_info>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_irq_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_irq_info, wcd_regmap_irq_chip)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_irq_info, codec_name)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd_irq_info, regmap)];
const _: [(); 32] = [(); core::mem::offset_of!(wcd_irq_info, dev)];

// module-local | clang sizeof=704 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wsa884x_priv {
    pub regmap: *mut regmap, // offset=0
    pub dev: *mut device, // offset=8
    pub swr_slave: *mut swr_device, // offset=16
    pub component: *mut snd_soc_component, // offset=24
    pub comp_enable: bool, // offset=32
    pub visense_enable: bool, // offset=33
    pub cps_enable: bool, // offset=34
    pub pbr_enable: bool, // offset=35
    pub ext_vdd_spk: bool, // offset=36
    pub dapm_bias_off: bool, // offset=37
    _pad_0: [u8; 2],
    pub port: [swr_port; 6], // offset=40
    pub global_pa_cnt: i32, // offset=112
    pub dev_mode: i32, // offset=116
    pub comp_offset: i32, // offset=120
    _pad_1: [u8; 4],
    pub res_lock: mutex, // offset=128
    pub entry: *mut snd_info_entry, // offset=152
    pub version_entry: *mut snd_info_entry, // offset=160
    pub variant_entry: *mut snd_info_entry, // offset=168
    pub wsa_rst_np: *mut device_node, // offset=176
    pub pa_mute: i32, // offset=184
    pub curr_temp: i32, // offset=188
    pub variant: i32, // offset=192
    pub version: i32, // offset=196
    pub pa_gain: u8, // offset=200
    _pad_2: [u8; 3],
    pub bat_cfg: u32, // offset=204
    pub rload: u32, // offset=208
    pub system_gain: u8, // offset=212
    _pad_3: [u8; 3],
    pub sys_gains: [u32; 4], // offset=216
    pub default_dev_mode: bool, // offset=232
    _pad_4: [u8; 3],
    pub min_gain: i32, // offset=236
    pub pa_aux_gain: i32, // offset=240
    pub dev_index: u8, // offset=244
    _pad_5: [u8; 3],
    pub virq: *mut irq_domain, // offset=248
    pub irq_info: wcd_irq_info, // offset=256
    pub wsa_port_params: [[swr_port_params; 6]; 4], // offset=296
    pub swr_wsa_port_params: [swr_dev_frame_config; 4], // offset=488
    pub debugfs_dent: *mut dentry, // offset=520
    pub debugfs_peek: *mut dentry, // offset=528
    pub debugfs_poke: *mut dentry, // offset=536
    pub debugfs_reg_dump: *mut dentry, // offset=544
    pub read_data: u32, // offset=552
    _pad_6: [u8; 4],
    pub parent_np: *mut device_node, // offset=560
    pub macro_np: *mut device_node, // offset=568
    pub parent_dev: *mut platform_device, // offset=576
    pub macro_dev: *mut platform_device, // offset=584
    pub parent_nblock: notifier_block, // offset=592
    pub handle: *mut core::ffi::c_void, // offset=616
    pub register_notifier: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut notifier_block, bool) -> i32>, // offset=624
    pub regulator: *mut cdc_regulator, // offset=632
    pub num_supplies: i32, // offset=640
    _pad_7: [u8; 4],
    pub supplies: *mut regulator_bulk_data, // offset=648
    pub status_mask: u64, // offset=656
    pub port_status_mask: u64, // offset=664
    pub dai_driver: *mut snd_soc_dai_driver, // offset=672
    pub driver: *mut snd_soc_component_driver, // offset=680
    pub noise_gate_mode: i32, // offset=688
    _pad_8: [u8; 4],
    pub wsa884x_proc_entry: *mut proc_dir_entry, // offset=696
}
unsafe impl Sync for wsa884x_priv {}
const _: [(); 704] = [(); core::mem::size_of::<wsa884x_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<wsa884x_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(wsa884x_priv, regmap)];
const _: [(); 8] = [(); core::mem::offset_of!(wsa884x_priv, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(wsa884x_priv, swr_slave)];
const _: [(); 24] = [(); core::mem::offset_of!(wsa884x_priv, component)];
const _: [(); 32] = [(); core::mem::offset_of!(wsa884x_priv, comp_enable)];
const _: [(); 33] = [(); core::mem::offset_of!(wsa884x_priv, visense_enable)];
const _: [(); 34] = [(); core::mem::offset_of!(wsa884x_priv, cps_enable)];
const _: [(); 35] = [(); core::mem::offset_of!(wsa884x_priv, pbr_enable)];
const _: [(); 36] = [(); core::mem::offset_of!(wsa884x_priv, ext_vdd_spk)];
const _: [(); 37] = [(); core::mem::offset_of!(wsa884x_priv, dapm_bias_off)];
const _: [(); 40] = [(); core::mem::offset_of!(wsa884x_priv, port)];
const _: [(); 112] = [(); core::mem::offset_of!(wsa884x_priv, global_pa_cnt)];
const _: [(); 116] = [(); core::mem::offset_of!(wsa884x_priv, dev_mode)];
const _: [(); 120] = [(); core::mem::offset_of!(wsa884x_priv, comp_offset)];
const _: [(); 128] = [(); core::mem::offset_of!(wsa884x_priv, res_lock)];
const _: [(); 152] = [(); core::mem::offset_of!(wsa884x_priv, entry)];
const _: [(); 160] = [(); core::mem::offset_of!(wsa884x_priv, version_entry)];
const _: [(); 168] = [(); core::mem::offset_of!(wsa884x_priv, variant_entry)];
const _: [(); 176] = [(); core::mem::offset_of!(wsa884x_priv, wsa_rst_np)];
const _: [(); 184] = [(); core::mem::offset_of!(wsa884x_priv, pa_mute)];
const _: [(); 188] = [(); core::mem::offset_of!(wsa884x_priv, curr_temp)];
const _: [(); 192] = [(); core::mem::offset_of!(wsa884x_priv, variant)];
const _: [(); 196] = [(); core::mem::offset_of!(wsa884x_priv, version)];
const _: [(); 200] = [(); core::mem::offset_of!(wsa884x_priv, pa_gain)];
const _: [(); 204] = [(); core::mem::offset_of!(wsa884x_priv, bat_cfg)];
const _: [(); 208] = [(); core::mem::offset_of!(wsa884x_priv, rload)];
const _: [(); 212] = [(); core::mem::offset_of!(wsa884x_priv, system_gain)];
const _: [(); 216] = [(); core::mem::offset_of!(wsa884x_priv, sys_gains)];
const _: [(); 232] = [(); core::mem::offset_of!(wsa884x_priv, default_dev_mode)];
const _: [(); 236] = [(); core::mem::offset_of!(wsa884x_priv, min_gain)];
const _: [(); 240] = [(); core::mem::offset_of!(wsa884x_priv, pa_aux_gain)];
const _: [(); 244] = [(); core::mem::offset_of!(wsa884x_priv, dev_index)];
const _: [(); 248] = [(); core::mem::offset_of!(wsa884x_priv, virq)];
const _: [(); 256] = [(); core::mem::offset_of!(wsa884x_priv, irq_info)];
const _: [(); 296] = [(); core::mem::offset_of!(wsa884x_priv, wsa_port_params)];
const _: [(); 488] = [(); core::mem::offset_of!(wsa884x_priv, swr_wsa_port_params)];
const _: [(); 520] = [(); core::mem::offset_of!(wsa884x_priv, debugfs_dent)];
const _: [(); 528] = [(); core::mem::offset_of!(wsa884x_priv, debugfs_peek)];
const _: [(); 536] = [(); core::mem::offset_of!(wsa884x_priv, debugfs_poke)];
const _: [(); 544] = [(); core::mem::offset_of!(wsa884x_priv, debugfs_reg_dump)];
const _: [(); 552] = [(); core::mem::offset_of!(wsa884x_priv, read_data)];
const _: [(); 560] = [(); core::mem::offset_of!(wsa884x_priv, parent_np)];
const _: [(); 568] = [(); core::mem::offset_of!(wsa884x_priv, macro_np)];
const _: [(); 576] = [(); core::mem::offset_of!(wsa884x_priv, parent_dev)];
const _: [(); 584] = [(); core::mem::offset_of!(wsa884x_priv, macro_dev)];
const _: [(); 592] = [(); core::mem::offset_of!(wsa884x_priv, parent_nblock)];
const _: [(); 616] = [(); core::mem::offset_of!(wsa884x_priv, handle)];
const _: [(); 624] = [(); core::mem::offset_of!(wsa884x_priv, register_notifier)];
const _: [(); 632] = [(); core::mem::offset_of!(wsa884x_priv, regulator)];
const _: [(); 640] = [(); core::mem::offset_of!(wsa884x_priv, num_supplies)];
const _: [(); 648] = [(); core::mem::offset_of!(wsa884x_priv, supplies)];
const _: [(); 656] = [(); core::mem::offset_of!(wsa884x_priv, status_mask)];
const _: [(); 664] = [(); core::mem::offset_of!(wsa884x_priv, port_status_mask)];
const _: [(); 672] = [(); core::mem::offset_of!(wsa884x_priv, dai_driver)];
const _: [(); 680] = [(); core::mem::offset_of!(wsa884x_priv, driver)];
const _: [(); 688] = [(); core::mem::offset_of!(wsa884x_priv, noise_gate_mode)];
const _: [(); 696] = [(); core::mem::offset_of!(wsa884x_priv, wsa884x_proc_entry)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wsa_ctrl_platform_data {
    pub handle: *mut core::ffi::c_void, // offset=0
    pub update_wsa_event: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u32) -> i32>, // offset=8
    pub register_notifier: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut notifier_block, bool) -> i32>, // offset=16
}
unsafe impl Sync for wsa_ctrl_platform_data {}
const _: [(); 24] = [(); core::mem::size_of::<wsa_ctrl_platform_data>()];
const _: [(); 8] = [(); core::mem::align_of::<wsa_ctrl_platform_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(wsa_ctrl_platform_data, handle)];
const _: [(); 8] = [(); core::mem::offset_of!(wsa_ctrl_platform_data, update_wsa_event)];
const _: [(); 16] = [(); core::mem::offset_of!(wsa_ctrl_platform_data, register_notifier)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wsa_reg_mask_val {
    pub reg: u16, // offset=0
    pub mask: u8, // offset=2
    pub val: u8, // offset=3
}
unsafe impl Sync for wsa_reg_mask_val {}
const _: [(); 4] = [(); core::mem::size_of::<wsa_reg_mask_val>()];
const _: [(); 2] = [(); core::mem::align_of::<wsa_reg_mask_val>()];
const _: [(); 0] = [(); core::mem::offset_of!(wsa_reg_mask_val, reg)];
const _: [(); 2] = [(); core::mem::offset_of!(wsa_reg_mask_val, mask)];
const _: [(); 3] = [(); core::mem::offset_of!(wsa_reg_mask_val, val)];

// module-local | clang sizeof=6 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wsa_temp_register {
    pub d1_msb: u8, // offset=0
    pub d1_lsb: u8, // offset=1
    pub d2_msb: u8, // offset=2
    pub d2_lsb: u8, // offset=3
    pub dmeas_msb: u8, // offset=4
    pub dmeas_lsb: u8, // offset=5
}
unsafe impl Sync for wsa_temp_register {}
const _: [(); 6] = [(); core::mem::size_of::<wsa_temp_register>()];
const _: [(); 1] = [(); core::mem::align_of::<wsa_temp_register>()];
const _: [(); 0] = [(); core::mem::offset_of!(wsa_temp_register, d1_msb)];
const _: [(); 1] = [(); core::mem::offset_of!(wsa_temp_register, d1_lsb)];
const _: [(); 2] = [(); core::mem::offset_of!(wsa_temp_register, d2_msb)];
const _: [(); 3] = [(); core::mem::offset_of!(wsa_temp_register, d2_lsb)];
const _: [(); 4] = [(); core::mem::offset_of!(wsa_temp_register, dmeas_msb)];
const _: [(); 5] = [(); core::mem::offset_of!(wsa_temp_register, dmeas_lsb)];

