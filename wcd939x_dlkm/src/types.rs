// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_wcd939x_wcd939x_c_104_1_
pub const WCD_ADC1: u32 = 0 as u32;
pub const WCD_ADC2: u32 = 1 as u32;
pub const WCD_ADC3: u32 = 2 as u32;
pub const WCD_ADC4: u32 = 3 as u32;
pub const ALLOW_BUCK_DISABLE: u32 = 4 as u32;
pub const HPH_COMP_DELAY: u32 = 5 as u32;
pub const HPH_PA_DELAY: u32 = 6 as u32;
pub const AMIC2_BCS_ENABLE: u32 = 7 as u32;
pub const WCD_SUPPLIES_LPM_MODE: u32 = 8 as u32;
pub const WCD_ADC1_MODE: u32 = 9 as u32;
pub const WCD_ADC2_MODE: u32 = 10 as u32;
pub const WCD_ADC3_MODE: u32 = 11 as u32;
pub const WCD_ADC4_MODE: u32 = 12 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_wcd939x_wcd939x_c_120_1_
pub const ADC_MODE_INVALID: u32 = 0 as u32;
pub const ADC_MODE_HIFI: u32 = 1 as u32;
pub const ADC_MODE_LO_HIF: u32 = 2 as u32;
pub const ADC_MODE_NORMAL: u32 = 3 as u32;
pub const ADC_MODE_LP: u32 = 4 as u32;
pub const ADC_MODE_ULP1: u32 = 5 as u32;
pub const ADC_MODE_ULP2: u32 = 6 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_wcd939x_wcd939x_c_130_1_
pub const SUPPLY_LEVEL_2VPK: u32 = 0 as u32;
pub const REGULATOR_MODE_2VPK: u32 = 1 as u32;
pub const SET_HPH_GAIN_2VPK: u32 = 2 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_wcd939x_wcd939x_c_99_1_
pub const CODEC_TX: u32 = 0 as u32;
pub const CODEC_RX: u32 = 1 as u32;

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

// enum regulator_type
pub const REGULATOR_VOLTAGE: u32 = 0 as u32;
pub const REGULATOR_CURRENT: u32 = 1 as u32;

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

// enum wcd_cal_type
pub const WCD9XXX_MIN_CAL: u32 = 0 as u32;
pub const WCD9XXX_ANC_CAL: u32 = 0 as u32;
pub const WCD9XXX_MAD_CAL: u32 = 1 as u32;
pub const WCD9XXX_MBHC_CAL: u32 = 2 as u32;
pub const WCD9XXX_VBAT_CAL: u32 = 3 as u32;
pub const WCD9XXX_MAX_CAL: u32 = 4 as u32;

// enum wcd_mbhc_hph_type
pub const WCD_MBHC_HPH_NONE: u32 = 0 as u32;
pub const WCD_MBHC_HPH_MONO: u32 = 1 as u32;
pub const WCD_MBHC_HPH_STEREO: u32 = 2 as u32;

// enum wcd_usbss_config_type
pub const WCD_USBSS_CONFIG_TYPE_POWER_MODE: u32 = 0 as u32;
pub const WCD_USBSS_CONFIG_TYPE_ZDET: u32 = 1 as u32;

// enum wcd_usbss_sbu_switch_orientation
pub const INVALID_ORIENTATION: u32 = 0 as u32;
pub const GND_SBU1_ORIENTATION_B: u32 = 1 as u32;
pub const GND_SBU2_ORIENTATION_A: u32 = 2 as u32;

// enum wcd_usbss_switch_state
pub const USBSS_SWITCH_DISABLE: u32 = 0 as u32;
pub const USBSS_SWITCH_ENABLE: u32 = 1 as u32;

// enum wcd_usbss_switch_type
pub const MIN_SWITCH_TYPE_NUM: u32 = 0 as u32;
pub const AGND_SWITCHES: u32 = 0 as u32;
pub const MIC_SWITCHES: u32 = 1 as u32;
pub const SENSE_SWITCHES: u32 = 2 as u32;
pub const DPR_SWITCHES: u32 = 3 as u32;
pub const DNL_SWITCHES: u32 = 4 as u32;
pub const DP_AUXM_TO_MGX_SWITCHES: u32 = 5 as u32;
pub const AP_AUXP_TO_MGX_SWITCHES: u32 = 6 as u32;
pub const DEVICE_ENABLE: u32 = 7 as u32;
pub const MAX_SWITCH_TYPE_NUM: u32 = 7 as u32;

