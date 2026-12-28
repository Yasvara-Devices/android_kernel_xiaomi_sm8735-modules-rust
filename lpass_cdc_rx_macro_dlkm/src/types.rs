// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_116_1_
pub const HPH_ULP: u32 = 0 as u32;
pub const HPH_LOHIFI: u32 = 1 as u32;
pub const HPH_MODE_MAX: u32 = 2 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_180_1_
pub const RX_MODE_ULP: u32 = 0 as u32;
pub const RX_MODE_LOHIFI: u32 = 1 as u32;
pub const RX_MODE_EAR: u32 = 2 as u32;
pub const RX_MODE_MAX: u32 = 3 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_275_1_
pub const INTERP_HPHL: u32 = 0 as u32;
pub const INTERP_HPHR: u32 = 1 as u32;
pub const INTERP_AUX: u32 = 2 as u32;
pub const INTERP_MAX: u32 = 3 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_282_1_
pub const LPASS_CDC_RX_MACRO_RX0: u32 = 0 as u32;
pub const LPASS_CDC_RX_MACRO_RX1: u32 = 1 as u32;
pub const LPASS_CDC_RX_MACRO_RX2: u32 = 2 as u32;
pub const LPASS_CDC_RX_MACRO_RX3: u32 = 3 as u32;
pub const LPASS_CDC_RX_MACRO_RX4: u32 = 4 as u32;
pub const LPASS_CDC_RX_MACRO_RX5: u32 = 5 as u32;
pub const LPASS_CDC_RX_MACRO_PORTS_MAX: u32 = 6 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_292_1_
pub const LPASS_CDC_RX_MACRO_COMP1: u32 = 0 as u32;
pub const LPASS_CDC_RX_MACRO_COMP2: u32 = 1 as u32;
pub const LPASS_CDC_RX_MACRO_COMP_MAX: u32 = 2 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_298_1_
pub const LPASS_CDC_RX_MACRO_EC0_MUX: u32 = 0 as u32;
pub const LPASS_CDC_RX_MACRO_EC1_MUX: u32 = 1 as u32;
pub const LPASS_CDC_RX_MACRO_EC2_MUX: u32 = 2 as u32;
pub const LPASS_CDC_RX_MACRO_EC_MUX_MAX: u32 = 3 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_305_1_
pub const INTn_1_INP_SEL_ZERO: u32 = 0 as u32;
pub const INTn_1_INP_SEL_DEC0: u32 = 1 as u32;
pub const INTn_1_INP_SEL_DEC1: u32 = 2 as u32;
pub const INTn_1_INP_SEL_IIR0: u32 = 3 as u32;
pub const INTn_1_INP_SEL_IIR1: u32 = 4 as u32;
pub const INTn_1_INP_SEL_RX0: u32 = 5 as u32;
pub const INTn_1_INP_SEL_RX1: u32 = 6 as u32;
pub const INTn_1_INP_SEL_RX2: u32 = 7 as u32;
pub const INTn_1_INP_SEL_RX3: u32 = 8 as u32;
pub const INTn_1_INP_SEL_RX4: u32 = 9 as u32;
pub const INTn_1_INP_SEL_RX5: u32 = 10 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_319_1_
pub const INTn_2_INP_SEL_ZERO: u32 = 0 as u32;
pub const INTn_2_INP_SEL_RX0: u32 = 1 as u32;
pub const INTn_2_INP_SEL_RX1: u32 = 2 as u32;
pub const INTn_2_INP_SEL_RX2: u32 = 3 as u32;
pub const INTn_2_INP_SEL_RX3: u32 = 4 as u32;
pub const INTn_2_INP_SEL_RX4: u32 = 5 as u32;
pub const INTn_2_INP_SEL_RX5: u32 = 6 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_329_1_
pub const INTERP_MAIN_PATH: u32 = 0 as u32;
pub const INTERP_MIX_PATH: u32 = 1 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_335_1_
pub const IIR0: u32 = 0 as u32;
pub const IIR1: u32 = 1 as u32;
pub const IIR_MAX: u32 = 2 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_342_1_
pub const BAND1: u32 = 0 as u32;
pub const BAND2: u32 = 1 as u32;
pub const BAND3: u32 = 2 as u32;
pub const BAND4: u32 = 3 as u32;
pub const BAND5: u32 = 4 as u32;
pub const BAND_MAX: u32 = 5 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_372_1_
pub const RX0_PATH: u32 = 0 as u32;
pub const RX1_PATH: u32 = 1 as u32;
pub const FIR_PATH_MAX: u32 = 2 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_379_1_
pub const GRP0: u32 = 0 as u32;
pub const GRP1: u32 = 1 as u32;
pub const GRP_MAX: u32 = 2 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_454_1_
pub const RX_MACRO_AIF_INVALID: u32 = 0 as u32;
pub const RX_MACRO_AIF1_PB: u32 = 1 as u32;
pub const RX_MACRO_AIF2_PB: u32 = 2 as u32;
pub const RX_MACRO_AIF3_PB: u32 = 3 as u32;
pub const RX_MACRO_AIF4_PB: u32 = 4 as u32;
pub const RX_MACRO_AIF_ECHO: u32 = 5 as u32;
pub const RX_MACRO_AIF5_PB: u32 = 6 as u32;
pub const RX_MACRO_AIF6_PB: u32 = 7 as u32;
pub const LPASS_CDC_RX_MACRO_MAX_DAIS: u32 = 8 as u32;