// enum xtalk_mode
pub const XTALK_NONE: u32 = 0 as u32;
pub const XTALK_DIGITAL: u32 = 1 as u32;
pub const XTALK_ANALOG: u32 = 2 as u32;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_11f37ee074f3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_11f37ee074f3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_11f37ee074f3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_11f37ee074f3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_11f37ee4e0a1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_11f37ee4e0a1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_11f37ee4e0a1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_11f37ee4e0a1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_11f37eecb24f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_11f37eecb24f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_11f37eecb24f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_11f37eecb24f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_13a9ade5255d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_13a9ade5255d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_13a9ade5255d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_13a9ade5255d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_18a0c92f5558 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_18a0c92f5558 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_18a0c92f5558>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_18a0c92f5558>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1bb19c3cd07e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1bb19c3cd07e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1bb19c3cd07e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1bb19c3cd07e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1bb19c490dda {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1bb19c490dda {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1bb19c490dda>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1bb19c490dda>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1bb19c554b36 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1bb19c554b36 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1bb19c554b36>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1bb19c554b36>()];

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_22061f50012e {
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
pub struct __anon_rec_25b17e7197a0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_25b17e7197a0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_25b17e7197a0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_25b17e7197a0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_25b17e7e57d3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_25b17e7e57d3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_25b17e7e57d3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_25b17e7e57d3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_25b17e8e7e06 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_25b17e8e7e06 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_25b17e8e7e06>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_25b17e8e7e06>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_32fd41a695ad {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_32fd41a695ad {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_32fd41a695ad>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_32fd41a695ad>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_380608d7b9d3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_380608d7b9d3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_380608d7b9d3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_380608d7b9d3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_44b1a13cbe8b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_44b1a13cbe8b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_44b1a13cbe8b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_44b1a13cbe8b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_44b1a148fbe7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_44b1a148fbe7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_44b1a148fbe7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_44b1a148fbe7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4eb183afbe27 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4eb183afbe27 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4eb183afbe27>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4eb183afbe27>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4eb183bbfb83 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4eb183bbfb83 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4eb183bbfb83>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4eb183bbfb83>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5bfd46e8a50b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5bfd46e8a50b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5bfd46e8a50b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5bfd46e8a50b>()];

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
pub struct __anon_rec_61060e00cba2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_61060e00cba2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_61060e00cba2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_61060e00cba2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_65a9b70efa28 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_65a9b70efa28 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_65a9b70efa28>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_65a9b70efa28>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_68c0eb48c45c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_68c0eb48c45c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_68c0eb48c45c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_68c0eb48c45c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_68c0eb5501b8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_68c0eb5501b8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_68c0eb5501b8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_68c0eb5501b8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_68c0eb596d66 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_68c0eb596d66 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_68c0eb596d66>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_68c0eb596d66>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_77b188abc35d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_77b188abc35d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_77b188abc35d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_77b188abc35d>()];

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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_81b16ae8df04 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_81b16ae8df04 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_81b16ae8df04>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_81b16ae8df04>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_81b16af13389 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_81b16af13389 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_81b16af13389>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_81b16af13389>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_81b16af9880e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_81b16af9880e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_81b16af9880e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_81b16af9880e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_86a886123fc2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_86a886123fc2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_86a886123fc2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_86a886123fc2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_86a8861e7d1e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_86a8861e7d1e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_86a8861e7d1e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_86a8861e7d1e>()];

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
pub struct __anon_rec_98a99e3771fb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_98a99e3771fb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_98a99e3771fb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_98a99e3771fb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a0b18c7e7412 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a0b18c7e7412 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a0b18c7e7412>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a0b18c7e7412>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a0b18c82dfc0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a0b18c82dfc0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a0b18c82dfc0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a0b18c82dfc0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a0b18c86c897 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a0b18c86c897 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a0b18c86c897>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a0b18c86c897>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a0b18c9771a1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a0b18c9771a1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a0b18c9771a1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a0b18c9771a1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aab1703342e7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aab1703342e7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aab1703342e7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aab1703342e7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aab17040031a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aab17040031a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aab17040031a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aab17040031a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c1a9a371afab {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c1a9a371afab {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c1a9a371afab>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c1a9a371afab>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c1fd15eb66c3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c1fd15eb66c3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c1fd15eb66c3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c1fd15eb66c3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5775457b906 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d5775457b906 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d5775457b906>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5775457b906>()];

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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_eaa9a8bc138e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_eaa9a8bc138e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_eaa9a8bc138e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_eaa9a8bc138e>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_ef5477240c90 {
    pub p: *const u32,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_ef5477240c90 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_ef5477240c90>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_ef5477240c90>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f2262fe5524b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f2262fe5524b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f2262fe5524b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f2262fe5524b>()];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute {
    pub name: *const u8, // offset=0
    pub mode: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for attribute {}
const _: [(); 16] = [(); core::mem::size_of::<attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(attribute, name)];
const _: [(); 8] = [(); core::mem::offset_of!(attribute, mode)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aud_ch_params {
    pub r_aud_int_fet_mohms: u32, // offset=0
    pub r_aud_ext_fet_mohms: u32, // offset=4
    pub r_aud_res_tot_mohms: u32, // offset=8
    pub r_load_eff_mohms: u32, // offset=12
    pub r1: u32, // offset=16
    pub r3: u32, // offset=20
    pub zval: u32, // offset=24
}
unsafe impl Sync for aud_ch_params {}
const _: [(); 28] = [(); core::mem::size_of::<aud_ch_params>()];
const _: [(); 4] = [(); core::mem::align_of::<aud_ch_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(aud_ch_params, r_aud_int_fet_mohms)];
const _: [(); 4] = [(); core::mem::offset_of!(aud_ch_params, r_aud_ext_fet_mohms)];
const _: [(); 8] = [(); core::mem::offset_of!(aud_ch_params, r_aud_res_tot_mohms)];
const _: [(); 12] = [(); core::mem::offset_of!(aud_ch_params, r_load_eff_mohms)];
const _: [(); 16] = [(); core::mem::offset_of!(aud_ch_params, r1)];
const _: [(); 20] = [(); core::mem::offset_of!(aud_ch_params, r3)];
const _: [(); 24] = [(); core::mem::offset_of!(aud_ch_params, zval)];

// module-local | clang sizeof=68 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct aud_params {
    pub l: aud_ch_params, // offset=0
    pub r: aud_ch_params, // offset=28
    pub r_surge_mohms: u32, // offset=56
    pub k_aud_times_100: i32, // offset=60
    pub aud_tap_offset: i32, // offset=64
}
unsafe impl Sync for aud_params {}
const _: [(); 68] = [(); core::mem::size_of::<aud_params>()];
const _: [(); 4] = [(); core::mem::align_of::<aud_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(aud_params, l)];
const _: [(); 28] = [(); core::mem::offset_of!(aud_params, r)];
const _: [(); 56] = [(); core::mem::offset_of!(aud_params, r_surge_mohms)];
const _: [(); 60] = [(); core::mem::offset_of!(aud_params, k_aud_times_100)];
const _: [(); 64] = [(); core::mem::offset_of!(aud_params, aud_tap_offset)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct blocking_notifier_head {
    pub rwsem: rw_semaphore, // offset=0
    pub head: *mut notifier_block, // offset=32
}
unsafe impl Sync for blocking_notifier_head {}
const _: [(); 40] = [(); core::mem::size_of::<blocking_notifier_head>()];
const _: [(); 8] = [(); core::mem::align_of::<blocking_notifier_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(blocking_notifier_head, rwsem)];
const _: [(); 32] = [(); core::mem::offset_of!(blocking_notifier_head, head)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cdc_regulator {
    _pad_0: [u8; 32],
}
unsafe impl Sync for cdc_regulator {}
const _: [(); 32] = [(); core::mem::size_of::<cdc_regulator>()];
const _: [(); 8] = [(); core::mem::align_of::<cdc_regulator>()];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct codec_port_info {
    pub slave_port_type: u32, // offset=0
    pub master_port_type: u32, // offset=4
    pub ch_mask: u32, // offset=8
    pub num_ch: u32, // offset=12
    pub ch_rate: u32, // offset=16
}
unsafe impl Sync for codec_port_info {}
const _: [(); 20] = [(); core::mem::size_of::<codec_port_info>()];
const _: [(); 4] = [(); core::mem::align_of::<codec_port_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(codec_port_info, slave_port_type)];
const _: [(); 4] = [(); core::mem::offset_of!(codec_port_info, master_port_type)];
const _: [(); 8] = [(); core::mem::offset_of!(codec_port_info, ch_mask)];
const _: [(); 12] = [(); core::mem::offset_of!(codec_port_info, num_ch)];
const _: [(); 16] = [(); core::mem::offset_of!(codec_port_info, ch_rate)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct component_master_ops {
    pub bind: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=0
    pub unbind: Option<unsafe extern "C" fn(*mut device)>, // offset=8
}
unsafe impl Sync for component_master_ops {}
const _: [(); 16] = [(); core::mem::size_of::<component_master_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<component_master_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(component_master_ops, bind)];
const _: [(); 8] = [(); core::mem::offset_of!(component_master_ops, unbind)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct component_match { _opaque: [u8; 0] }
unsafe impl Sync for component_match {}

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
    _pad_0: [u8; 64],
    pub parent: *mut device, // offset=64
    _pad_1: [u8; 40],
    pub platform_data: *mut core::ffi::c_void, // offset=112
    _pad_2: [u8; 592],
    pub of_node: *mut device_node, // offset=712
    _pad_3: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 112] = [(); core::mem::offset_of!(device, platform_data)];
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
    _pad_3: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_4: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 16] = [(); core::mem::offset_of!(device_driver, owner)];
const _: [(); 32] = [(); core::mem::offset_of!(device_driver, suppress_bind_attrs)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 16],
    pub full_name: *const u8, // offset=16
    _pad_1: [u8; 184],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 16] = [(); core::mem::offset_of!(device_node, full_name)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 176],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];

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
    _pad_0: [u8; 32],
    pub cal_bit: [u64; 1], // offset=32
    _pad_1: [u8; 56],
}
unsafe impl Sync for fw_info {}
const _: [(); 96] = [(); core::mem::size_of::<fw_info>()];
const _: [(); 8] = [(); core::mem::align_of::<fw_info>()];
const _: [(); 32] = [(); core::mem::offset_of!(fw_info, cal_bit)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gnd_params {
    pub sbu1: gnd_sbu_params, // offset=0
    pub sbu2: gnd_sbu_params, // offset=36
    pub r_cm_gnd_buffer: r_common_gnd_buffer, // offset=72
    pub rdson_mohms: u32, // offset=96
    pub rdson_3p6v_mohms: u32, // offset=100
    pub gnd_ext_fet_delta_mohms: u32, // offset=104
    pub gnd_ext_fet_min_mohms: u32, // offset=108
    pub r_gnd_ext_fet_mohms: u32, // offset=112
    pub r_common_gnd_mohms: u32, // offset=116
    pub r_common_gnd_offset: i32, // offset=120
    pub r_common_gnd_margin: u32, // offset=124
}
unsafe impl Sync for gnd_params {}
const _: [(); 128] = [(); core::mem::size_of::<gnd_params>()];
const _: [(); 8] = [(); core::mem::align_of::<gnd_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(gnd_params, sbu1)];
const _: [(); 36] = [(); core::mem::offset_of!(gnd_params, sbu2)];
const _: [(); 72] = [(); core::mem::offset_of!(gnd_params, r_cm_gnd_buffer)];
const _: [(); 96] = [(); core::mem::offset_of!(gnd_params, rdson_mohms)];
const _: [(); 100] = [(); core::mem::offset_of!(gnd_params, rdson_3p6v_mohms)];
const _: [(); 104] = [(); core::mem::offset_of!(gnd_params, gnd_ext_fet_delta_mohms)];
const _: [(); 108] = [(); core::mem::offset_of!(gnd_params, gnd_ext_fet_min_mohms)];
const _: [(); 112] = [(); core::mem::offset_of!(gnd_params, r_gnd_ext_fet_mohms)];
const _: [(); 116] = [(); core::mem::offset_of!(gnd_params, r_common_gnd_mohms)];
const _: [(); 120] = [(); core::mem::offset_of!(gnd_params, r_common_gnd_offset)];
const _: [(); 124] = [(); core::mem::offset_of!(gnd_params, r_common_gnd_margin)];

// module-local | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gnd_sbu_params {
    pub r_gnd_int_fet_mohms: u32, // offset=0
    pub r_gnd_par_route1_mohms: u32, // offset=4
    pub r_gnd_par_route2_mohms: u32, // offset=8
    pub r_gnd_par_tot_mohms: u32, // offset=12
    pub r_gnd_res_tot_mohms: u32, // offset=16
    pub r4: u32, // offset=20
    pub r5: u32, // offset=24
    pub r6: u32, // offset=28
    pub r7: u32, // offset=32
}
unsafe impl Sync for gnd_sbu_params {}
const _: [(); 36] = [(); core::mem::size_of::<gnd_sbu_params>()];
const _: [(); 4] = [(); core::mem::align_of::<gnd_sbu_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(gnd_sbu_params, r_gnd_int_fet_mohms)];
const _: [(); 4] = [(); core::mem::offset_of!(gnd_sbu_params, r_gnd_par_route1_mohms)];
const _: [(); 8] = [(); core::mem::offset_of!(gnd_sbu_params, r_gnd_par_route2_mohms)];
const _: [(); 12] = [(); core::mem::offset_of!(gnd_sbu_params, r_gnd_par_tot_mohms)];
const _: [(); 16] = [(); core::mem::offset_of!(gnd_sbu_params, r_gnd_res_tot_mohms)];
const _: [(); 20] = [(); core::mem::offset_of!(gnd_sbu_params, r4)];
const _: [(); 24] = [(); core::mem::offset_of!(gnd_sbu_params, r5)];
const _: [(); 28] = [(); core::mem::offset_of!(gnd_sbu_params, r6)];
const _: [(); 32] = [(); core::mem::offset_of!(gnd_sbu_params, r7)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 560],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];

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

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobj_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for kobj_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<kobj_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobj_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(kobj_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(kobj_attribute, store)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobject {
    _pad_0: [u8; 64],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];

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

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct r_common_gnd_buffer {
    pub data: [u32; 4], // offset=0
    pub write_index: u64, // offset=16
}
unsafe impl Sync for r_common_gnd_buffer {}
const _: [(); 24] = [(); core::mem::size_of::<r_common_gnd_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<r_common_gnd_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(r_common_gnd_buffer, data)];
const _: [(); 16] = [(); core::mem::offset_of!(r_common_gnd_buffer, write_index)];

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

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator_config {
    pub dev: *mut device, // offset=0
    _pad_0: [u8; 8],
    pub driver_data: *mut core::ffi::c_void, // offset=16
    _pad_1: [u8; 24],
}
unsafe impl Sync for regulator_config {}
const _: [(); 48] = [(); core::mem::size_of::<regulator_config>()];
const _: [(); 8] = [(); core::mem::align_of::<regulator_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(regulator_config, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(regulator_config, driver_data)];

// kernel-abi | clang sizeof=320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator_desc {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 8],
    pub of_match: *const u8, // offset=16
    _pad_1: [u8; 48],
    pub ops: *const regulator_ops, // offset=72
    _pad_2: [u8; 4],
    pub r#type: u32, // offset=84
    pub owner: *mut module, // offset=88
    _pad_3: [u8; 224],
}
unsafe impl Sync for regulator_desc {}
const _: [(); 320] = [(); core::mem::size_of::<regulator_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<regulator_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(regulator_desc, name)];
const _: [(); 16] = [(); core::mem::offset_of!(regulator_desc, of_match)];
const _: [(); 72] = [(); core::mem::offset_of!(regulator_desc, ops)];
const _: [(); 84] = [(); core::mem::offset_of!(regulator_desc, r#type)];
const _: [(); 88] = [(); core::mem::offset_of!(regulator_desc, owner)];

// kernel-abi | clang sizeof=2024 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct regulator_dev {
    _pad_0: [u8; 2024],
}
unsafe impl Sync for regulator_dev {}
const _: [(); 2024] = [(); core::mem::size_of::<regulator_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<regulator_dev>()];

// kernel-abi | clang sizeof=288 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator_ops {
    _pad_0: [u8; 112],
    pub enable: Option<unsafe extern "C" fn(*mut regulator_dev) -> i32>, // offset=112
    pub disable: Option<unsafe extern "C" fn(*mut regulator_dev) -> i32>, // offset=120
    pub is_enabled: Option<unsafe extern "C" fn(*mut regulator_dev) -> i32>, // offset=128
    _pad_1: [u8; 152],
}
unsafe impl Sync for regulator_ops {}
const _: [(); 288] = [(); core::mem::size_of::<regulator_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<regulator_ops>()];
const _: [(); 112] = [(); core::mem::offset_of!(regulator_ops, enable)];
const _: [(); 120] = [(); core::mem::offset_of!(regulator_ops, disable)];
const _: [(); 128] = [(); core::mem::offset_of!(regulator_ops, is_enabled)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rw_semaphore {
    _pad_0: [u8; 32],
}
unsafe impl Sync for rw_semaphore {}
const _: [(); 32] = [(); core::mem::size_of::<rw_semaphore>()];
const _: [(); 8] = [(); core::mem::align_of::<rw_semaphore>()];

// kernel-abi | clang sizeof=1520 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_card {
    _pad_0: [u8; 1520],
}
unsafe impl Sync for snd_card {}
const _: [(); 1520] = [(); core::mem::size_of::<snd_card>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_card>()];

// kernel-abi | clang sizeof=64 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct snd_ctl_elem_id {
    _pad_0: [u8; 16],
    pub name: [u8; 44], // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for snd_ctl_elem_id {}
const _: [(); 64] = [(); core::mem::size_of::<snd_ctl_elem_id>()];
const _: [(); 4] = [(); core::mem::align_of::<snd_ctl_elem_id>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_ctl_elem_id, name)];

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
    _pad_0: [u8; 16],
    pub id: snd_ctl_elem_id, // offset=16
    _pad_1: [u8; 40],
    pub private_value: u64, // offset=120
    pub private_data: *mut core::ffi::c_void, // offset=128
    _pad_2: [u8; 8],
}
unsafe impl Sync for snd_kcontrol {}
const _: [(); 144] = [(); core::mem::size_of::<snd_kcontrol>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_kcontrol>()];
const _: [(); 16] = [(); core::mem::offset_of!(snd_kcontrol, id)];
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
    pub tlv: __anon_rec_ef5477240c90, // offset=64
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
const _: [(); 64] = [(); core::mem::offset_of!(snd_kcontrol_new, tlv)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_kcontrol_new, private_value)];

// kernel-abi | clang sizeof=624 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_card {
    _pad_0: [u8; 48],
    pub dev: *mut device, // offset=48
    pub snd_card: *mut snd_card, // offset=56
    _pad_1: [u8; 560],
}
unsafe impl Sync for snd_soc_card {}
const _: [(); 624] = [(); core::mem::size_of::<snd_soc_card>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_card>()];
const _: [(); 48] = [(); core::mem::offset_of!(snd_soc_card, dev)];
const _: [(); 56] = [(); core::mem::offset_of!(snd_soc_card, snd_card)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_component {
    _pad_0: [u8; 16],
    pub dev: *mut device, // offset=16
    pub card: *mut snd_soc_card, // offset=24
    _pad_1: [u8; 224],
}
unsafe impl Sync for snd_soc_component {}
const _: [(); 256] = [(); core::mem::size_of::<snd_soc_component>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_component>()];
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
    _pad_0: [u8; 96],
    pub capture: snd_soc_pcm_stream, // offset=104
    pub playback: snd_soc_pcm_stream, // offset=152
    _pad_1: [u8; 8],
}
unsafe impl Sync for snd_soc_dai_driver {}
const _: [(); 208] = [(); core::mem::size_of::<snd_soc_dai_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dai_driver, name)];
const _: [(); 104] = [(); core::mem::offset_of!(snd_soc_dai_driver, capture)];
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
    pub sname: *const u8, // offset=16
    _pad_1: [u8; 16],
    pub dapm: *mut snd_soc_dapm_context, // offset=40
    _pad_2: [u8; 24],
    pub reg: i32, // offset=72
    pub shift: u8, // offset=76
    _pad_3: [u8; 3],
    pub mask: u32, // offset=80
    pub on_val: u32, // offset=84
    pub off_val: u32, // offset=88
    _pad_4: [u8; 4],
    pub subseq: i32, // offset=96
    _pad_5: [u8; 12],
    pub event_flags: u16, // offset=112
    _pad_6: [u8; 6],
    pub event: Option<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>, // offset=120
    pub num_kcontrols: i32, // offset=128
    _pad_7: [u8; 4],
    pub kcontrol_news: *const snd_kcontrol_new, // offset=136
    _pad_8: [u8; 176],
}
unsafe impl Sync for snd_soc_dapm_widget {}
const _: [(); 320] = [(); core::mem::size_of::<snd_soc_dapm_widget>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dapm_widget>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dapm_widget, id)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dapm_widget, name)];
const _: [(); 16] = [(); core::mem::offset_of!(snd_soc_dapm_widget, sname)];
const _: [(); 40] = [(); core::mem::offset_of!(snd_soc_dapm_widget, dapm)];
const _: [(); 72] = [(); core::mem::offset_of!(snd_soc_dapm_widget, reg)];
const _: [(); 76] = [(); core::mem::offset_of!(snd_soc_dapm_widget, shift)];
const _: [(); 80] = [(); core::mem::offset_of!(snd_soc_dapm_widget, mask)];
const _: [(); 84] = [(); core::mem::offset_of!(snd_soc_dapm_widget, on_val)];
const _: [(); 88] = [(); core::mem::offset_of!(snd_soc_dapm_widget, off_val)];
const _: [(); 96] = [(); core::mem::offset_of!(snd_soc_dapm_widget, subseq)];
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
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 40],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct usbcss_hs_attr {
    pub r#priv: *mut wcd939x_priv, // offset=0
    pub attr: kobj_attribute, // offset=8
    pub index: i32, // offset=40
    _pad_0: [u8; 4],
}
unsafe impl Sync for usbcss_hs_attr {}
const _: [(); 48] = [(); core::mem::size_of::<usbcss_hs_attr>()];
const _: [(); 8] = [(); core::mem::align_of::<usbcss_hs_attr>()];
const _: [(); 0] = [(); core::mem::offset_of!(usbcss_hs_attr, r#priv)];
const _: [(); 8] = [(); core::mem::offset_of!(usbcss_hs_attr, attr)];
const _: [(); 40] = [(); core::mem::offset_of!(usbcss_hs_attr, index)];

// module-local | clang sizeof=920 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd939x_mbhc {
    pub wcd_mbhc: wcd_mbhc, // offset=0
    pub notifier: blocking_notifier_head, // offset=824
    pub fw_data: *mut fw_info, // offset=864
    pub rdown_timer: timer_list, // offset=872
    pub rdown_prev_iter: i32, // offset=912
    pub rdown_timer_complete: bool, // offset=916
    _pad_0: [u8; 3],
}
unsafe impl Sync for wcd939x_mbhc {}
const _: [(); 920] = [(); core::mem::size_of::<wcd939x_mbhc>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd939x_mbhc>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd939x_mbhc, wcd_mbhc)];
const _: [(); 824] = [(); core::mem::offset_of!(wcd939x_mbhc, notifier)];
const _: [(); 864] = [(); core::mem::offset_of!(wcd939x_mbhc, fw_data)];
const _: [(); 872] = [(); core::mem::offset_of!(wcd939x_mbhc, rdown_timer)];
const _: [(); 912] = [(); core::mem::offset_of!(wcd939x_mbhc, rdown_prev_iter)];
const _: [(); 916] = [(); core::mem::offset_of!(wcd939x_mbhc, rdown_timer_complete)];