// enum enum__unnamed_at__home_ireddragonicy_Data_projects_onyx_los_workspace_src_kernel_xiaomi_sm8735_modules_qcom_opensource_audio_kernel_asoc_codecs_lpass_cdc_lpass_cdc_rx_macro_c_466_1_
pub const RX_MACRO_AIF1_CAP: u32 = 0 as u32;
pub const RX_MACRO_AIF2_CAP: u32 = 1 as u32;
pub const RX_MACRO_AIF3_CAP: u32 = 2 as u32;
pub const LPASS_CDC_RX_MACRO_MAX_AIF_CAP_DAIS: u32 = 3 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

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
pub struct __anon_rec_2047dcf9d8ac {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2047dcf9d8ac {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2047dcf9d8ac>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2047dcf9d8ac>()];

// kernel-abi | clang sizeof=1024 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_22061f50012e {
    pub enumerated: __anon_rec_7eac1c1fad43,
    pub integer: __anon_rec_6006e692aa3f,
    pub bytes: __anon_rec_4b8cbdca8623,
    pub _kforge_size_pad: [u8; 1024],
}
unsafe impl Sync for __anon_rec_22061f50012e {}
const _: [(); 1024] = [(); core::mem::size_of::<__anon_rec_22061f50012e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_22061f50012e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_49bd1162cd3e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_49bd1162cd3e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_49bd1162cd3e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_49bd1162cd3e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_49bd116738ec {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_49bd116738ec {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_49bd116738ec>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_49bd116738ec>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_49bd116f0a9a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_49bd116f0a9a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_49bd116f0a9a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_49bd116f0a9a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_49bd1177e1f6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_49bd1177e1f6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_49bd1177e1f6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_49bd1177e1f6>()];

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
pub struct __anon_rec_53bcf393ab89 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_53bcf393ab89 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_53bcf393ab89>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_53bcf393ab89>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_53bcf39c82e5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_53bcf39c82e5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_53bcf39c82e5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_53bcf39c82e5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_53bcf3a45493 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_53bcf3a45493 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_53bcf3a45493>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_53bcf3a45493>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_53bcf3aca918 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_53bcf3aca918 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_53bcf3aca918>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_53bcf3aca918>()];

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
pub struct __anon_rec_72bd165ae99d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_72bd165ae99d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_72bd165ae99d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_72bd165ae99d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_72bd165f554b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_72bd165f554b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_72bd165f554b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_72bd165f554b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_72bd166726f9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_72bd166726f9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_72bd166726f9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_72bd166726f9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_72bd1673e72c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_72bd1673e72c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_72bd1673e72c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_72bd1673e72c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7cbcf8d5bae7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7cbcf8d5bae7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7cbcf8d5bae7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7cbcf8d5bae7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7cbcf8da2695 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7cbcf8da2695 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7cbcf8da2695>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7cbcf8da2695>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7cbcf8de9243 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7cbcf8de9243 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7cbcf8de9243>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7cbcf8de9243>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7cbcf8e663f1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7cbcf8e663f1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7cbcf8e663f1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7cbcf8e663f1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7cbcf8eacf9f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7cbcf8eacf9f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7cbcf8eacf9f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7cbcf8eacf9f>()];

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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a5bcfdd1c01d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a5bcfdd1c01d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a5bcfdd1c01d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a5bcfdd1c01d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a5bcfdd62bcb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a5bcfdd62bcb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a5bcfdd62bcb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a5bcfdd62bcb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a5bcfdde8050 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a5bcfdde8050 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a5bcfdde8050>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a5bcfdde8050>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a5bcfde26927 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a5bcfde26927 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a5bcfde26927>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a5bcfde26927>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a5bcfdef295a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a5bcfdef295a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a5bcfdef295a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a5bcfdef295a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_afbce00b75c4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_afbce00b75c4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_afbce00b75c4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_afbce00b75c4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_afbce0134772 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_afbce0134772 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_afbce0134772>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_afbce0134772>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_afbce017b320 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_afbce017b320 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_afbce017b320>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_afbce017b320>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_afbce01f84ce {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_afbce01f84ce {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_afbce01f84ce>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_afbce01f84ce>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_afbce023f07c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_afbce023f07c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_afbce023f07c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_afbce023f07c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b4b3fb33d0d4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b4b3fb33d0d4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b4b3fb33d0d4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b4b3fb33d0d4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b4b3fb383c82 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b4b3fb383c82 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b4b3fb383c82>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b4b3fb383c82>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b4b3fb3ca830 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b4b3fb3ca830 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b4b3fb3ca830>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b4b3fb3ca830>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cebd019c1c4d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cebd019c1c4d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cebd019c1c4d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cebd019c1c4d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cebd01a087fb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cebd01a087fb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cebd01a087fb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cebd01a087fb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cebd01a4f3a9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cebd01a4f3a9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cebd01a4f3a9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cebd01a4f3a9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cebd01acc557 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cebd01acc557 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cebd01acc557>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cebd01acc557>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d8bce545309d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d8bce545309d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d8bce545309d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d8bce545309d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d8bce5499c4b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d8bce5499c4b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d8bce5499c4b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d8bce5499c4b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d8bce5516df9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d8bce5516df9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d8bce5516df9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d8bce5516df9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d8bce555d9a7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d8bce555d9a7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d8bce555d9a7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d8bce555d9a7>()];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// module-local | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct comp_coeff_val {
    pub lsb: u8, // offset=0
    pub msb: u8, // offset=1
}
unsafe impl Sync for comp_coeff_val {}
const _: [(); 2] = [(); core::mem::size_of::<comp_coeff_val>()];
const _: [(); 1] = [(); core::mem::align_of::<comp_coeff_val>()];
const _: [(); 0] = [(); core::mem::offset_of!(comp_coeff_val, lsb)];
const _: [(); 1] = [(); core::mem::offset_of!(comp_coeff_val, msb)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_ops {
    _pad_0: [u8; 16],
    pub suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=16
    pub resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=24
    pub freeze: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=32
    pub thaw: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=40
    pub poweroff: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=48
    pub restore: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=56
    _pad_1: [u8; 96],
    pub runtime_suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=160
    pub runtime_resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=168
    pub runtime_idle: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=176
}
unsafe impl Sync for dev_pm_ops {}
const _: [(); 184] = [(); core::mem::size_of::<dev_pm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(dev_pm_ops, suspend)];
const _: [(); 24] = [(); core::mem::offset_of!(dev_pm_ops, resume)];
const _: [(); 32] = [(); core::mem::offset_of!(dev_pm_ops, freeze)];
const _: [(); 40] = [(); core::mem::offset_of!(dev_pm_ops, thaw)];
const _: [(); 48] = [(); core::mem::offset_of!(dev_pm_ops, poweroff)];
const _: [(); 56] = [(); core::mem::offset_of!(dev_pm_ops, restore)];
const _: [(); 160] = [(); core::mem::offset_of!(dev_pm_ops, runtime_suspend)];
const _: [(); 168] = [(); core::mem::offset_of!(dev_pm_ops, runtime_resume)];
const _: [(); 176] = [(); core::mem::offset_of!(dev_pm_ops, runtime_idle)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 64],
    pub parent: *mut device, // offset=64
    _pad_1: [u8; 640],
    pub of_node: *mut device_node, // offset=712
    _pad_2: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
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
    pub name: *const u8, // offset=0
    _pad_0: [u8; 200],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_node, name)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct interp_sample_rate {
    pub sample_rate: i32, // offset=0
    pub rate_val: i32, // offset=4
}
unsafe impl Sync for interp_sample_rate {}
const _: [(); 8] = [(); core::mem::size_of::<interp_sample_rate>()];
const _: [(); 4] = [(); core::mem::align_of::<interp_sample_rate>()];
const _: [(); 0] = [(); core::mem::offset_of!(interp_sample_rate, sample_rate)];
const _: [(); 4] = [(); core::mem::offset_of!(interp_sample_rate, rate_val)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct list_head {
    _pad_0: [u8; 16],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpass_cdc_comp_setting {
    pub upper_gain_int: i32, // offset=0
    pub lower_gain_int: i32, // offset=4
    pub ana_addr_map: i32, // offset=8
}
unsafe impl Sync for lpass_cdc_comp_setting {}
const _: [(); 12] = [(); core::mem::size_of::<lpass_cdc_comp_setting>()];
const _: [(); 4] = [(); core::mem::align_of::<lpass_cdc_comp_setting>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_cdc_comp_setting, upper_gain_int)];
const _: [(); 4] = [(); core::mem::offset_of!(lpass_cdc_comp_setting, lower_gain_int)];
const _: [(); 8] = [(); core::mem::offset_of!(lpass_cdc_comp_setting, ana_addr_map)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpass_cdc_rx_macro_fir_filter_ctl {
    pub path_idx: u32, // offset=0
    pub grp_idx: u32, // offset=4
    pub bytes_ext: soc_bytes_ext, // offset=8
}
unsafe impl Sync for lpass_cdc_rx_macro_fir_filter_ctl {}
const _: [(); 96] = [(); core::mem::size_of::<lpass_cdc_rx_macro_fir_filter_ctl>()];
const _: [(); 8] = [(); core::mem::align_of::<lpass_cdc_rx_macro_fir_filter_ctl>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_fir_filter_ctl, path_idx)];
const _: [(); 4] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_fir_filter_ctl, grp_idx)];
const _: [(); 8] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_fir_filter_ctl, bytes_ext)];

// module-local | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpass_cdc_rx_macro_idle_detect_config {
    pub hph_idle_thr: u8, // offset=0
    pub hph_idle_detect_en: u8, // offset=1
}
unsafe impl Sync for lpass_cdc_rx_macro_idle_detect_config {}
const _: [(); 2] = [(); core::mem::size_of::<lpass_cdc_rx_macro_idle_detect_config>()];
const _: [(); 1] = [(); core::mem::align_of::<lpass_cdc_rx_macro_idle_detect_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_idle_detect_config, hph_idle_thr)];
const _: [(); 1] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_idle_detect_config, hph_idle_detect_en)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpass_cdc_rx_macro_iir_filter_ctl {
    pub iir_idx: u32, // offset=0
    pub band_idx: u32, // offset=4
    pub bytes_ext: soc_bytes_ext, // offset=8
}
unsafe impl Sync for lpass_cdc_rx_macro_iir_filter_ctl {}
const _: [(); 96] = [(); core::mem::size_of::<lpass_cdc_rx_macro_iir_filter_ctl>()];
const _: [(); 8] = [(); core::mem::align_of::<lpass_cdc_rx_macro_iir_filter_ctl>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_iir_filter_ctl, iir_idx)];
const _: [(); 4] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_iir_filter_ctl, band_idx)];
const _: [(); 8] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_iir_filter_ctl, bytes_ext)];