// module-local | clang sizeof=12 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd939x_mbhc_zdet_param {
    pub ldo_ctl: u16, // offset=0
    pub noff: u16, // offset=2
    pub nshift: u16, // offset=4
    pub btn5: u16, // offset=6
    pub btn6: u16, // offset=8
    pub btn7: u16, // offset=10
}
unsafe impl Sync for wcd939x_mbhc_zdet_param {}
const _: [(); 12] = [(); core::mem::size_of::<wcd939x_mbhc_zdet_param>()];
const _: [(); 2] = [(); core::mem::align_of::<wcd939x_mbhc_zdet_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd939x_mbhc_zdet_param, ldo_ctl)];
const _: [(); 2] = [(); core::mem::offset_of!(wcd939x_mbhc_zdet_param, noff)];
const _: [(); 4] = [(); core::mem::offset_of!(wcd939x_mbhc_zdet_param, nshift)];
const _: [(); 6] = [(); core::mem::offset_of!(wcd939x_mbhc_zdet_param, btn5)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd939x_mbhc_zdet_param, btn6)];
const _: [(); 10] = [(); core::mem::offset_of!(wcd939x_mbhc_zdet_param, btn7)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd939x_micbias_setting {
    pub ldoh_v: u8, // offset=0
    _pad_0: [u8; 3],
    pub cfilt1_mv: u32, // offset=4
    pub micb1_mv: u32, // offset=8
    pub micb2_mv: u32, // offset=12
    pub micb3_mv: u32, // offset=16
    pub micb4_mv: u32, // offset=20
    pub bias1_cfilt_sel: u8, // offset=24
    _pad_1: [u8; 3],
}
unsafe impl Sync for wcd939x_micbias_setting {}
const _: [(); 28] = [(); core::mem::size_of::<wcd939x_micbias_setting>()];
const _: [(); 4] = [(); core::mem::align_of::<wcd939x_micbias_setting>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd939x_micbias_setting, ldoh_v)];
const _: [(); 4] = [(); core::mem::offset_of!(wcd939x_micbias_setting, cfilt1_mv)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd939x_micbias_setting, micb1_mv)];
const _: [(); 12] = [(); core::mem::offset_of!(wcd939x_micbias_setting, micb2_mv)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd939x_micbias_setting, micb3_mv)];
const _: [(); 20] = [(); core::mem::offset_of!(wcd939x_micbias_setting, micb4_mv)];
const _: [(); 24] = [(); core::mem::offset_of!(wcd939x_micbias_setting, bias1_cfilt_sel)];

// module-local | clang sizeof=296 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd939x_pdata {
    pub rst_np: *mut device_node, // offset=0
    pub rx_slave: *mut device_node, // offset=8
    pub tx_slave: *mut device_node, // offset=16
    pub micbias: wcd939x_micbias_setting, // offset=24
    _pad_0: [u8; 4],
    pub usbcss_hs: wcd939x_usbcss_hs_params, // offset=56
    pub regulator: *mut cdc_regulator, // offset=280
    pub num_supplies: i32, // offset=288
    _pad_1: [u8; 4],
}
unsafe impl Sync for wcd939x_pdata {}
const _: [(); 296] = [(); core::mem::size_of::<wcd939x_pdata>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd939x_pdata>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd939x_pdata, rst_np)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd939x_pdata, rx_slave)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd939x_pdata, tx_slave)];
const _: [(); 24] = [(); core::mem::offset_of!(wcd939x_pdata, micbias)];
const _: [(); 56] = [(); core::mem::offset_of!(wcd939x_pdata, usbcss_hs)];
const _: [(); 280] = [(); core::mem::offset_of!(wcd939x_pdata, regulator)];
const _: [(); 288] = [(); core::mem::offset_of!(wcd939x_pdata, num_supplies)];

// module-local | clang sizeof=3240 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd939x_priv {
    pub dev: *mut device, // offset=0
    pub variant: i32, // offset=8
    _pad_0: [u8; 4],
    pub component: *mut snd_soc_component, // offset=16
    pub rst_np: *mut device_node, // offset=24
    pub regmap: *mut regmap, // offset=32
    pub rx_swr_dev: *mut swr_device, // offset=40
    pub tx_swr_dev: *mut swr_device, // offset=48
    pub micb_ref: [i32; 4], // offset=56
    pub pullup_ref: [i32; 4], // offset=72
    pub fw_data: *mut fw_info, // offset=88
    pub wcd_rst_np: *mut device_node, // offset=96
    pub micb_lock: mutex, // offset=104
    pub wakeup_lock: mutex, // offset=128
    pub dmic_0_1_clk_cnt: i32, // offset=152
    pub dmic_2_3_clk_cnt: i32, // offset=156
    pub dmic_4_5_clk_cnt: i32, // offset=160
    pub dmic_6_7_clk_cnt: i32, // offset=164
    pub hdr_en: [i32; 2], // offset=168
    pub clsh_info: wcd_clsh_cdc_info, // offset=176
    pub mbhc: *mut wcd939x_mbhc, // offset=208
    pub compander_enabled: [i32; 2], // offset=216
    pub xtalk_enabled: [i32; 2], // offset=224
    pub hph_pcm_enabled: u8, // offset=232
    _pad_1: [u8; 3],
    pub hph_mode: u32, // offset=236
    pub tx_mode: [u32; 4], // offset=240
    pub adc_count: i32, // offset=256
    pub comp1_enable: bool, // offset=260
    pub comp2_enable: bool, // offset=261
    pub ldoh: bool, // offset=262
    pub bcs_dis: bool, // offset=263
    pub dapm_bias_off: bool, // offset=264
    pub in_2Vpk_mode: bool, // offset=265
    _pad_2: [u8; 6],
    pub virq: *mut irq_domain, // offset=272
    pub irq_info: wcd_irq_info, // offset=280
    pub rx_clk_cnt: u32, // offset=320
    pub num_irq_regs: i32, // offset=324
    pub status_mask: u64, // offset=328
    pub num_tx_ports: u8, // offset=336
    pub num_rx_ports: u8, // offset=337
    _pad_3: [u8; 2],
    pub tx_port_mapping: [[codec_port_info; 8]; 8], // offset=340
    pub rx_port_mapping: [[codec_port_info; 8]; 8], // offset=1620
    pub tx_port_params: [[swr_port_params; 4]; 4], // offset=2900
    _pad_4: [u8; 4],
    pub swr_tx_port_params: [swr_dev_frame_config; 4], // offset=3032
    pub supplies: *mut regulator_bulk_data, // offset=3064
    pub nblock: notifier_block, // offset=3072
    pub handle: *mut core::ffi::c_void, // offset=3096
    pub update_wcd_event: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u32) -> i32>, // offset=3104
    pub register_notifier: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut notifier_block, bool) -> i32>, // offset=3112
    pub wakeup: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=3120
    pub version: u32, // offset=3128
    _pad_5: [u8; 4],
    pub entry: *mut snd_info_entry, // offset=3136
    pub version_entry: *mut snd_info_entry, // offset=3144
    pub variant_entry: *mut snd_info_entry, // offset=3152
    pub flyback_cur_det_disable: i32, // offset=3160
    pub ear_rx_path: i32, // offset=3164
    pub dev_up: bool, // offset=3168
    pub tx_master_ch_map: [u8; 13], // offset=3169
    pub usbc_hs_status: bool, // offset=3182
    pub rx_clk_config: u8, // offset=3183
    pub notify_swr_dmic: bool, // offset=3184
    _pad_6: [u8; 7],
    pub notifier: blocking_notifier_head, // offset=3192
    pub wcd939x_proc_entry: *mut proc_dir_entry, // offset=3232
}
unsafe impl Sync for wcd939x_priv {}
const _: [(); 3240] = [(); core::mem::size_of::<wcd939x_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd939x_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd939x_priv, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd939x_priv, variant)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd939x_priv, component)];
const _: [(); 24] = [(); core::mem::offset_of!(wcd939x_priv, rst_np)];
const _: [(); 32] = [(); core::mem::offset_of!(wcd939x_priv, regmap)];
const _: [(); 40] = [(); core::mem::offset_of!(wcd939x_priv, rx_swr_dev)];
const _: [(); 48] = [(); core::mem::offset_of!(wcd939x_priv, tx_swr_dev)];
const _: [(); 56] = [(); core::mem::offset_of!(wcd939x_priv, micb_ref)];
const _: [(); 72] = [(); core::mem::offset_of!(wcd939x_priv, pullup_ref)];
const _: [(); 88] = [(); core::mem::offset_of!(wcd939x_priv, fw_data)];
const _: [(); 96] = [(); core::mem::offset_of!(wcd939x_priv, wcd_rst_np)];
const _: [(); 104] = [(); core::mem::offset_of!(wcd939x_priv, micb_lock)];
const _: [(); 128] = [(); core::mem::offset_of!(wcd939x_priv, wakeup_lock)];
const _: [(); 152] = [(); core::mem::offset_of!(wcd939x_priv, dmic_0_1_clk_cnt)];
const _: [(); 156] = [(); core::mem::offset_of!(wcd939x_priv, dmic_2_3_clk_cnt)];
const _: [(); 160] = [(); core::mem::offset_of!(wcd939x_priv, dmic_4_5_clk_cnt)];
const _: [(); 164] = [(); core::mem::offset_of!(wcd939x_priv, dmic_6_7_clk_cnt)];
const _: [(); 168] = [(); core::mem::offset_of!(wcd939x_priv, hdr_en)];
const _: [(); 176] = [(); core::mem::offset_of!(wcd939x_priv, clsh_info)];
const _: [(); 208] = [(); core::mem::offset_of!(wcd939x_priv, mbhc)];
const _: [(); 216] = [(); core::mem::offset_of!(wcd939x_priv, compander_enabled)];
const _: [(); 224] = [(); core::mem::offset_of!(wcd939x_priv, xtalk_enabled)];
const _: [(); 232] = [(); core::mem::offset_of!(wcd939x_priv, hph_pcm_enabled)];
const _: [(); 236] = [(); core::mem::offset_of!(wcd939x_priv, hph_mode)];
const _: [(); 240] = [(); core::mem::offset_of!(wcd939x_priv, tx_mode)];
const _: [(); 256] = [(); core::mem::offset_of!(wcd939x_priv, adc_count)];
const _: [(); 260] = [(); core::mem::offset_of!(wcd939x_priv, comp1_enable)];
const _: [(); 261] = [(); core::mem::offset_of!(wcd939x_priv, comp2_enable)];
const _: [(); 262] = [(); core::mem::offset_of!(wcd939x_priv, ldoh)];
const _: [(); 263] = [(); core::mem::offset_of!(wcd939x_priv, bcs_dis)];
const _: [(); 264] = [(); core::mem::offset_of!(wcd939x_priv, dapm_bias_off)];
const _: [(); 265] = [(); core::mem::offset_of!(wcd939x_priv, in_2Vpk_mode)];
const _: [(); 272] = [(); core::mem::offset_of!(wcd939x_priv, virq)];
const _: [(); 280] = [(); core::mem::offset_of!(wcd939x_priv, irq_info)];
const _: [(); 320] = [(); core::mem::offset_of!(wcd939x_priv, rx_clk_cnt)];
const _: [(); 324] = [(); core::mem::offset_of!(wcd939x_priv, num_irq_regs)];
const _: [(); 328] = [(); core::mem::offset_of!(wcd939x_priv, status_mask)];
const _: [(); 336] = [(); core::mem::offset_of!(wcd939x_priv, num_tx_ports)];
const _: [(); 337] = [(); core::mem::offset_of!(wcd939x_priv, num_rx_ports)];
const _: [(); 340] = [(); core::mem::offset_of!(wcd939x_priv, tx_port_mapping)];
const _: [(); 1620] = [(); core::mem::offset_of!(wcd939x_priv, rx_port_mapping)];
const _: [(); 2900] = [(); core::mem::offset_of!(wcd939x_priv, tx_port_params)];
const _: [(); 3032] = [(); core::mem::offset_of!(wcd939x_priv, swr_tx_port_params)];
const _: [(); 3064] = [(); core::mem::offset_of!(wcd939x_priv, supplies)];
const _: [(); 3072] = [(); core::mem::offset_of!(wcd939x_priv, nblock)];
const _: [(); 3096] = [(); core::mem::offset_of!(wcd939x_priv, handle)];
const _: [(); 3104] = [(); core::mem::offset_of!(wcd939x_priv, update_wcd_event)];
const _: [(); 3112] = [(); core::mem::offset_of!(wcd939x_priv, register_notifier)];
const _: [(); 3120] = [(); core::mem::offset_of!(wcd939x_priv, wakeup)];
const _: [(); 3128] = [(); core::mem::offset_of!(wcd939x_priv, version)];
const _: [(); 3136] = [(); core::mem::offset_of!(wcd939x_priv, entry)];
const _: [(); 3144] = [(); core::mem::offset_of!(wcd939x_priv, version_entry)];
const _: [(); 3152] = [(); core::mem::offset_of!(wcd939x_priv, variant_entry)];
const _: [(); 3160] = [(); core::mem::offset_of!(wcd939x_priv, flyback_cur_det_disable)];
const _: [(); 3164] = [(); core::mem::offset_of!(wcd939x_priv, ear_rx_path)];
const _: [(); 3168] = [(); core::mem::offset_of!(wcd939x_priv, dev_up)];
const _: [(); 3169] = [(); core::mem::offset_of!(wcd939x_priv, tx_master_ch_map)];
const _: [(); 3182] = [(); core::mem::offset_of!(wcd939x_priv, usbc_hs_status)];
const _: [(); 3183] = [(); core::mem::offset_of!(wcd939x_priv, rx_clk_config)];
const _: [(); 3184] = [(); core::mem::offset_of!(wcd939x_priv, notify_swr_dmic)];
const _: [(); 3192] = [(); core::mem::offset_of!(wcd939x_priv, notifier)];
const _: [(); 3232] = [(); core::mem::offset_of!(wcd939x_priv, wcd939x_proc_entry)];