// module-local | clang sizeof=2312 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpass_cdc_rx_macro_priv {
    pub dev: *mut device, // offset=0
    pub comp_enabled: [i32; 2], // offset=8
    pub is_pcm_enabled: u8, // offset=16
    _pad_0: [u8; 3],
    pub main_clk_users: [i32; 3], // offset=20
    pub rx_port_value: [i32; 6], // offset=32
    pub prim_int_users: [u16; 3], // offset=56
    _pad_1: [u8; 2],
    pub rx_mclk_users: i32, // offset=64
    pub swr_clk_users: i32, // offset=68
    pub dapm_mclk_enable: bool, // offset=72
    pub reset_swr: bool, // offset=73
    _pad_2: [u8; 2],
    pub clsh_users: i32, // offset=76
    pub rx_mclk_cnt: i32, // offset=80
    pub fir_total_coeff_num: [u8; 2], // offset=84
    pub is_native_on: bool, // offset=86
    pub is_ear_mode_on: bool, // offset=87
    pub is_fir_filter_on: bool, // offset=88
    pub is_fir_coeff_written: [[bool; 2]; 2], // offset=89
    pub is_fir_capable: bool, // offset=93
    pub dev_up: bool, // offset=94
    pub pre_dev_up: bool, // offset=95
    pub hph_pwr_mode: bool, // offset=96
    pub hph_hd2_mode: bool, // offset=97
    _pad_3: [u8; 6],
    pub mclk_lock: mutex, // offset=104
    pub swr_clk_lock: mutex, // offset=128
    pub swr_ctrl_data: *mut rx_swr_ctrl_data, // offset=152
    pub swr_plat_data: rx_swr_ctrl_platform_data, // offset=160
    pub lpass_cdc_rx_macro_add_child_devices_work: work_struct, // offset=216
    pub rx_swr_gpio_p: *mut device_node, // offset=248
    pub component: *mut snd_soc_component, // offset=256
    pub active_ch_mask: [u64; 8], // offset=264
    pub active_ch_cnt: [u64; 8], // offset=328
    pub bit_width: [u16; 8], // offset=392
    pub rx_io_base: *mut u8, // offset=408
    pub rx_mclk_mode_muxsel: *mut u8, // offset=416
    pub idle_det_cfg: lpass_cdc_rx_macro_idle_detect_config, // offset=424
    pub sidetone_coeff_array: [[[u8; 20]; 5]; 2], // offset=426
    _pad_4: [u8; 2],
    pub fir_coeff_array: [[[u32; 100]; 2]; 2], // offset=628
    pub num_fir_coeff: [[u32; 2]; 2], // offset=2228
    _pad_5: [u8; 4],
    pub pdev_child_devices: [*mut platform_device; 3], // offset=2248
    pub child_count: i32, // offset=2272
    pub is_softclip_on: i32, // offset=2276
    pub is_aux_hpf_on: i32, // offset=2280
    pub softclip_clk_users: i32, // offset=2284
    pub clk_id: u16, // offset=2288
    pub default_clk_id: u16, // offset=2290
    _pad_6: [u8; 4],
    pub hifi_fir_clk: *mut clk, // offset=2296
    pub rx0_gain_val: i8, // offset=2304
    pub rx1_gain_val: i8, // offset=2305
    _pad_7: [u8; 2],
    pub pcm_select_users: i32, // offset=2308
}
unsafe impl Sync for lpass_cdc_rx_macro_priv {}
const _: [(); 2312] = [(); core::mem::size_of::<lpass_cdc_rx_macro_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<lpass_cdc_rx_macro_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, comp_enabled)];
const _: [(); 16] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, is_pcm_enabled)];
const _: [(); 20] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, main_clk_users)];
const _: [(); 32] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, rx_port_value)];
const _: [(); 56] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, prim_int_users)];
const _: [(); 64] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, rx_mclk_users)];
const _: [(); 68] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, swr_clk_users)];
const _: [(); 72] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, dapm_mclk_enable)];
const _: [(); 73] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, reset_swr)];
const _: [(); 76] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, clsh_users)];
const _: [(); 80] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, rx_mclk_cnt)];
const _: [(); 84] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, fir_total_coeff_num)];
const _: [(); 86] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, is_native_on)];
const _: [(); 87] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, is_ear_mode_on)];
const _: [(); 88] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, is_fir_filter_on)];
const _: [(); 89] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, is_fir_coeff_written)];
const _: [(); 93] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, is_fir_capable)];
const _: [(); 94] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, dev_up)];
const _: [(); 95] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, pre_dev_up)];
const _: [(); 96] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, hph_pwr_mode)];
const _: [(); 97] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, hph_hd2_mode)];
const _: [(); 104] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, mclk_lock)];
const _: [(); 128] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, swr_clk_lock)];
const _: [(); 152] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, swr_ctrl_data)];
const _: [(); 160] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, swr_plat_data)];
const _: [(); 216] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, lpass_cdc_rx_macro_add_child_devices_work)];
const _: [(); 248] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, rx_swr_gpio_p)];
const _: [(); 256] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, component)];
const _: [(); 264] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, active_ch_mask)];
const _: [(); 328] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, active_ch_cnt)];
const _: [(); 392] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, bit_width)];
const _: [(); 408] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, rx_io_base)];
const _: [(); 416] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, rx_mclk_mode_muxsel)];
const _: [(); 424] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, idle_det_cfg)];
const _: [(); 426] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, sidetone_coeff_array)];
const _: [(); 628] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, fir_coeff_array)];
const _: [(); 2228] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, num_fir_coeff)];
const _: [(); 2248] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, pdev_child_devices)];
const _: [(); 2272] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, child_count)];
const _: [(); 2276] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, is_softclip_on)];
const _: [(); 2280] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, is_aux_hpf_on)];
const _: [(); 2284] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, softclip_clk_users)];
const _: [(); 2288] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, clk_id)];
const _: [(); 2290] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, default_clk_id)];
const _: [(); 2296] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, hifi_fir_clk)];
const _: [(); 2304] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, rx0_gain_val)];
const _: [(); 2305] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, rx1_gain_val)];
const _: [(); 2308] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_priv, pcm_select_users)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lpass_cdc_rx_macro_reg_mask_val {
    pub reg: u16, // offset=0
    pub mask: u8, // offset=2
    pub val: u8, // offset=3
}
unsafe impl Sync for lpass_cdc_rx_macro_reg_mask_val {}
const _: [(); 4] = [(); core::mem::size_of::<lpass_cdc_rx_macro_reg_mask_val>()];
const _: [(); 2] = [(); core::mem::align_of::<lpass_cdc_rx_macro_reg_mask_val>()];
const _: [(); 0] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_reg_mask_val, reg)];
const _: [(); 2] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_reg_mask_val, mask)];
const _: [(); 3] = [(); core::mem::offset_of!(lpass_cdc_rx_macro_reg_mask_val, val)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct macro_ops {
    pub init: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=0
    pub exit: Option<unsafe extern "C" fn(*mut snd_soc_component) -> i32>, // offset=8
    pub num_dais: u16, // offset=16
    _pad_0: [u8; 6],
    pub dev: *mut device, // offset=24
    pub dai_ptr: *mut snd_soc_dai_driver, // offset=32
    pub mclk_fn: Option<unsafe extern "C" fn(*mut device, bool) -> i32>, // offset=40
    pub event_handler: Option<unsafe extern "C" fn(*mut snd_soc_component, u16, u32) -> i32>, // offset=48
    pub reg_wake_irq: Option<unsafe extern "C" fn(*mut snd_soc_component, u32) -> i32>, // offset=56
    pub set_port_map: Option<unsafe extern "C" fn(*mut snd_soc_component, u32, u32, *mut core::ffi::c_void) -> i32>, // offset=64
    pub clk_div_get: Option<unsafe extern "C" fn(*mut snd_soc_component, u32) -> i32>, // offset=72
    pub reg_evt_listener: Option<unsafe extern "C" fn(*mut snd_soc_component, bool) -> i32>, // offset=80
    pub clk_enable: Option<unsafe extern "C" fn(*mut snd_soc_component, bool) -> i32>, // offset=88
    pub io_base: *mut u8, // offset=96
    pub clk_id_req: u16, // offset=104
    pub default_clk_id: u16, // offset=106
    _pad_1: [u8; 4],
}
unsafe impl Sync for macro_ops {}
const _: [(); 112] = [(); core::mem::size_of::<macro_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<macro_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(macro_ops, init)];
const _: [(); 8] = [(); core::mem::offset_of!(macro_ops, exit)];
const _: [(); 16] = [(); core::mem::offset_of!(macro_ops, num_dais)];
const _: [(); 24] = [(); core::mem::offset_of!(macro_ops, dev)];
const _: [(); 32] = [(); core::mem::offset_of!(macro_ops, dai_ptr)];
const _: [(); 40] = [(); core::mem::offset_of!(macro_ops, mclk_fn)];
const _: [(); 48] = [(); core::mem::offset_of!(macro_ops, event_handler)];
const _: [(); 56] = [(); core::mem::offset_of!(macro_ops, reg_wake_irq)];
const _: [(); 64] = [(); core::mem::offset_of!(macro_ops, set_port_map)];
const _: [(); 72] = [(); core::mem::offset_of!(macro_ops, clk_div_get)];
const _: [(); 80] = [(); core::mem::offset_of!(macro_ops, reg_evt_listener)];
const _: [(); 88] = [(); core::mem::offset_of!(macro_ops, clk_enable)];
const _: [(); 96] = [(); core::mem::offset_of!(macro_ops, io_base)];
const _: [(); 104] = [(); core::mem::offset_of!(macro_ops, clk_id_req)];
const _: [(); 106] = [(); core::mem::offset_of!(macro_ops, default_clk_id)];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regmap { _opaque: [u8; 0] }
unsafe impl Sync for regmap {}

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rx_swr_ctrl_data {
    pub rx_swr_pdev: *mut platform_device, // offset=0
}
unsafe impl Sync for rx_swr_ctrl_data {}
const _: [(); 8] = [(); core::mem::size_of::<rx_swr_ctrl_data>()];
const _: [(); 8] = [(); core::mem::align_of::<rx_swr_ctrl_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(rx_swr_ctrl_data, rx_swr_pdev)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rx_swr_ctrl_platform_data {
    pub handle: *mut core::ffi::c_void, // offset=0
    pub read: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32>, // offset=8
    pub write: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32, i32) -> i32>, // offset=16
    pub bulk_write: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32, *mut u32, u64) -> i32>, // offset=24
    pub clk: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=32
    pub core_vote: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>, // offset=40
    pub handle_irq: Option<unsafe extern "C" fn(*mut core::ffi::c_void, Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, *mut core::ffi::c_void, i32) -> i32>, // offset=48
}
unsafe impl Sync for rx_swr_ctrl_platform_data {}
const _: [(); 56] = [(); core::mem::size_of::<rx_swr_ctrl_platform_data>()];
const _: [(); 8] = [(); core::mem::align_of::<rx_swr_ctrl_platform_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(rx_swr_ctrl_platform_data, handle)];
const _: [(); 8] = [(); core::mem::offset_of!(rx_swr_ctrl_platform_data, read)];
const _: [(); 16] = [(); core::mem::offset_of!(rx_swr_ctrl_platform_data, write)];
const _: [(); 24] = [(); core::mem::offset_of!(rx_swr_ctrl_platform_data, bulk_write)];
const _: [(); 32] = [(); core::mem::offset_of!(rx_swr_ctrl_platform_data, clk)];
const _: [(); 40] = [(); core::mem::offset_of!(rx_swr_ctrl_platform_data, core_vote)];
const _: [(); 48] = [(); core::mem::offset_of!(rx_swr_ctrl_platform_data, handle_irq)];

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
    _pad_0: [u8; 60],
    pub stream: i32, // offset=60
    _pad_1: [u8; 288],
}
unsafe impl Sync for snd_pcm_substream {}
const _: [(); 352] = [(); core::mem::size_of::<snd_pcm_substream>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_pcm_substream>()];
const _: [(); 60] = [(); core::mem::offset_of!(snd_pcm_substream, stream)];