// module-local | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd939x_usbcss_hs_params {
    pub aud: aud_params, // offset=0
    _pad_0: [u8; 4],
    pub gnd: gnd_params, // offset=72
    pub xtalk: xtalk_params, // offset=200
    pub zdiffval: u32, // offset=208
    pub diff_slope_factor_times_1000: u32, // offset=212
    pub se_slope_factor_times_1000: u32, // offset=216
    _pad_1: [u8; 4],
}
unsafe impl Sync for wcd939x_usbcss_hs_params {}
const _: [(); 224] = [(); core::mem::size_of::<wcd939x_usbcss_hs_params>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd939x_usbcss_hs_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd939x_usbcss_hs_params, aud)];
const _: [(); 72] = [(); core::mem::offset_of!(wcd939x_usbcss_hs_params, gnd)];
const _: [(); 200] = [(); core::mem::offset_of!(wcd939x_usbcss_hs_params, xtalk)];
const _: [(); 208] = [(); core::mem::offset_of!(wcd939x_usbcss_hs_params, zdiffval)];
const _: [(); 212] = [(); core::mem::offset_of!(wcd939x_usbcss_hs_params, diff_slope_factor_times_1000)];
const _: [(); 216] = [(); core::mem::offset_of!(wcd939x_usbcss_hs_params, se_slope_factor_times_1000)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct wcd_clsh_cdc_info {
    _pad_0: [u8; 32],
}
unsafe impl Sync for wcd_clsh_cdc_info {}
const _: [(); 32] = [(); core::mem::size_of::<wcd_clsh_cdc_info>()];
const _: [(); 4] = [(); core::mem::align_of::<wcd_clsh_cdc_info>()];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_ctrl_platform_data {
    pub handle: *mut core::ffi::c_void, // offset=0
    pub update_wcd_event: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u16, u32) -> i32>, // offset=8
    pub register_notifier: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut notifier_block, bool) -> i32>, // offset=16
}
unsafe impl Sync for wcd_ctrl_platform_data {}
const _: [(); 24] = [(); core::mem::size_of::<wcd_ctrl_platform_data>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_ctrl_platform_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_ctrl_platform_data, handle)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_ctrl_platform_data, update_wcd_event)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd_ctrl_platform_data, register_notifier)];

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

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc {
    _pad_0: [u8; 96],
    pub mbhc_cfg: *mut wcd_mbhc_config, // offset=96
    _pad_1: [u8; 43],
    pub hphl_swh: bool, // offset=147
    _pad_2: [u8; 12],
    pub micb_mv: u32, // offset=160
    _pad_3: [u8; 12],
    pub moist_rref: u32, // offset=176
    _pad_4: [u8; 20],
    pub component: *mut snd_soc_component, // offset=200
    _pad_5: [u8; 148],
    pub hph_type: u32, // offset=356
    _pad_6: [u8; 240],
    pub codec_resource_lock: mutex, // offset=600
    _pad_7: [u8; 104],
    pub deinit_in_progress: bool, // offset=728
    _pad_8: [u8; 3],
    pub mbhc_detection_logic: u32, // offset=732
    _pad_9: [u8; 88],
}
unsafe impl Sync for wcd_mbhc {}
const _: [(); 824] = [(); core::mem::size_of::<wcd_mbhc>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_mbhc>()];
const _: [(); 96] = [(); core::mem::offset_of!(wcd_mbhc, mbhc_cfg)];
const _: [(); 147] = [(); core::mem::offset_of!(wcd_mbhc, hphl_swh)];
const _: [(); 160] = [(); core::mem::offset_of!(wcd_mbhc, micb_mv)];
const _: [(); 176] = [(); core::mem::offset_of!(wcd_mbhc, moist_rref)];
const _: [(); 200] = [(); core::mem::offset_of!(wcd_mbhc, component)];
const _: [(); 356] = [(); core::mem::offset_of!(wcd_mbhc, hph_type)];
const _: [(); 600] = [(); core::mem::offset_of!(wcd_mbhc, codec_resource_lock)];
const _: [(); 728] = [(); core::mem::offset_of!(wcd_mbhc, deinit_in_progress)];
const _: [(); 732] = [(); core::mem::offset_of!(wcd_mbhc, mbhc_detection_logic)];

// kernel-abi | clang sizeof=360 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_cb {
    _pad_0: [u8; 32],
    pub bcs_enable: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool)>, // offset=32
    _pad_1: [u8; 16],
    pub compute_impedance: Option<unsafe extern "C" fn(*mut wcd_mbhc, *mut u32, *mut u32)>, // offset=56
    _pad_2: [u8; 16],
    pub get_hwdep_fw_cal: Option<unsafe extern "C" fn(*mut wcd_mbhc, u32) -> *mut firmware_cal>, // offset=80
    _pad_3: [u8; 8],
    pub register_notifier: Option<unsafe extern "C" fn(*mut wcd_mbhc, *mut notifier_block, bool) -> i32>, // offset=96
    pub request_irq: Option<unsafe extern "C" fn(*mut snd_soc_component, i32, Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, *const u8, *mut core::ffi::c_void) -> i32>, // offset=104
    pub irq_control: Option<unsafe extern "C" fn(*mut snd_soc_component, i32, bool)>, // offset=112
    pub free_irq: Option<unsafe extern "C" fn(*mut snd_soc_component, i32, *mut core::ffi::c_void) -> i32>, // offset=120
    pub clk_setup: Option<unsafe extern "C" fn(*mut snd_soc_component, bool)>, // offset=128
    pub map_btn_code_to_num: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=136
    pub lock_sleep: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool) -> bool>, // offset=144
    pub micbias_enable_status: Option<unsafe extern "C" fn(*mut wcd_mbhc, i32) -> bool>, // offset=152
    pub mbhc_bias: Option<unsafe extern "C" fn(*mut snd_soc_component, bool)>, // offset=160
    _pad_4: [u8; 16],
    pub hph_pa_on_status: Option<unsafe extern "C" fn(*mut snd_soc_component) -> bool>, // offset=184
    pub set_btn_thr: Option<unsafe extern "C" fn(*mut snd_soc_component, *mut i16, *mut i16, i32, bool)>, // offset=192
    _pad_5: [u8; 8],
    pub mbhc_micbias_control: Option<unsafe extern "C" fn(*mut snd_soc_component, i32, i32) -> i32>, // offset=208
    pub mbhc_micb_ramp_control: Option<unsafe extern "C" fn(*mut snd_soc_component, bool)>, // offset=216
    _pad_6: [u8; 16],
    pub mbhc_micb_ctrl_thr_mic: Option<unsafe extern "C" fn(*mut snd_soc_component, i32, bool) -> i32>, // offset=240
    pub mbhc_gnd_det_ctrl: Option<unsafe extern "C" fn(*mut snd_soc_component, bool)>, // offset=248
    pub hph_pull_down_ctrl: Option<unsafe extern "C" fn(*mut snd_soc_component, bool)>, // offset=256
    pub mbhc_moisture_config: Option<unsafe extern "C" fn(*mut wcd_mbhc)>, // offset=264
    _pad_7: [u8; 24],
    pub hph_pull_up_control_v2: Option<unsafe extern "C" fn(*mut snd_soc_component, i32)>, // offset=296
    pub mbhc_get_moisture_status: Option<unsafe extern "C" fn(*mut wcd_mbhc) -> bool>, // offset=304
    pub mbhc_moisture_polling_ctrl: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool)>, // offset=312
    pub mbhc_moisture_detect_en: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool)>, // offset=320
    pub surge_reset_routine: Option<unsafe extern "C" fn(*mut wcd_mbhc)>, // offset=328
    pub zdet_leakage_resistance: Option<unsafe extern "C" fn(*mut wcd_mbhc, bool)>, // offset=336
    _pad_8: [u8; 16],
}
unsafe impl Sync for wcd_mbhc_cb {}
const _: [(); 360] = [(); core::mem::size_of::<wcd_mbhc_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_mbhc_cb>()];
const _: [(); 32] = [(); core::mem::offset_of!(wcd_mbhc_cb, bcs_enable)];
const _: [(); 56] = [(); core::mem::offset_of!(wcd_mbhc_cb, compute_impedance)];
const _: [(); 80] = [(); core::mem::offset_of!(wcd_mbhc_cb, get_hwdep_fw_cal)];
const _: [(); 96] = [(); core::mem::offset_of!(wcd_mbhc_cb, register_notifier)];
const _: [(); 104] = [(); core::mem::offset_of!(wcd_mbhc_cb, request_irq)];
const _: [(); 112] = [(); core::mem::offset_of!(wcd_mbhc_cb, irq_control)];
const _: [(); 120] = [(); core::mem::offset_of!(wcd_mbhc_cb, free_irq)];
const _: [(); 128] = [(); core::mem::offset_of!(wcd_mbhc_cb, clk_setup)];
const _: [(); 136] = [(); core::mem::offset_of!(wcd_mbhc_cb, map_btn_code_to_num)];
const _: [(); 144] = [(); core::mem::offset_of!(wcd_mbhc_cb, lock_sleep)];
const _: [(); 152] = [(); core::mem::offset_of!(wcd_mbhc_cb, micbias_enable_status)];
const _: [(); 160] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_bias)];
const _: [(); 184] = [(); core::mem::offset_of!(wcd_mbhc_cb, hph_pa_on_status)];
const _: [(); 192] = [(); core::mem::offset_of!(wcd_mbhc_cb, set_btn_thr)];
const _: [(); 208] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_micbias_control)];
const _: [(); 216] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_micb_ramp_control)];
const _: [(); 240] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_micb_ctrl_thr_mic)];
const _: [(); 248] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_gnd_det_ctrl)];
const _: [(); 256] = [(); core::mem::offset_of!(wcd_mbhc_cb, hph_pull_down_ctrl)];
const _: [(); 264] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_moisture_config)];
const _: [(); 296] = [(); core::mem::offset_of!(wcd_mbhc_cb, hph_pull_up_control_v2)];
const _: [(); 304] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_get_moisture_status)];
const _: [(); 312] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_moisture_polling_ctrl)];
const _: [(); 320] = [(); core::mem::offset_of!(wcd_mbhc_cb, mbhc_moisture_detect_en)];
const _: [(); 328] = [(); core::mem::offset_of!(wcd_mbhc_cb, surge_reset_routine)];
const _: [(); 336] = [(); core::mem::offset_of!(wcd_mbhc_cb, zdet_leakage_resistance)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_config {
    _pad_0: [u8; 88],
    pub enable_usbc_analog: u32, // offset=88
    _pad_1: [u8; 28],
}
unsafe impl Sync for wcd_mbhc_config {}
const _: [(); 120] = [(); core::mem::size_of::<wcd_mbhc_config>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_mbhc_config>()];
const _: [(); 88] = [(); core::mem::offset_of!(wcd_mbhc_config, enable_usbc_analog)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_intr {
    pub mbhc_sw_intr: i32, // offset=0
    pub mbhc_btn_press_intr: i32, // offset=4
    pub mbhc_btn_release_intr: i32, // offset=8
    pub mbhc_hs_ins_intr: i32, // offset=12
    pub mbhc_hs_rem_intr: i32, // offset=16
    pub hph_left_ocp: i32, // offset=20
    pub hph_right_ocp: i32, // offset=24
}
unsafe impl Sync for wcd_mbhc_intr {}
const _: [(); 28] = [(); core::mem::size_of::<wcd_mbhc_intr>()];
const _: [(); 4] = [(); core::mem::align_of::<wcd_mbhc_intr>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_mbhc_intr, mbhc_sw_intr)];
const _: [(); 4] = [(); core::mem::offset_of!(wcd_mbhc_intr, mbhc_btn_press_intr)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_mbhc_intr, mbhc_btn_release_intr)];
const _: [(); 12] = [(); core::mem::offset_of!(wcd_mbhc_intr, mbhc_hs_ins_intr)];
const _: [(); 16] = [(); core::mem::offset_of!(wcd_mbhc_intr, mbhc_hs_rem_intr)];
const _: [(); 20] = [(); core::mem::offset_of!(wcd_mbhc_intr, hph_left_ocp)];
const _: [(); 24] = [(); core::mem::offset_of!(wcd_mbhc_intr, hph_right_ocp)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_mbhc_register {
    pub id: *const u8, // offset=0
    pub reg: i32, // offset=8
    pub mask: u8, // offset=12
    pub offset: u8, // offset=13
    pub invert: u8, // offset=14
    _pad_0: [u8; 1],
}
unsafe impl Sync for wcd_mbhc_register {}
const _: [(); 16] = [(); core::mem::size_of::<wcd_mbhc_register>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_mbhc_register>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_mbhc_register, id)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_mbhc_register, reg)];
const _: [(); 12] = [(); core::mem::offset_of!(wcd_mbhc_register, mask)];
const _: [(); 13] = [(); core::mem::offset_of!(wcd_mbhc_register, offset)];
const _: [(); 14] = [(); core::mem::offset_of!(wcd_mbhc_register, invert)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_reg_priv {
    pub dev: *mut device, // offset=0
    pub wcd_reg_rdev: [*mut regulator_dev; 4], // offset=8
    pub mb_enabled_count: [bool; 4], // offset=40
    _pad_0: [u8; 4],
}
unsafe impl Sync for wcd_reg_priv {}
const _: [(); 48] = [(); core::mem::size_of::<wcd_reg_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<wcd_reg_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_reg_priv, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(wcd_reg_priv, wcd_reg_rdev)];
const _: [(); 40] = [(); core::mem::offset_of!(wcd_reg_priv, mb_enabled_count)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xtalk_params {
    pub scale_l: u8, // offset=0
    pub alpha_l: u8, // offset=1
    pub scale_r: u8, // offset=2
    pub alpha_r: u8, // offset=3
    pub xtalk_config: u32, // offset=4
}
unsafe impl Sync for xtalk_params {}
const _: [(); 8] = [(); core::mem::size_of::<xtalk_params>()];
const _: [(); 4] = [(); core::mem::align_of::<xtalk_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(xtalk_params, scale_l)];
const _: [(); 1] = [(); core::mem::offset_of!(xtalk_params, alpha_l)];
const _: [(); 2] = [(); core::mem::offset_of!(xtalk_params, scale_r)];
const _: [(); 3] = [(); core::mem::offset_of!(xtalk_params, alpha_r)];
const _: [(); 4] = [(); core::mem::offset_of!(xtalk_params, xtalk_config)];

// module-local | clang sizeof=6 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct zdet_dnl_entry {
    pub base_val_ohms: u8, // offset=0
    _pad_0: [u8; 1],
    pub se_corr_mohms: i16, // offset=2
    pub diff_corr_mohms: i16, // offset=4
}
unsafe impl Sync for zdet_dnl_entry {}
const _: [(); 6] = [(); core::mem::size_of::<zdet_dnl_entry>()];
const _: [(); 2] = [(); core::mem::align_of::<zdet_dnl_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(zdet_dnl_entry, base_val_ohms)];
const _: [(); 2] = [(); core::mem::offset_of!(zdet_dnl_entry, se_corr_mohms)];
const _: [(); 4] = [(); core::mem::offset_of!(zdet_dnl_entry, diff_corr_mohms)];