// kernel-abi | clang sizeof=624 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_soc_card {
    _pad_0: [u8; 624],
}
unsafe impl Sync for snd_soc_card {}
const _: [(); 624] = [(); core::mem::size_of::<snd_soc_card>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_card>()];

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

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai {
    pub name: *const u8, // offset=0
    pub id: i32, // offset=8
    _pad_0: [u8; 100],
    pub component: *mut snd_soc_component, // offset=112
    _pad_1: [u8; 64],
}
unsafe impl Sync for snd_soc_dai {}
const _: [(); 184] = [(); core::mem::size_of::<snd_soc_dai>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dai, name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dai, id)];
const _: [(); 112] = [(); core::mem::offset_of!(snd_soc_dai, component)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_driver {
    pub name: *const u8, // offset=0
    pub id: u32, // offset=8
    _pad_0: [u8; 76],
    pub ops: *const snd_soc_dai_ops, // offset=88
    _pad_1: [u8; 8],
    pub capture: snd_soc_pcm_stream, // offset=104
    pub playback: snd_soc_pcm_stream, // offset=152
    _pad_2: [u8; 8],
}
unsafe impl Sync for snd_soc_dai_driver {}
const _: [(); 208] = [(); core::mem::size_of::<snd_soc_dai_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(snd_soc_dai_driver, name)];
const _: [(); 8] = [(); core::mem::offset_of!(snd_soc_dai_driver, id)];
const _: [(); 88] = [(); core::mem::offset_of!(snd_soc_dai_driver, ops)];
const _: [(); 104] = [(); core::mem::offset_of!(snd_soc_dai_driver, capture)];
const _: [(); 152] = [(); core::mem::offset_of!(snd_soc_dai_driver, playback)];

// kernel-abi | clang sizeof=224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snd_soc_dai_ops {
    _pad_0: [u8; 104],
    pub get_channel_map: Option<unsafe extern "C" fn(*const snd_soc_dai, *mut u32, *mut u32, *mut u32, *mut u32) -> i32>, // offset=104
    _pad_1: [u8; 48],
    pub hw_params: Option<unsafe extern "C" fn(*mut snd_pcm_substream, *mut snd_pcm_hw_params, *mut snd_soc_dai) -> i32>, // offset=160
    _pad_2: [u8; 56],
}
unsafe impl Sync for snd_soc_dai_ops {}
const _: [(); 224] = [(); core::mem::size_of::<snd_soc_dai_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dai_ops>()];
const _: [(); 104] = [(); core::mem::offset_of!(snd_soc_dai_ops, get_channel_map)];
const _: [(); 160] = [(); core::mem::offset_of!(snd_soc_dai_ops, hw_params)];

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct snd_soc_dapm_update {
    _pad_0: [u8; 40],
}
unsafe impl Sync for snd_soc_dapm_update {}
const _: [(); 40] = [(); core::mem::size_of::<snd_soc_dapm_update>()];
const _: [(); 8] = [(); core::mem::align_of::<snd_soc_dapm_update>()];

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
    _pad_8: [u8; 168],
    pub channel: i32, // offset=312
    _pad_9: [u8; 4],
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
const _: [(); 312] = [(); core::mem::offset_of!(snd_soc_dapm_widget, channel)];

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

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct swrm_port_config {
    pub size: u32, // offset=0
    pub uc: u32, // offset=4
    pub params: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for swrm_port_config {}
const _: [(); 16] = [(); core::mem::size_of::<swrm_port_config>()];
const _: [(); 8] = [(); core::mem::align_of::<swrm_port_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(swrm_port_config, size)];
const _: [(); 4] = [(); core::mem::offset_of!(swrm_port_config, uc)];
const _: [(); 8] = [(); core::mem::offset_of!(swrm_port_config, params)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wcd_imped_val {
    pub imped_val: u32, // offset=0
    pub index: u8, // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for wcd_imped_val {}
const _: [(); 8] = [(); core::mem::size_of::<wcd_imped_val>()];
const _: [(); 4] = [(); core::mem::align_of::<wcd_imped_val>()];
const _: [(); 0] = [(); core::mem::offset_of!(wcd_imped_val, imped_val)];
const _: [(); 4] = [(); core::mem::offset_of!(wcd_imped_val, index)];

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

