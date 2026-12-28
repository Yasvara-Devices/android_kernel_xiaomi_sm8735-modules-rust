// ===========================================================================
// LAYER 1: Module Core Logic — lpass_cdc_va_macro
// Source: qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc-va-macro.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static digital_gain: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((8u64)) as u32);
__init[2] = (0 as u32);
__init[3] = (((1 as i32)) as u32);
__init } };
    pub static mut va_tx_unmute_delay: i32 = (40 as i32);
    pub static __param_str_va_tx_unmute_delay: [u8; 19] = [118u8, 97u8, 95u8, 116u8, 120u8, 95u8, 117u8, 110u8, 109u8, 117u8, 116u8, 101u8, 95u8, 100u8, 101u8, 108u8, 97u8, 121u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_va_tx_unmute_delay: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_va_tx_unmute_delay))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.perm = (((436 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (va_tx_unmute_delay))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static mut lpass_cdc_va_macro_dai_ops: snd_soc_dai_ops = unsafe { { let mut __init: snd_soc_dai_ops = core::mem::zeroed();
__init.hw_params = Some(lpass_cdc_va_macro_hw_params);
__init.get_channel_map = Some(lpass_cdc_va_macro_get_channel_map);
__init.mute_stream = Some(lpass_cdc_va_mute_stream);
__init } };
    pub static mut lpass_cdc_va_macro_dai: [snd_soc_dai_driver; 3] = unsafe { { let mut __init: [snd_soc_dai_driver; 3] = core::mem::zeroed();
__init[0].name = ((b"va_macro_tx1\0".as_ptr()) as *const u8);
__init[0].id = (((1 as i32)) as u32);
__init[0].capture.stream_name = ((b"VA_AIF1 Capture\0".as_ptr()) as *const u8);
__init[0].capture.rates = (5290 as u32);
__init[0].capture.formats = (4294967364 as u64);
__init[0].capture.rate_max = (((192000 as i32)) as u32);
__init[0].capture.rate_min = (((8000 as i32)) as u32);
__init[0].capture.channels_min = (((1 as i32)) as u32);
__init[0].capture.channels_max = (((8 as i32)) as u32);
__init[0].ops = (((((&raw mut (lpass_cdc_va_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[1].name = ((b"va_macro_tx2\0".as_ptr()) as *const u8);
__init[1].id = (((2 as i32)) as u32);
__init[1].capture.stream_name = ((b"VA_AIF2 Capture\0".as_ptr()) as *const u8);
__init[1].capture.rates = (5290 as u32);
__init[1].capture.formats = (4294967364 as u64);
__init[1].capture.rate_max = (((192000 as i32)) as u32);
__init[1].capture.rate_min = (((8000 as i32)) as u32);
__init[1].capture.channels_min = (((1 as i32)) as u32);
__init[1].capture.channels_max = (((8 as i32)) as u32);
__init[1].ops = (((((&raw mut (lpass_cdc_va_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[2].name = ((b"va_macro_tx3\0".as_ptr()) as *const u8);
__init[2].id = (((3 as i32)) as u32);
__init[2].capture.stream_name = ((b"VA_AIF3 Capture\0".as_ptr()) as *const u8);
__init[2].capture.rates = (5290 as u32);
__init[2].capture.formats = (4294967364 as u64);
__init[2].capture.rate_max = (((192000 as i32)) as u32);
__init[2].capture.rate_min = (((8000 as i32)) as u32);
__init[2].capture.channels_min = (((1 as i32)) as u32);
__init[2].capture.channels_max = (((8 as i32)) as u32);
__init[2].ops = (((((&raw mut (lpass_cdc_va_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init } };
    pub static mut adc_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[1] = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init } };
    pub static va_dec0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12548 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (adc_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static va_dec0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"va_dec0\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (va_dec0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static va_dec1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12556 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (adc_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static va_dec1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"va_dec1\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (va_dec1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static va_dec2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12564 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (adc_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static va_dec2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"va_dec2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (va_dec2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static va_dec3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12572 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (adc_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static va_dec3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"va_dec3\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (va_dec3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut dmic_mux_text: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[2] = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[3] = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[4] = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[5] = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[6] = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[7] = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[8] = ((b"DMIC7\0".as_ptr()) as *const u8);
__init } };
    pub static va_dmic0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12544 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (dmic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static va_dmic0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"va_dmic0\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_va_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (va_dmic0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static va_dmic1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12552 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (dmic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static va_dmic1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"va_dmic1\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_va_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (va_dmic1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static va_dmic2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12560 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (dmic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static va_dmic2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"va_dmic2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_va_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (va_dmic2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static va_dmic3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12568 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (dmic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static va_dmic3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"va_dmic3\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_va_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (va_dmic3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut smic_mux_text: [*const u8; 13] = unsafe { { let mut __init: [*const u8; 13] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[2] = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[3] = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[4] = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[5] = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[6] = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[7] = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[8] = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[9] = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[10] = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[11] = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[12] = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init } };
    pub static va_smic0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12544 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((13 as u64)) as u32);
__init.texts = (((&raw mut (smic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static va_smic0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"va_smic0\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_va_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (va_smic0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static va_smic1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12552 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((13 as u64)) as u32);
__init.texts = (((&raw mut (smic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static va_smic1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"va_smic1\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_va_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (va_smic1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static va_smic2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12560 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((13 as u64)) as u32);
__init.texts = (((&raw mut (smic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static va_smic2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"va_smic2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_va_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (va_smic2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static va_smic3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12568 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((13 as u64)) as u32);
__init.texts = (((&raw mut (smic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static va_smic3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"va_smic3\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_va_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (va_smic3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_0: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_1: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((1 as i32)) as u32);
__init.rshift = (((1 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_2: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((2 as i32)) as u32);
__init.rshift = (((2 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_3: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((3 as i32)) as u32);
__init.rshift = (((3 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static va_aif1_cap_mixer: core::mem::MaybeUninit<[snd_kcontrol_new; 4]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 4]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"DEC0\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(lpass_cdc_va_macro_tx_mixer_get);
(*__p)[0].put = Some(lpass_cdc_va_macro_tx_mixer_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"DEC1\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(lpass_cdc_va_macro_tx_mixer_get);
(*__p)[1].put = Some(lpass_cdc_va_macro_tx_mixer_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"DEC2\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(lpass_cdc_va_macro_tx_mixer_get);
(*__p)[2].put = Some(lpass_cdc_va_macro_tx_mixer_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"DEC3\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(lpass_cdc_va_macro_tx_mixer_get);
(*__p)[3].put = Some(lpass_cdc_va_macro_tx_mixer_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_3))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_4: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_5: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((1 as i32)) as u32);
__init.rshift = (((1 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_6: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((2 as i32)) as u32);
__init.rshift = (((2 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_7: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((3 as i32)) as u32);
__init.rshift = (((3 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static va_aif2_cap_mixer: core::mem::MaybeUninit<[snd_kcontrol_new; 4]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 4]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"DEC0\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(lpass_cdc_va_macro_tx_mixer_get);
(*__p)[0].put = Some(lpass_cdc_va_macro_tx_mixer_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_4))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"DEC1\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(lpass_cdc_va_macro_tx_mixer_get);
(*__p)[1].put = Some(lpass_cdc_va_macro_tx_mixer_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_5))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"DEC2\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(lpass_cdc_va_macro_tx_mixer_get);
(*__p)[2].put = Some(lpass_cdc_va_macro_tx_mixer_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_6))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"DEC3\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(lpass_cdc_va_macro_tx_mixer_get);
(*__p)[3].put = Some(lpass_cdc_va_macro_tx_mixer_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_7))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_8: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_9: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((1 as i32)) as u32);
__init.rshift = (((1 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_10: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((2 as i32)) as u32);
__init.rshift = (((2 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_11: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((3 as i32)) as u32);
__init.rshift = (((3 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static va_aif3_cap_mixer: core::mem::MaybeUninit<[snd_kcontrol_new; 4]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 4]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"DEC0\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(lpass_cdc_va_macro_tx_mixer_get);
(*__p)[0].put = Some(lpass_cdc_va_macro_tx_mixer_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_8))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"DEC1\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(lpass_cdc_va_macro_tx_mixer_get);
(*__p)[1].put = Some(lpass_cdc_va_macro_tx_mixer_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_9))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"DEC2\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(lpass_cdc_va_macro_tx_mixer_get);
(*__p)[2].put = Some(lpass_cdc_va_macro_tx_mixer_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_10))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"DEC3\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(lpass_cdc_va_macro_tx_mixer_get);
(*__p)[3].put = Some(lpass_cdc_va_macro_tx_mixer_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_11))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_va_macro_dapm_widgets: [snd_soc_dapm_widget; 31] = unsafe { { let mut __init: [snd_soc_dapm_widget; 31] = core::mem::zeroed();
__init[0].id = (((25 as i32)) as u32);
__init[0].name = ((b"VA_AIF1 CAP\0".as_ptr()) as *const u8);
__init[0].sname = ((b"VA_AIF1 Capture\0".as_ptr()) as *const u8);
__init[0].channel = (0 as i32);
__init[0].reg = ((1 as i32)).wrapping_neg();
__init[0].mask = (((1 as i32)) as u32);
__init[0].shift = (((1 as i32)) as u8);
__init[0].on_val = (((1 as i32)) as u32);
__init[0].off_val = (0 as u32);
__init[0].event = Some(lpass_cdc_va_macro_enable_tx);
__init[0].event_flags = (((6 as i32)) as u16);
__init[1].id = (((25 as i32)) as u32);
__init[1].name = ((b"VA_AIF2 CAP\0".as_ptr()) as *const u8);
__init[1].sname = ((b"VA_AIF2 Capture\0".as_ptr()) as *const u8);
__init[1].channel = (0 as i32);
__init[1].reg = ((1 as i32)).wrapping_neg();
__init[1].mask = (((1 as i32)) as u32);
__init[1].shift = (((2 as i32)) as u8);
__init[1].on_val = (((1 as i32)) as u32);
__init[1].off_val = (0 as u32);
__init[1].event = Some(lpass_cdc_va_macro_enable_tx);
__init[1].event_flags = (((6 as i32)) as u16);
__init[2].id = (((25 as i32)) as u32);
__init[2].name = ((b"VA_AIF3 CAP\0".as_ptr()) as *const u8);
__init[2].sname = ((b"VA_AIF3 Capture\0".as_ptr()) as *const u8);
__init[2].channel = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init[2].mask = (((1 as i32)) as u32);
__init[2].shift = (((3 as i32)) as u8);
__init[2].on_val = (((1 as i32)) as u32);
__init[2].off_val = (0 as u32);
__init[2].event = Some(lpass_cdc_va_macro_enable_tx);
__init[2].event_flags = (((6 as i32)) as u16);
__init[3].id = (((5 as i32)) as u32);
__init[3].name = ((b"VA_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[3].reg = ((1 as i32)).wrapping_neg();
__init[3].mask = (((1 as i32)) as u32);
__init[3].shift = (((1 as i32)) as u8);
__init[3].on_val = (((1 as i32)) as u32);
__init[3].off_val = (0 as u32);
__init[3].kcontrol_news = (((((&raw const (va_aif1_cap_mixer))) as *const [snd_kcontrol_new; 4])) as *const snd_kcontrol_new);
__init[3].num_kcontrols = (((4 as u64)) as i32);
__init[4].id = (((5 as i32)) as u32);
__init[4].name = ((b"VA_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[4].reg = ((1 as i32)).wrapping_neg();
__init[4].mask = (((1 as i32)) as u32);
__init[4].shift = (((2 as i32)) as u8);
__init[4].on_val = (((1 as i32)) as u32);
__init[4].off_val = (0 as u32);
__init[4].kcontrol_news = (((((&raw const (va_aif2_cap_mixer))) as *const [snd_kcontrol_new; 4])) as *const snd_kcontrol_new);
__init[4].num_kcontrols = (((4 as u64)) as i32);
__init[5].id = (((5 as i32)) as u32);
__init[5].name = ((b"VA_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[5].reg = ((1 as i32)).wrapping_neg();
__init[5].mask = (((1 as i32)) as u32);
__init[5].shift = (((3 as i32)) as u8);
__init[5].on_val = (((1 as i32)) as u32);
__init[5].off_val = (0 as u32);
__init[5].kcontrol_news = (((((&raw const (va_aif3_cap_mixer))) as *const [snd_kcontrol_new; 4])) as *const snd_kcontrol_new);
__init[5].num_kcontrols = (((4 as u64)) as i32);
__init[6].id = (((2 as i32)) as u32);
__init[6].name = ((b"VA DMIC MUX0\0".as_ptr()) as *const u8);
__init[6].reg = ((1 as i32)).wrapping_neg();
__init[6].mask = (((1 as i32)) as u32);
__init[6].shift = (0 as u8);
__init[6].on_val = (((1 as i32)) as u32);
__init[6].off_val = (0 as u32);
__init[6].kcontrol_news = (((((&raw const (va_dmic0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[6].num_kcontrols = (1 as i32);
__init[7].id = (((2 as i32)) as u32);
__init[7].name = ((b"VA DMIC MUX1\0".as_ptr()) as *const u8);
__init[7].reg = ((1 as i32)).wrapping_neg();
__init[7].mask = (((1 as i32)) as u32);
__init[7].shift = (0 as u8);
__init[7].on_val = (((1 as i32)) as u32);
__init[7].off_val = (0 as u32);
__init[7].kcontrol_news = (((((&raw const (va_dmic1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[7].num_kcontrols = (1 as i32);
__init[8].id = (((2 as i32)) as u32);
__init[8].name = ((b"VA DMIC MUX2\0".as_ptr()) as *const u8);
__init[8].reg = ((1 as i32)).wrapping_neg();
__init[8].mask = (((1 as i32)) as u32);
__init[8].shift = (0 as u8);
__init[8].on_val = (((1 as i32)) as u32);
__init[8].off_val = (0 as u32);
__init[8].kcontrol_news = (((((&raw const (va_dmic2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[8].num_kcontrols = (1 as i32);
__init[9].id = (((2 as i32)) as u32);
__init[9].name = ((b"VA DMIC MUX3\0".as_ptr()) as *const u8);
__init[9].reg = ((1 as i32)).wrapping_neg();
__init[9].mask = (((1 as i32)) as u32);
__init[9].shift = (0 as u8);
__init[9].on_val = (((1 as i32)) as u32);
__init[9].off_val = (0 as u32);
__init[9].kcontrol_news = (((((&raw const (va_dmic3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[9].num_kcontrols = (1 as i32);
__init[10].id = (((2 as i32)) as u32);
__init[10].name = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[10].reg = ((1 as i32)).wrapping_neg();
__init[10].mask = (((1 as i32)) as u32);
__init[10].shift = (0 as u8);
__init[10].on_val = (((1 as i32)) as u32);
__init[10].off_val = (0 as u32);
__init[10].kcontrol_news = (((((&raw const (va_smic0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[10].num_kcontrols = (1 as i32);
__init[11].id = (((2 as i32)) as u32);
__init[11].name = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[11].reg = ((1 as i32)).wrapping_neg();
__init[11].mask = (((1 as i32)) as u32);
__init[11].shift = (0 as u8);
__init[11].on_val = (((1 as i32)) as u32);
__init[11].off_val = (0 as u32);
__init[11].kcontrol_news = (((((&raw const (va_smic1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[11].num_kcontrols = (1 as i32);
__init[12].id = (((2 as i32)) as u32);
__init[12].name = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[12].reg = ((1 as i32)).wrapping_neg();
__init[12].mask = (((1 as i32)) as u32);
__init[12].shift = (0 as u8);
__init[12].on_val = (((1 as i32)) as u32);
__init[12].off_val = (0 as u32);
__init[12].kcontrol_news = (((((&raw const (va_smic2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[12].num_kcontrols = (1 as i32);
__init[13].id = (((2 as i32)) as u32);
__init[13].name = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[13].reg = ((1 as i32)).wrapping_neg();
__init[13].mask = (((1 as i32)) as u32);
__init[13].shift = (0 as u8);
__init[13].on_val = (((1 as i32)) as u32);
__init[13].off_val = (0 as u32);
__init[13].kcontrol_news = (((((&raw const (va_smic3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[13].num_kcontrols = (1 as i32);
__init[14].id = (0 as u32);
__init[14].name = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[14].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[14].num_kcontrols = (0 as i32);
__init[14].reg = ((1 as i32)).wrapping_neg();
__init[15].id = (((20 as i32)) as u32);
__init[15].name = ((b"VA MIC BIAS\0".as_ptr()) as *const u8);
__init[15].reg = ((1 as i32)).wrapping_neg();
__init[15].mask = (((1 as i32)) as u32);
__init[15].shift = (0 as u8);
__init[15].on_val = (((1 as i32)) as u32);
__init[15].off_val = (0 as u32);
__init[15].event = Some(lpass_cdc_va_macro_enable_micbias);
__init[15].event_flags = (((9 as i32)) as u16);
__init[16].id = (((9 as i32)) as u32);
__init[16].name = ((b"VA DMIC0\0".as_ptr()) as *const u8);
__init[16].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[16].reg = ((1 as i32)).wrapping_neg();
__init[16].mask = (((1 as i32)) as u32);
__init[16].shift = (0 as u8);
__init[16].on_val = (((1 as i32)) as u32);
__init[16].off_val = (0 as u32);
__init[17].id = (((9 as i32)) as u32);
__init[17].name = ((b"VA DMIC1\0".as_ptr()) as *const u8);
__init[17].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[17].reg = ((1 as i32)).wrapping_neg();
__init[17].mask = (((1 as i32)) as u32);
__init[17].shift = (0 as u8);
__init[17].on_val = (((1 as i32)) as u32);
__init[17].off_val = (0 as u32);
__init[18].id = (((9 as i32)) as u32);
__init[18].name = ((b"VA DMIC2\0".as_ptr()) as *const u8);
__init[18].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[18].reg = ((1 as i32)).wrapping_neg();
__init[18].mask = (((1 as i32)) as u32);
__init[18].shift = (0 as u8);
__init[18].on_val = (((1 as i32)) as u32);
__init[18].off_val = (0 as u32);
__init[19].id = (((9 as i32)) as u32);
__init[19].name = ((b"VA DMIC3\0".as_ptr()) as *const u8);
__init[19].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[19].reg = ((1 as i32)).wrapping_neg();
__init[19].mask = (((1 as i32)) as u32);
__init[19].shift = (0 as u8);
__init[19].on_val = (((1 as i32)) as u32);
__init[19].off_val = (0 as u32);
__init[20].id = (((9 as i32)) as u32);
__init[20].name = ((b"VA DMIC4\0".as_ptr()) as *const u8);
__init[20].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[20].reg = ((1 as i32)).wrapping_neg();
__init[20].mask = (((1 as i32)) as u32);
__init[20].shift = (0 as u8);
__init[20].on_val = (((1 as i32)) as u32);
__init[20].off_val = (0 as u32);
__init[21].id = (((9 as i32)) as u32);
__init[21].name = ((b"VA DMIC5\0".as_ptr()) as *const u8);
__init[21].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[21].reg = ((1 as i32)).wrapping_neg();
__init[21].mask = (((1 as i32)) as u32);
__init[21].shift = (0 as u8);
__init[21].on_val = (((1 as i32)) as u32);
__init[21].off_val = (0 as u32);
__init[22].id = (((9 as i32)) as u32);
__init[22].name = ((b"VA DMIC6\0".as_ptr()) as *const u8);
__init[22].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[22].reg = ((1 as i32)).wrapping_neg();
__init[22].mask = (((1 as i32)) as u32);
__init[22].shift = (0 as u8);
__init[22].on_val = (((1 as i32)) as u32);
__init[22].off_val = (0 as u32);
__init[23].id = (((9 as i32)) as u32);
__init[23].name = ((b"VA DMIC7\0".as_ptr()) as *const u8);
__init[23].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[23].reg = ((1 as i32)).wrapping_neg();
__init[23].mask = (((1 as i32)) as u32);
__init[23].shift = (0 as u8);
__init[23].on_val = (((1 as i32)) as u32);
__init[23].off_val = (0 as u32);
__init[24].id = (((2 as i32)) as u32);
__init[24].name = ((b"VA DEC0 MUX\0".as_ptr()) as *const u8);
__init[24].reg = ((1 as i32)).wrapping_neg();
__init[24].mask = (((1 as i32)) as u32);
__init[24].shift = (0 as u8);
__init[24].on_val = (((1 as i32)) as u32);
__init[24].off_val = (0 as u32);
__init[24].kcontrol_news = (((((&raw const (va_dec0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[24].num_kcontrols = (1 as i32);
__init[24].event = Some(lpass_cdc_va_macro_enable_dec);
__init[24].event_flags = (((15 as i32)) as u16);
__init[25].id = (((2 as i32)) as u32);
__init[25].name = ((b"VA DEC1 MUX\0".as_ptr()) as *const u8);
__init[25].reg = ((1 as i32)).wrapping_neg();
__init[25].mask = (((1 as i32)) as u32);
__init[25].shift = (((1 as i32)) as u8);
__init[25].on_val = (((1 as i32)) as u32);
__init[25].off_val = (0 as u32);
__init[25].kcontrol_news = (((((&raw const (va_dec1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[25].num_kcontrols = (1 as i32);
__init[25].event = Some(lpass_cdc_va_macro_enable_dec);
__init[25].event_flags = (((15 as i32)) as u16);
__init[26].id = (((2 as i32)) as u32);
__init[26].name = ((b"VA DEC2 MUX\0".as_ptr()) as *const u8);
__init[26].reg = ((1 as i32)).wrapping_neg();
__init[26].mask = (((1 as i32)) as u32);
__init[26].shift = (((2 as i32)) as u8);
__init[26].on_val = (((1 as i32)) as u32);
__init[26].off_val = (0 as u32);
__init[26].kcontrol_news = (((((&raw const (va_dec2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[26].num_kcontrols = (1 as i32);
__init[26].event = Some(lpass_cdc_va_macro_enable_dec);
__init[26].event_flags = (((15 as i32)) as u16);
__init[27].id = (((2 as i32)) as u32);
__init[27].name = ((b"VA DEC3 MUX\0".as_ptr()) as *const u8);
__init[27].reg = ((1 as i32)).wrapping_neg();
__init[27].mask = (((1 as i32)) as u32);
__init[27].shift = (((3 as i32)) as u8);
__init[27].on_val = (((1 as i32)) as u32);
__init[27].off_val = (0 as u32);
__init[27].kcontrol_news = (((((&raw const (va_dec3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[27].num_kcontrols = (1 as i32);
__init[27].event = Some(lpass_cdc_va_macro_enable_dec);
__init[27].event_flags = (((15 as i32)) as u16);
__init[28].id = (((20 as i32)) as u32);
__init[28].name = ((b"VA_MCLK\0".as_ptr()) as *const u8);
__init[28].reg = ((1 as i32)).wrapping_neg();
__init[28].mask = (((1 as i32)) as u32);
__init[28].shift = (0 as u8);
__init[28].on_val = (((1 as i32)) as u32);
__init[28].off_val = (0 as u32);
__init[28].event = Some(lpass_cdc_va_macro_mclk_event);
__init[28].event_flags = (((9 as i32)) as u16);
__init[28].subseq = ((1 as i32)).wrapping_neg();
__init[29].id = (((20 as i32)) as u32);
__init[29].name = ((b"VA_SWR_PWR\0".as_ptr()) as *const u8);
__init[29].reg = ((1 as i32)).wrapping_neg();
__init[29].mask = (((1 as i32)) as u32);
__init[29].shift = (0 as u8);
__init[29].on_val = (((1 as i32)) as u32);
__init[29].off_val = (0 as u32);
__init[29].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[29].event_flags = (((9 as i32)) as u16);
__init[29].subseq = (0 as i32);
__init[30].id = (((20 as i32)) as u32);
__init[30].name = ((b"VA_SWR_CLK\0".as_ptr()) as *const u8);
__init[30].reg = ((1 as i32)).wrapping_neg();
__init[30].mask = (((1 as i32)) as u32);
__init[30].shift = (0 as u8);
__init[30].on_val = (((1 as i32)) as u32);
__init[30].off_val = (0 as u32);
__init[30].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[30].event_flags = (((9 as i32)) as u16);
__init[30].subseq = ((1 as i32)).wrapping_neg();
__init } };
    pub static va_audio_map: [snd_soc_dapm_route; 108] = unsafe { { let mut __init: [snd_soc_dapm_route; 108] = core::mem::zeroed();
__init[0].sink = ((b"VA_AIF1 CAP\0".as_ptr()) as *const u8);
__init[0].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[0].source = ((b"VA_MCLK\0".as_ptr()) as *const u8);
__init[1].sink = ((b"VA_AIF2 CAP\0".as_ptr()) as *const u8);
__init[1].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[1].source = ((b"VA_MCLK\0".as_ptr()) as *const u8);
__init[2].sink = ((b"VA_AIF3 CAP\0".as_ptr()) as *const u8);
__init[2].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[2].source = ((b"VA_MCLK\0".as_ptr()) as *const u8);
__init[3].sink = ((b"VA_AIF1 CAP\0".as_ptr()) as *const u8);
__init[3].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[3].source = ((b"VA_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[4].sink = ((b"VA_AIF2 CAP\0".as_ptr()) as *const u8);
__init[4].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[4].source = ((b"VA_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[5].sink = ((b"VA_AIF3 CAP\0".as_ptr()) as *const u8);
__init[5].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[5].source = ((b"VA_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[6].sink = ((b"VA_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[6].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[6].source = ((b"VA DEC0 MUX\0".as_ptr()) as *const u8);
__init[7].sink = ((b"VA_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[7].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[7].source = ((b"VA DEC1 MUX\0".as_ptr()) as *const u8);
__init[8].sink = ((b"VA_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[8].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[8].source = ((b"VA DEC2 MUX\0".as_ptr()) as *const u8);
__init[9].sink = ((b"VA_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[9].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[9].source = ((b"VA DEC3 MUX\0".as_ptr()) as *const u8);
__init[10].sink = ((b"VA_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[10].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[10].source = ((b"VA DEC0 MUX\0".as_ptr()) as *const u8);
__init[11].sink = ((b"VA_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[11].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[11].source = ((b"VA DEC1 MUX\0".as_ptr()) as *const u8);
__init[12].sink = ((b"VA_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[12].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[12].source = ((b"VA DEC2 MUX\0".as_ptr()) as *const u8);
__init[13].sink = ((b"VA_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[13].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[13].source = ((b"VA DEC3 MUX\0".as_ptr()) as *const u8);
__init[14].sink = ((b"VA_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[14].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[14].source = ((b"VA DEC0 MUX\0".as_ptr()) as *const u8);
__init[15].sink = ((b"VA_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[15].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[15].source = ((b"VA DEC1 MUX\0".as_ptr()) as *const u8);
__init[16].sink = ((b"VA_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[16].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[16].source = ((b"VA DEC2 MUX\0".as_ptr()) as *const u8);
__init[17].sink = ((b"VA_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[17].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[17].source = ((b"VA DEC3 MUX\0".as_ptr()) as *const u8);
__init[18].sink = ((b"VA DEC0 MUX\0".as_ptr()) as *const u8);
__init[18].control = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[18].source = ((b"VA DMIC MUX0\0".as_ptr()) as *const u8);
__init[19].sink = ((b"VA DMIC MUX0\0".as_ptr()) as *const u8);
__init[19].control = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[19].source = ((b"VA DMIC0\0".as_ptr()) as *const u8);
__init[20].sink = ((b"VA DMIC MUX0\0".as_ptr()) as *const u8);
__init[20].control = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[20].source = ((b"VA DMIC1\0".as_ptr()) as *const u8);
__init[21].sink = ((b"VA DMIC MUX0\0".as_ptr()) as *const u8);
__init[21].control = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[21].source = ((b"VA DMIC2\0".as_ptr()) as *const u8);
__init[22].sink = ((b"VA DMIC MUX0\0".as_ptr()) as *const u8);
__init[22].control = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[22].source = ((b"VA DMIC3\0".as_ptr()) as *const u8);
__init[23].sink = ((b"VA DMIC MUX0\0".as_ptr()) as *const u8);
__init[23].control = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[23].source = ((b"VA DMIC4\0".as_ptr()) as *const u8);
__init[24].sink = ((b"VA DMIC MUX0\0".as_ptr()) as *const u8);
__init[24].control = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[24].source = ((b"VA DMIC5\0".as_ptr()) as *const u8);
__init[25].sink = ((b"VA DMIC MUX0\0".as_ptr()) as *const u8);
__init[25].control = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[25].source = ((b"VA DMIC6\0".as_ptr()) as *const u8);
__init[26].sink = ((b"VA DMIC MUX0\0".as_ptr()) as *const u8);
__init[26].control = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[26].source = ((b"VA DMIC7\0".as_ptr()) as *const u8);
__init[27].sink = ((b"VA DEC0 MUX\0".as_ptr()) as *const u8);
__init[27].control = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[27].source = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[28].sink = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[28].control = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[28].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[29].sink = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[29].control = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[29].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[30].sink = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[30].control = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[30].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[31].sink = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[31].control = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[31].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[32].sink = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[32].control = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[32].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[33].sink = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[33].control = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[33].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[34].sink = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[34].control = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[34].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[35].sink = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[35].control = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[35].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[36].sink = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[36].control = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[36].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[37].sink = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[37].control = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[37].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[38].sink = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[38].control = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[38].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[39].sink = ((b"VA SMIC MUX0\0".as_ptr()) as *const u8);
__init[39].control = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init[39].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[40].sink = ((b"VA DEC1 MUX\0".as_ptr()) as *const u8);
__init[40].control = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[40].source = ((b"VA DMIC MUX1\0".as_ptr()) as *const u8);
__init[41].sink = ((b"VA DMIC MUX1\0".as_ptr()) as *const u8);
__init[41].control = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[41].source = ((b"VA DMIC0\0".as_ptr()) as *const u8);
__init[42].sink = ((b"VA DMIC MUX1\0".as_ptr()) as *const u8);
__init[42].control = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[42].source = ((b"VA DMIC1\0".as_ptr()) as *const u8);
__init[43].sink = ((b"VA DMIC MUX1\0".as_ptr()) as *const u8);
__init[43].control = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[43].source = ((b"VA DMIC2\0".as_ptr()) as *const u8);
__init[44].sink = ((b"VA DMIC MUX1\0".as_ptr()) as *const u8);
__init[44].control = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[44].source = ((b"VA DMIC3\0".as_ptr()) as *const u8);
__init[45].sink = ((b"VA DMIC MUX1\0".as_ptr()) as *const u8);
__init[45].control = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[45].source = ((b"VA DMIC4\0".as_ptr()) as *const u8);
__init[46].sink = ((b"VA DMIC MUX1\0".as_ptr()) as *const u8);
__init[46].control = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[46].source = ((b"VA DMIC5\0".as_ptr()) as *const u8);
__init[47].sink = ((b"VA DMIC MUX1\0".as_ptr()) as *const u8);
__init[47].control = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[47].source = ((b"VA DMIC6\0".as_ptr()) as *const u8);
__init[48].sink = ((b"VA DMIC MUX1\0".as_ptr()) as *const u8);
__init[48].control = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[48].source = ((b"VA DMIC7\0".as_ptr()) as *const u8);
__init[49].sink = ((b"VA DEC1 MUX\0".as_ptr()) as *const u8);
__init[49].control = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[49].source = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[50].sink = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[50].control = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[50].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[51].sink = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[51].control = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[51].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[52].sink = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[52].control = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[52].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[53].sink = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[53].control = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[53].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[54].sink = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[54].control = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[54].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[55].sink = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[55].control = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[55].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[56].sink = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[56].control = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[56].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[57].sink = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[57].control = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[57].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[58].sink = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[58].control = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[58].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[59].sink = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[59].control = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[59].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[60].sink = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[60].control = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[60].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[61].sink = ((b"VA SMIC MUX1\0".as_ptr()) as *const u8);
__init[61].control = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init[61].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[62].sink = ((b"VA DEC2 MUX\0".as_ptr()) as *const u8);
__init[62].control = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[62].source = ((b"VA DMIC MUX2\0".as_ptr()) as *const u8);
__init[63].sink = ((b"VA DMIC MUX2\0".as_ptr()) as *const u8);
__init[63].control = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[63].source = ((b"VA DMIC0\0".as_ptr()) as *const u8);
__init[64].sink = ((b"VA DMIC MUX2\0".as_ptr()) as *const u8);
__init[64].control = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[64].source = ((b"VA DMIC1\0".as_ptr()) as *const u8);
__init[65].sink = ((b"VA DMIC MUX2\0".as_ptr()) as *const u8);
__init[65].control = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[65].source = ((b"VA DMIC2\0".as_ptr()) as *const u8);
__init[66].sink = ((b"VA DMIC MUX2\0".as_ptr()) as *const u8);
__init[66].control = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[66].source = ((b"VA DMIC3\0".as_ptr()) as *const u8);
__init[67].sink = ((b"VA DMIC MUX2\0".as_ptr()) as *const u8);
__init[67].control = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[67].source = ((b"VA DMIC4\0".as_ptr()) as *const u8);
__init[68].sink = ((b"VA DMIC MUX2\0".as_ptr()) as *const u8);
__init[68].control = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[68].source = ((b"VA DMIC5\0".as_ptr()) as *const u8);
__init[69].sink = ((b"VA DMIC MUX2\0".as_ptr()) as *const u8);
__init[69].control = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[69].source = ((b"VA DMIC6\0".as_ptr()) as *const u8);
__init[70].sink = ((b"VA DMIC MUX2\0".as_ptr()) as *const u8);
__init[70].control = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[70].source = ((b"VA DMIC7\0".as_ptr()) as *const u8);
__init[71].sink = ((b"VA DEC2 MUX\0".as_ptr()) as *const u8);
__init[71].control = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[71].source = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[72].sink = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[72].control = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[72].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[73].sink = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[73].control = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[73].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[74].sink = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[74].control = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[74].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[75].sink = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[75].control = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[75].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[76].sink = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[76].control = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[76].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[77].sink = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[77].control = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[77].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[78].sink = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[78].control = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[78].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[79].sink = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[79].control = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[79].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[80].sink = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[80].control = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[80].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[81].sink = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[81].control = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[81].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[82].sink = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[82].control = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[82].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[83].sink = ((b"VA SMIC MUX2\0".as_ptr()) as *const u8);
__init[83].control = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init[83].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[84].sink = ((b"VA DEC3 MUX\0".as_ptr()) as *const u8);
__init[84].control = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[84].source = ((b"VA DMIC MUX3\0".as_ptr()) as *const u8);
__init[85].sink = ((b"VA DMIC MUX3\0".as_ptr()) as *const u8);
__init[85].control = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[85].source = ((b"VA DMIC0\0".as_ptr()) as *const u8);
__init[86].sink = ((b"VA DMIC MUX3\0".as_ptr()) as *const u8);
__init[86].control = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[86].source = ((b"VA DMIC1\0".as_ptr()) as *const u8);
__init[87].sink = ((b"VA DMIC MUX3\0".as_ptr()) as *const u8);
__init[87].control = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[87].source = ((b"VA DMIC2\0".as_ptr()) as *const u8);
__init[88].sink = ((b"VA DMIC MUX3\0".as_ptr()) as *const u8);
__init[88].control = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[88].source = ((b"VA DMIC3\0".as_ptr()) as *const u8);
__init[89].sink = ((b"VA DMIC MUX3\0".as_ptr()) as *const u8);
__init[89].control = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[89].source = ((b"VA DMIC4\0".as_ptr()) as *const u8);
__init[90].sink = ((b"VA DMIC MUX3\0".as_ptr()) as *const u8);
__init[90].control = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[90].source = ((b"VA DMIC5\0".as_ptr()) as *const u8);
__init[91].sink = ((b"VA DMIC MUX3\0".as_ptr()) as *const u8);
__init[91].control = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[91].source = ((b"VA DMIC6\0".as_ptr()) as *const u8);
__init[92].sink = ((b"VA DMIC MUX3\0".as_ptr()) as *const u8);
__init[92].control = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[92].source = ((b"VA DMIC7\0".as_ptr()) as *const u8);
__init[93].sink = ((b"VA DEC3 MUX\0".as_ptr()) as *const u8);
__init[93].control = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[93].source = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[94].sink = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[94].control = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[94].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[95].sink = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[95].control = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[95].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[96].sink = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[96].control = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[96].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[97].sink = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[97].control = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[97].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[98].sink = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[98].control = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[98].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[99].sink = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[99].control = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[99].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[100].sink = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[100].control = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[100].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[101].sink = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[101].control = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[101].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[102].sink = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[102].control = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[102].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[103].sink = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[103].control = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[103].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[104].sink = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[104].control = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[104].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[105].sink = ((b"VA SMIC MUX3\0".as_ptr()) as *const u8);
__init[105].control = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init[105].source = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[106].sink = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[106].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[106].source = ((b"VA_SWR_PWR\0".as_ptr()) as *const u8);
__init[107].sink = ((b"VA SWR_INPUT\0".as_ptr()) as *const u8);
__init[107].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[107].source = ((b"VA_SWR_CLK\0".as_ptr()) as *const u8);
__init } };
    pub static mut dec_mode_mux_text: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"ADC_DEFAULT\0".as_ptr()) as *const u8);
__init[1] = ((b"ADC_LOW_PWR\0".as_ptr()) as *const u8);
__init[2] = ((b"ADC_HIGH_PERF\0".as_ptr()) as *const u8);
__init } };
    pub static dec_mode_mux_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (dec_mode_mux_text))) as *const *const u8);
__init } };
    pub static mut __kforge_cl_12: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (13324 as i32);
__init.rreg = (13324 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_13: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (13452 as i32);
__init.rreg = (13452 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_14: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (13580 as i32);
__init.rreg = (13580 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_15: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (13708 as i32);
__init.rreg = (13708 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_16: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_17: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static lpass_cdc_va_macro_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 10]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 10]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"VA_DEC0 Volume\0".as_ptr()) as *const u8);
(*__p)[0].access = (((19 as i32)) as u32);
(*__p)[0].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_get_volsw);
(*__p)[0].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_12))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"VA_DEC1 Volume\0".as_ptr()) as *const u8);
(*__p)[1].access = (((19 as i32)) as u32);
(*__p)[1].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(snd_soc_get_volsw);
(*__p)[1].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_13))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"VA_DEC2 Volume\0".as_ptr()) as *const u8);
(*__p)[2].access = (((19 as i32)) as u32);
(*__p)[2].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(snd_soc_get_volsw);
(*__p)[2].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_14))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"VA_DEC3 Volume\0".as_ptr()) as *const u8);
(*__p)[3].access = (((19 as i32)) as u32);
(*__p)[3].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(snd_soc_get_volsw);
(*__p)[3].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_15))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"LPI Enable\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_volsw);
(*__p)[4].get = Some(lpass_cdc_va_macro_lpi_get);
(*__p)[4].put = Some(lpass_cdc_va_macro_lpi_put);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_16))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"VA_SWR_DMIC Enable\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_volsw);
(*__p)[5].get = Some(lpass_cdc_va_macro_swr_dmic_get);
(*__p)[5].put = Some(lpass_cdc_va_macro_swr_dmic_put);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_17))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"VA_DEC0 MODE\0".as_ptr()) as *const u8);
(*__p)[6].info = Some(snd_soc_info_enum_double);
(*__p)[6].get = Some(lpass_cdc_va_macro_dec_mode_get);
(*__p)[6].put = Some(lpass_cdc_va_macro_dec_mode_put);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (dec_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"VA_DEC1 MODE\0".as_ptr()) as *const u8);
(*__p)[7].info = Some(snd_soc_info_enum_double);
(*__p)[7].get = Some(lpass_cdc_va_macro_dec_mode_get);
(*__p)[7].put = Some(lpass_cdc_va_macro_dec_mode_put);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (dec_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[8].iface = (2 as i32);
(*__p)[8].name = ((b"VA_DEC2 MODE\0".as_ptr()) as *const u8);
(*__p)[8].info = Some(snd_soc_info_enum_double);
(*__p)[8].get = Some(lpass_cdc_va_macro_dec_mode_get);
(*__p)[8].put = Some(lpass_cdc_va_macro_dec_mode_put);
*((&raw mut (*__p)[8].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (dec_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[9].iface = (2 as i32);
(*__p)[9].name = ((b"VA_DEC3 MODE\0".as_ptr()) as *const u8);
(*__p)[9].info = Some(snd_soc_info_enum_double);
(*__p)[9].get = Some(lpass_cdc_va_macro_dec_mode_get);
(*__p)[9].put = Some(lpass_cdc_va_macro_dec_mode_put);
*((&raw mut (*__p)[9].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (dec_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_va_macro_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 108u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 97u8;
__init[0].compatible[8] = 115u8;
__init[0].compatible[9] = 115u8;
__init[0].compatible[10] = 45u8;
__init[0].compatible[11] = 99u8;
__init[0].compatible[12] = 100u8;
__init[0].compatible[13] = 99u8;
__init[0].compatible[14] = 45u8;
__init[0].compatible[15] = 118u8;
__init[0].compatible[16] = 97u8;
__init[0].compatible[17] = 45u8;
__init[0].compatible[18] = 109u8;
__init[0].compatible[19] = 97u8;
__init[0].compatible[20] = 99u8;
__init[0].compatible[21] = 114u8;
__init[0].compatible[22] = 111u8;
__init } };
    pub static lpass_cdc_dev_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(pm_runtime_force_suspend);
__init.resume = Some(pm_runtime_force_resume);
__init.freeze = Some(pm_runtime_force_suspend);
__init.thaw = Some(pm_runtime_force_resume);
__init.poweroff = Some(pm_runtime_force_suspend);
__init.restore = Some(pm_runtime_force_resume);
__init.runtime_suspend = Some(lpass_cdc_runtime_suspend);
__init.runtime_resume = Some(lpass_cdc_runtime_resume);
__init.runtime_idle = (Option::<unsafe extern "C" fn(*mut device) -> i32>::None);
__init } };
    pub static mut lpass_cdc_va_macro_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"lpass_cdc_va_macro\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.pm = (((&raw const (lpass_cdc_dev_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (lpass_cdc_va_macro_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(lpass_cdc_va_macro_probe);
__init.remove = Some(lpass_cdc_va_macro_remove);
__init } };
}
use __globals::digital_gain;
use __globals::va_tx_unmute_delay;
use __globals::__param_str_va_tx_unmute_delay;
use __globals::__param_va_tx_unmute_delay;
use __globals::lpass_cdc_va_macro_dai_ops;
use __globals::lpass_cdc_va_macro_dai;
use __globals::adc_mux_text;
use __globals::va_dec0_enum;
use __globals::va_dec0_mux;
use __globals::va_dec1_enum;
use __globals::va_dec1_mux;
use __globals::va_dec2_enum;
use __globals::va_dec2_mux;
use __globals::va_dec3_enum;
use __globals::va_dec3_mux;
use __globals::dmic_mux_text;
use __globals::va_dmic0_enum;
use __globals::va_dmic0_mux;
use __globals::va_dmic1_enum;
use __globals::va_dmic1_mux;
use __globals::va_dmic2_enum;
use __globals::va_dmic2_mux;
use __globals::va_dmic3_enum;
use __globals::va_dmic3_mux;
use __globals::smic_mux_text;
use __globals::va_smic0_enum;
use __globals::va_smic0_mux;
use __globals::va_smic1_enum;
use __globals::va_smic1_mux;
use __globals::va_smic2_enum;
use __globals::va_smic2_mux;
use __globals::va_smic3_enum;
use __globals::va_smic3_mux;
use __globals::__kforge_cl_0;
use __globals::__kforge_cl_1;
use __globals::__kforge_cl_2;
use __globals::__kforge_cl_3;
use __globals::va_aif1_cap_mixer;
use __globals::__kforge_cl_4;
use __globals::__kforge_cl_5;
use __globals::__kforge_cl_6;
use __globals::__kforge_cl_7;
use __globals::va_aif2_cap_mixer;
use __globals::__kforge_cl_8;
use __globals::__kforge_cl_9;
use __globals::__kforge_cl_10;
use __globals::__kforge_cl_11;
use __globals::va_aif3_cap_mixer;
use __globals::lpass_cdc_va_macro_dapm_widgets;
use __globals::va_audio_map;
use __globals::dec_mode_mux_text;
use __globals::dec_mode_mux_enum;
use __globals::__kforge_cl_12;
use __globals::__kforge_cl_13;
use __globals::__kforge_cl_14;
use __globals::__kforge_cl_15;
use __globals::__kforge_cl_16;
use __globals::__kforge_cl_17;
use __globals::lpass_cdc_va_macro_snd_controls;
use __globals::lpass_cdc_va_macro_dt_match;
use __globals::lpass_cdc_dev_pm_ops;
use __globals::lpass_cdc_va_macro_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, lpass_cdc_va_macro_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, lpass_cdc_va_macro_driver_exit");

// source line 191
unsafe extern "C" fn lpass_cdc_va_macro_wake_enable(mut va_priv: *mut lpass_cdc_va_macro_priv, mut wake_enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(va_priv)).wlock)) as *mut mutex));
    if wake_enable {
        if (({ let __lp = ((&raw mut (*(va_priv)).wlock_holders)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) == ((0 as i32))) {
            {  };
            pm_stay_awake((*(va_priv)).dev);
        }
    } else {
        if (({ let __lp = ((&raw mut (*(va_priv)).wlock_holders)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))) {
            {  };
            pm_relax((*(va_priv)).dev);
        }
        if (((*(va_priv)).wlock_holders) < ((0 as i32))) {
            (*(va_priv)).wlock_holders = (0 as i32);
        }
    }
    mutex_unlock((((&raw mut (*(va_priv)).wlock)) as *mut mutex));
    return ret;
}

// source line 214
unsafe extern "C" fn lpass_cdc_va_macro_get_data(mut component: *mut snd_soc_component, mut va_dev: *mut *mut device, mut va_priv: *mut *mut lpass_cdc_va_macro_priv, mut func_name: *const u8) -> bool {
    (*(va_dev)) = lpass_cdc_get_device_ptr((*(component)).dev, (((3 as i32)) as u16));
    if (!(!((*(va_dev))).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_get_data\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: null device for macro!\n\0".as_ptr()) as *const u8), func_name);
 };
            }
        }
        return ((0 as i32)) != 0;
    }
    (*(va_priv)) = ((dev_get_drvdata((((*(va_dev))) as *const device))) as *mut lpass_cdc_va_macro_priv);
    if (((!(!((*(va_priv))).is_null()))) || ((!(!((*((*(va_priv)))).component).is_null())))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_get_data\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: priv is null for macro!\n\0".as_ptr()) as *const u8), func_name);
 };
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 234
unsafe extern "C" fn lpass_cdc_va_macro_clk_div_get(mut component: *mut snd_soc_component, mut mic_pair: u32) -> i32 {
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_clk_div_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((mic_pair) >= ((((4 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(va_priv)).clk_div_switch) as i32)) != 0) && ((((((*((((&raw mut (*(va_priv)).dmic_clk_div)) as *mut u16)).wrapping_offset((mic_pair) as isize))) as i32)) == ((5 as i32))))) {
        return (((*((((&raw mut (*(va_priv)).dmic_override_clk_div)) as *mut u16)).wrapping_offset((mic_pair) as isize))) as i32);
    }
    return (((*((((&raw mut (*(va_priv)).dmic_clk_div)) as *mut u16)).wrapping_offset((mic_pair) as isize))) as i32);
}

// source line 252
unsafe extern "C" fn lpass_cdc_va_macro_mclk_enable(mut va_priv: *mut lpass_cdc_va_macro_priv, mut mclk_enable: bool, mut dapm: bool) -> i32 {
    let mut regmap: *mut regmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap);
    let mut ret: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_exit: {
        regmap = dev_get_regmap((*((*(va_priv)).dev)).parent, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
        ret = (0 as i32);
        if ((regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: regmap is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {  };
        mutex_lock((((&raw mut (*(va_priv)).mclk_lock)) as *mut mutex));
        if mclk_enable {
            ret = lpass_cdc_va_macro_core_vote(((va_priv) as *mut core::ffi::c_void), ((1 as i32)) != 0);
            if ((ret) < ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: va request core vote failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                    }
                }
                break '__lbl_exit;
            }
            ret = lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (((*(va_priv)).default_clk_id) as i32), (((*(va_priv)).clk_id) as i32), ((1 as i32)) != 0);
            lpass_cdc_va_macro_core_vote(((va_priv) as *mut core::ffi::c_void), ((0 as i32)) != 0);
            if ((ret) < ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: va request clock en failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                    }
                }
                break '__lbl_exit;
            }
            lpass_cdc_clk_rsc_fs_gen_request((*(va_priv)).dev, ((1 as i32)) != 0);
            if (((((*(va_priv)).va_mclk_users) as i32)) == ((0 as i32))) {
                regcache_mark_dirty(regmap);
                regcache_sync_region(regmap, (((12288 as i32)) as u32), (((13736 as i32)) as u32));
            }
            { let __lp = ((&raw mut (*(va_priv)).va_mclk_users)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if (((((*(va_priv)).va_mclk_users) as i32)) <= ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: clock already disabled\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                    }
                }
                (*(va_priv)).va_mclk_users = (0 as u16);
                break '__lbl_exit;
            }
            { let __lp = ((&raw mut (*(va_priv)).va_mclk_users)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            lpass_cdc_clk_rsc_fs_gen_request((*(va_priv)).dev, ((0 as i32)) != 0);
            ret = lpass_cdc_va_macro_core_vote(((va_priv) as *mut core::ffi::c_void), ((1 as i32)) != 0);
            if ((ret) < ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: va request core vote failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                    }
                }
            }
            lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (((*(va_priv)).default_clk_id) as i32), (((*(va_priv)).clk_id) as i32), ((0 as i32)) != 0);
            if (!((ret) != 0)) {
                lpass_cdc_va_macro_core_vote(((va_priv) as *mut core::ffi::c_void), ((0 as i32)) != 0);
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(va_priv)).mclk_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 324
unsafe extern "C" fn lpass_cdc_va_macro_event_handler(mut component: *mut snd_soc_component, mut event: u16, mut data: u32) -> i32 {
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut retry_cnt: i32 = (500 as i32);
    let mut ret: i32 = (0 as i32);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_event_handler\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((((event) as i32)) as i128) {
        6 => '__kf_sw_1: {
            '__kf_loop_2: while (((((((*(va_priv)).va_mclk_users) as i32)) != ((0 as i32)))) && (((retry_cnt) != ((0 as i32))))) {
                {  };
                msleep((((20 as i32)) as u32));
                { let __old = retry_cnt; let __nv = (__old).wrapping_sub(1); retry_cnt = __nv; __old };
            }
            if ((retry_cnt) == ((0 as i32))) {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_event_handler\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((va_dev) as *const device), ((b"%s: va_mclk_users non-zero, SSR fail!!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_event_handler\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            (*(va_priv)).pre_dev_up = ((1 as i32)) != 0;
            ret = lpass_cdc_va_macro_core_vote(((va_priv) as *mut core::ffi::c_void), ((1 as i32)) != 0);
            if ((ret) < ((0 as i32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_event_handler\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: va request core vote failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_event_handler\0".as_ptr()) as *const u8));
 };
                    }
                }
                break '__kf_sw_1;
            }
            ret = lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (((*(va_priv)).default_clk_id) as i32), (((*(va_priv)).clk_id) as i32), ((1 as i32)) != 0);
            if ((ret) < ((0 as i32))) {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_event_handler\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s, failed to enable clk, ret:%d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_event_handler\0".as_ptr()) as *const u8), ret);
 };
                }
            } else {
                lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (((*(va_priv)).default_clk_id) as i32), (((*(va_priv)).clk_id) as i32), ((0 as i32)) != 0);
            }
            lpass_cdc_va_macro_core_vote(((va_priv) as *mut core::ffi::c_void), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(va_priv)).reset_swr = ((1 as i32)) != 0;
            (*(va_priv)).dev_up = ((1 as i32)) != 0;
            if !((*(va_priv)).swr_ctrl_data).is_null() {
                swrm_wcd_notify(((*((*(va_priv)).swr_ctrl_data).wrapping_offset(((0 as i32)) as isize))).va_swr_pdev, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            lpass_cdc_rsc_clk_reset(va_dev, (3 as i32));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(va_priv)).pre_dev_up = ((0 as i32)) != 0;
            (*(va_priv)).dev_up = ((0 as i32)) != 0;
            if !((*(va_priv)).swr_ctrl_data).is_null() {
                swrm_wcd_notify(((*((*(va_priv)).swr_ctrl_data).wrapping_offset(((0 as i32)) as isize))).va_swr_pdev, (((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            if (((!(pm_runtime_enabled(va_dev)))) || ((!(pm_runtime_suspended(va_dev))))) {
                ret = lpass_cdc_runtime_suspend(va_dev);
                if (!((ret) != 0)) {
                    pm_runtime_disable(va_dev);
                    pm_runtime_set_suspended(va_dev);
                    pm_runtime_enable(va_dev);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 416
unsafe extern "C" fn lpass_cdc_va_macro_mclk_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut ret: i32 = (0 as i32);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_mclk_event\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            ret = lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (((*(va_priv)).default_clk_id) as i32), (0 as i32), ((1 as i32)) != 0);
            if (!((ret) != 0)) {
                { let __lp = ((&raw mut (*(va_priv)).dapm_tx_clk_status)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            if (!((*(va_priv)).use_lpi_mixer_control)) {
                ret = lpass_cdc_va_macro_mclk_enable(va_priv, ((1 as i32)) != 0, ((1 as i32)) != 0);
            } else {
                if (*(va_priv)).lpi_enable {
                    ret = lpass_cdc_va_macro_mclk_enable(va_priv, ((1 as i32)) != 0, ((1 as i32)) != 0);
                } else {
                    ret = lpass_cdc_tx_mclk_enable(component, ((1 as i32)) != 0);
                }
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (!((*(va_priv)).use_lpi_mixer_control)) {
                lpass_cdc_va_macro_mclk_enable(va_priv, ((0 as i32)) != 0, ((1 as i32)) != 0);
            } else {
                if (*(va_priv)).lpi_enable {
                    lpass_cdc_va_macro_mclk_enable(va_priv, ((0 as i32)) != 0, ((1 as i32)) != 0);
                } else {
                    lpass_cdc_tx_mclk_enable(component, ((0 as i32)) != 0);
                }
            }
            if (((*(va_priv)).dapm_tx_clk_status) > ((0 as i32))) {
                lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (((*(va_priv)).default_clk_id) as i32), (0 as i32), ((0 as i32)) != 0);
                { let __lp = ((&raw mut (*(va_priv)).dapm_tx_clk_status)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_mclk_event\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: invalid DAPM event %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_mclk_event\0".as_ptr()) as *const u8), event);
 };
                }
            }
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 474
unsafe extern "C" fn lpass_cdc_va_macro_tx_va_mclk_enable(mut va_priv: *mut lpass_cdc_va_macro_priv, mut regmap: *mut regmap, mut clk_type: i32, mut enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut clk_tx_ret: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_done: {
        ret = (0 as i32);
        clk_tx_ret = (0 as i32);
        {  };
        if enable {
            if (((*(va_priv)).swr_clk_users) == ((0 as i32))) {
                msm_cdc_pinctrl_select_active_state((*(va_priv)).va_swr_gpio_p);
                msm_cdc_pinctrl_set_wakeup_capable((*(va_priv)).va_swr_gpio_p, ((0 as i32)) != 0);
            }
            clk_tx_ret = lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (0 as i32), (0 as i32), ((1 as i32)) != 0);
            ret = lpass_cdc_va_macro_mclk_enable(va_priv, ((1 as i32)) != 0, ((1 as i32)) != 0);
            if ((ret) < ((0 as i32))) {
                if (((*(va_priv)).swr_clk_users) == ((0 as i32))) {
                    msm_cdc_pinctrl_select_sleep_state((*(va_priv)).va_swr_gpio_p);
                }
                {
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_tx_va_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: request clock enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_tx_va_mclk_enable\0".as_ptr()) as *const u8));
 };
                    }
                }
                break '__lbl_done;
            }
            if (((*(va_priv)).swr_clk_users) == ((0 as i32))) {
                {  };
                if (*(va_priv)).reset_swr {
                    regmap_update_bits(regmap, (((12296 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                }
                regmap_update_bits(regmap, (((12296 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                if (*(va_priv)).reset_swr {
                    regmap_update_bits(regmap, (((12296 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                }
                (*(va_priv)).reset_swr = ((0 as i32)) != 0;
            }
            if (!((clk_tx_ret) != 0)) {
                ret = lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (0 as i32), (0 as i32), ((0 as i32)) != 0);
            }
            { let __lp = ((&raw mut (*(va_priv)).swr_clk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if (((*(va_priv)).swr_clk_users) <= ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_tx_va_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"va swrm clock users already 0\n\0".as_ptr()) as *const u8));
 };
                    }
                }
                (*(va_priv)).swr_clk_users = (0 as i32);
                return (0 as i32);
            }
            clk_tx_ret = lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (0 as i32), (0 as i32), ((1 as i32)) != 0);
            { let __lp = ((&raw mut (*(va_priv)).swr_clk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((*(va_priv)).swr_clk_users) == ((0 as i32))) {
                regmap_update_bits(regmap, (((12296 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            }
            lpass_cdc_va_macro_mclk_enable(va_priv, ((0 as i32)) != 0, ((1 as i32)) != 0);
            if (!((clk_tx_ret) != 0)) {
                ret = lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (0 as i32), (0 as i32), ((0 as i32)) != 0);
            }
            if (((*(va_priv)).swr_clk_users) == ((0 as i32))) {
                msm_cdc_pinctrl_select_sleep_state((*(va_priv)).va_swr_gpio_p);
                msm_cdc_pinctrl_set_wakeup_capable((*(va_priv)).va_swr_gpio_p, ((1 as i32)) != 0);
            }
        }
        return (0 as i32);
    } // label: done
    if (!((clk_tx_ret) != 0)) {
        lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (0 as i32), (0 as i32), ((0 as i32)) != 0);
    }
    return ret;
    0 as i32
}

// source line 569
unsafe extern "C" fn lpass_cdc_va_macro_core_vote(mut handle: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = ((handle) as *mut lpass_cdc_va_macro_priv);
    if ((va_priv) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_core_vote\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: va priv data is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_core_vote\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((*(va_priv)).pre_dev_up))) && ((((enable) as i32)) != 0)) {
        { {
}
_printk(((b"\x013%s: adsp is not up\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_core_vote\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if enable {
        pm_runtime_get_sync((*(va_priv)).dev);
        if lpass_cdc_check_core_votes((*(va_priv)).dev) {
            rc = (0 as i32);
        } else {
            rc = ((522 as i32)).wrapping_neg();
        }
    } else {
        pm_runtime_put_autosuspend((*(va_priv)).dev);
        pm_runtime_mark_last_busy((*(va_priv)).dev);
    }
    return rc;
}

// source line 598
unsafe extern "C" fn lpass_cdc_va_macro_swrm_clock(mut handle: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut va_priv: *mut lpass_cdc_va_macro_priv = ((handle) as *mut lpass_cdc_va_macro_priv);
    let mut regmap: *mut regmap = dev_get_regmap((*((*(va_priv)).dev)).parent, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    let mut ret: i32 = (0 as i32);
    if ((regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: regmap is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_swrm_clock\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(va_priv)).swr_clk_lock)) as *mut mutex));
    {  };
    if enable {
        pm_runtime_get_sync((*(va_priv)).dev);
        ret = lpass_cdc_va_macro_tx_va_mclk_enable(va_priv, regmap, (1 as i32), enable);
        if (ret) != 0 {
            {  };
        }
        pm_runtime_mark_last_busy((*(va_priv)).dev);
        pm_runtime_put_autosuspend((*(va_priv)).dev);
    } else {
        ret = lpass_cdc_va_macro_tx_va_mclk_enable(va_priv, regmap, (1 as i32), enable);
        if (ret) != 0 {
            {  };
        }
    }
    mutex_unlock((((&raw mut (*(va_priv)).swr_clk_lock)) as *mut mutex));
    return ret;
}

// source line 636
unsafe extern "C" fn is_msm_dmic_enabled(mut component: *mut snd_soc_component, mut decimator: i32) -> bool {
    let mut adc_mux_reg: u16 = (0 as u16);
    let mut ret: bool = ((0 as i32)) != 0;
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"is_msm_dmic_enabled\0".as_ptr()) as *const u8)))) {
        return ret;
    }
    adc_mux_reg = (((((12548 as i32)).wrapping_add((((8 as i32)).wrapping_mul(decimator))))) as u16);
    if ((((snd_soc_component_read(component, ((adc_mux_reg) as u32))) & ((((3 as i32)) as u32)))) == ((0 as u32))) {
        return ((1 as i32)) != 0;
    }
    return ret;
}

// source line 659
unsafe extern "C" fn is_amic_enabled(mut component: *mut snd_soc_component, mut decimator: i32) -> bool {
    let mut adc_mux_reg: u16 = (0 as u16);
    let mut ret: bool = ((0 as i32)) != 0;
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"is_amic_enabled\0".as_ptr()) as *const u8)))) {
        return ret;
    }
    adc_mux_reg = (((((12548 as i32)).wrapping_add((((8 as i32)).wrapping_mul(decimator))))) as u16);
    if (((snd_soc_component_read(component, ((adc_mux_reg) as u32))) & ((((1 as i32)) as u32)))) != 0 {
        if (!((*(va_priv)).swr_dmic_enable)) {
            return ((1 as i32)) != 0;
        }
    }
    return ret;
}

// source line 680
unsafe extern "C" fn lpass_cdc_va_macro_tx_hpf_corner_freq_callback(mut work: *mut work_struct) {
    let mut hpf_delayed_work: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut hpf_work: *mut hpf_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hpf_work);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut dec_cfg_reg: u16 = 0 as u16;
    let mut hpf_gate_reg: u16 = 0 as u16;
    let mut hpf_cut_off_freq: u8 = 0 as u8;
    let mut adc_reg: u16 = (0 as u16);
    let mut adc_n: u16 = (0 as u16);
    hpf_delayed_work = to_delayed_work(work);
    hpf_work = { {
}
(((((((hpf_delayed_work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hpf_work) };
    va_priv = (*(hpf_work)).va_priv;
    component = (*(va_priv)).component;
    hpf_cut_off_freq = (*(hpf_work)).hpf_cut_off_freq;
    dec_cfg_reg = (((((13316 as i32)).wrapping_add((((128 as i32)).wrapping_mul((((*(hpf_work)).decimator) as i32)))))) as u16);
    hpf_gate_reg = (((((13336 as i32)).wrapping_add((((128 as i32)).wrapping_mul((((*(hpf_work)).decimator) as i32)))))) as u16);
    {  };
    if is_amic_enabled(component, (((*(hpf_work)).decimator) as i32)) {
        adc_reg = (((((12544 as i32)).wrapping_add((((8 as i32)).wrapping_mul((((*(hpf_work)).decimator) as i32)))))) as u16);
        adc_n = ((((snd_soc_component_read(component, ((adc_reg) as u32))) & ((((15 as i32)) as u32)))) as u16);
        lpass_cdc_clear_amic_tx_hold((*(component)).dev, adc_n);
        snd_soc_component_update_bits(component, ((dec_cfg_reg) as u32), (((96 as i32)) as u32), ((((((hpf_cut_off_freq) as i32)) << (((5 as i32)) as u32))) as u32));
        snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((3 as i32)) as u32), (((2 as i32)) as u32));
        match (((*((((&raw mut (*(va_priv)).pcm_rate)) as *mut i32)).wrapping_offset(((*(hpf_work)).decimator) as isize))) as i128) {
            0 => '__kf_sw_1: {
                usleep_range((((125 as i32)) as u64), (((130 as i32)) as u64));
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                usleep_range((((62 as i32)) as u64), (((65 as i32)) as u64));
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                usleep_range((((31 as i32)) as u64), (((32 as i32)) as u64));
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                usleep_range((((20 as i32)) as u64), (((21 as i32)) as u64));
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                usleep_range((((10 as i32)) as u64), (((11 as i32)) as u64));
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                usleep_range((((5 as i32)) as u64), (((6 as i32)) as u64));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                usleep_range((((125 as i32)) as u64), (((130 as i32)) as u64));
            },
        }
        snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((3 as i32)) as u32), (((1 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, ((dec_cfg_reg) as u32), (((96 as i32)) as u32), ((((((hpf_cut_off_freq) as i32)) << (((5 as i32)) as u32))) as u32));
        snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
        usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
        snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((2 as i32)) as u32), (0 as u32));
    }
    lpass_cdc_va_macro_wake_enable(va_priv, ((0 as i32)) != 0);
}

// source line 757
unsafe extern "C" fn mute_stream_dec_unmute(mut work: *mut work_struct) {
    let mut unmute_delayed_work: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut va_dec_unmute_work: *mut va_dec_unmute_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut va_dec_unmute_work);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut dai_id: i32 = (0 as i32);
    let mut va_mute_ctl_reg: u16 = (0 as u16);
    let mut decimator: u32 = (0 as u32);
    unmute_delayed_work = to_delayed_work(work);
    va_dec_unmute_work = { {
}
(((((((unmute_delayed_work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut va_dec_unmute_work) };
    va_priv = (*(va_dec_unmute_work)).va_priv;
    component = (*(va_priv)).component;
    dai_id = (*(va_dec_unmute_work)).dai_id;
    {
        decimator = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = decimator; let __nv = (__old).wrapping_add(1); decimator = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((((((((&raw mut (*(va_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64), (((4 as i32)) as u64), ((decimator) as u64))) as u32); decimator = __v; __v }; ((decimator) < ((((4 as i32)) as u32))) }) { break '__kf_loop_1; }
            va_mute_ctl_reg = (((((((13312 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
            snd_soc_component_update_bits(component, ((va_mute_ctl_reg) as u32), (((16 as i32)) as u32), (0 as u32));
        }
    }
}

// source line 781
unsafe extern "C" fn lpass_cdc_va_macro_mute_update_callback(mut work: *mut work_struct) {
    let mut va_mute_dwork: *mut va_mute_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut va_mute_work);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut delayed_work: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut tx_vol_ctl_reg: u16 = 0 as u16;
    let mut decimator: u16 = 0 as u16;
    delayed_work = to_delayed_work(work);
    va_mute_dwork = { {
}
(((((((delayed_work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut va_mute_work) };
    va_priv = (*(va_mute_dwork)).va_priv;
    component = (*(va_priv)).component;
    decimator = (((*(va_mute_dwork)).decimator) as u16);
    tx_vol_ctl_reg = (((((13312 as i32)).wrapping_add((((128 as i32)).wrapping_mul(((decimator) as i32)))))) as u16);
    snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((16 as i32)) as u32), (0 as u32));
    {  };
    lpass_cdc_va_macro_wake_enable(va_priv, ((0 as i32)) != 0);
}

// source line 804
unsafe extern "C" fn lpass_cdc_va_macro_put_dec_enum(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut e: *mut soc_enum = (((*(kcontrol)).private_value) as *mut soc_enum);
    let mut val: u32 = 0 as u32;
    let mut mic_sel_reg: u16 = 0 as u16;
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_put_dec_enum\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    val = (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if ((val) > ((((*(e)).items).wrapping_sub((((1 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    match (((*(e)).reg) as i128) {
        12544 => '__kf_sw_1: {
            mic_sel_reg = (((13316 as i32)) as u16);
            break '__kf_sw_1;
        },
        12552 => '__kf_sw_1: {
            mic_sel_reg = (((13444 as i32)) as u16);
            break '__kf_sw_1;
        },
        12560 => '__kf_sw_1: {
            mic_sel_reg = (((13572 as i32)) as u16);
            break '__kf_sw_1;
        },
        12568 => '__kf_sw_1: {
            mic_sel_reg = (((13700 as i32)) as u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_put_dec_enum\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: e->reg: 0x%x not expected\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_put_dec_enum\0".as_ptr()) as *const u8), (*(e)).reg);
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    if !(strnstr((*(widget)).name, ((b"SMIC\0".as_ptr()) as *const u8), strlen((*(widget)).name))).is_null() {
        if ((val) != ((0 as u32))) {
            if (!((*(va_priv)).swr_dmic_enable)) {
                snd_soc_component_update_bits(component, ((mic_sel_reg) as u32), (((128 as i32)) as u32), (0 as u32));
            } else {
                snd_soc_component_update_bits(component, ((mic_sel_reg) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
                snd_soc_component_update_bits(component, (((12436 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            }
        }
    } else {
        if ((val) != ((0 as u32))) {
            snd_soc_component_update_bits(component, ((mic_sel_reg) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
        }
    }
    return snd_soc_dapm_put_enum_double(kcontrol, ucontrol);
}

// source line 871
unsafe extern "C" fn lpass_cdc_va_macro_lpi_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_lpi_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(va_priv)).lpi_enable) as i64);
    return (0 as i32);
}

// source line 888
unsafe extern "C" fn lpass_cdc_va_macro_lpi_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_lpi_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(va_priv)).lpi_enable = ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0;
    return (0 as i32);
}

// source line 905
unsafe extern "C" fn lpass_cdc_va_macro_swr_dmic_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_swr_dmic_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(va_priv)).swr_dmic_enable) as i64);
    return (0 as i32);
}

// source line 922
unsafe extern "C" fn lpass_cdc_va_macro_swr_dmic_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_swr_dmic_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(va_priv)).swr_dmic_enable = ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0;
    return (0 as i32);
}

// source line 940
unsafe extern "C" fn lpass_cdc_va_macro_tx_mixer_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut mixer: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    let mut dai_id: u32 = (((*(widget)).shift) as u32);
    let mut dec_id: u32 = (*(mixer)).shift;
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_tx_mixer_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((generic_test_bit(((dec_id) as u64), (((((((((&raw mut (*(va_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32)) != 0 {
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as i64);
    } else {
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (0 as i64);
    }
    return (0 as i32);
}

// source line 965
unsafe extern "C" fn lpass_cdc_va_macro_tx_mixer_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut update: *mut snd_soc_dapm_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_update);
    let mut mixer: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    let mut dai_id: u32 = (((*(widget)).shift) as u32);
    let mut dec_id: u32 = (*(mixer)).shift;
    let mut enable: u32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_tx_mixer_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (enable) != 0 {
        if (((generic_test_bit(((dec_id) as u64), (((((((((&raw mut (*(va_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32)) != 0 {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_tx_mixer_put\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: channel is already enabled, dec_id = %d, dai_id = %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_tx_mixer_put\0".as_ptr()) as *const u8), dec_id, dai_id);
 };
                }
            }
        } else {
            set_bit(((dec_id) as i64), (((((((((&raw mut (*(va_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *mut u64));
            { let __lp = ((((((&raw mut (*(va_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } else {
        if (!((((generic_test_bit(((dec_id) as u64), (((((((((&raw mut (*(va_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32)) != 0)) {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_tx_mixer_put\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: channel is already disabled, dec_id = %d, dai_id = %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_tx_mixer_put\0".as_ptr()) as *const u8), dec_id, dai_id);
 };
                }
            }
        } else {
            { let __lp = ((((((&raw mut (*(va_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            clear_bit(((dec_id) as i64), (((((((((&raw mut (*(va_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *mut u64));
        }
    }
    snd_soc_dapm_mixer_update_power((*(widget)).dapm, kcontrol, ((enable) as i32), update);
    return (0 as i32);
}

// source line 1008
unsafe extern "C" fn lpass_cdc_va_macro_enable_dmic(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32, mut adc_mux0_cfg: u16) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut dmic: u32 = (0 as u32);
    dmic = ((((snd_soc_component_read(component, ((adc_mux0_cfg) as u32))) >> (((4 as i32)) as u32))).wrapping_sub((((1 as i32)) as u32)));
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            lpass_cdc_dmic_clk_enable(component, dmic, (((1 as i32)) as u32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            lpass_cdc_dmic_clk_enable(component, dmic, (((1 as i32)) as u32), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1032
unsafe extern "C" fn lpass_cdc_va_macro_enable_dec(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut decimator: u32 = 0 as u32;
    let mut tx_vol_ctl_reg: u16 = 0 as u16;
    let mut dec_cfg_reg: u16 = 0 as u16;
    let mut hpf_gate_reg: u16 = 0 as u16;
    let mut tx_gain_ctl_reg: u16 = 0 as u16;
    let mut hpf_cut_off_freq: u8 = 0 as u8;
    let mut adc_mux_reg: u16 = (0 as u16);
    let mut adc_mux0_reg: u16 = (0 as u16);
    let mut tx_fs_reg: u16 = (0 as u16);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut hpf_delay: i32 = (300 as i32);
    let mut unmute_delay: i32 = (40 as i32);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_enable_dec\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    decimator = (((*(w)).shift) as u32);
    {  };
    tx_vol_ctl_reg = (((((((13312 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    hpf_gate_reg = (((((((13336 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    dec_cfg_reg = (((((((13316 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    tx_gain_ctl_reg = (((((((13324 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    adc_mux_reg = (((((((12548 as i32)) as u32)).wrapping_add((((((8 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    adc_mux0_reg = (((((((12544 as i32)) as u32)).wrapping_add((((((8 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    tx_fs_reg = (((((((13312 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    (*((((&raw mut (*(va_priv)).pcm_rate)) as *mut i32)).wrapping_offset((decimator) as isize)) = ((((snd_soc_component_read(component, ((tx_fs_reg) as u32))) & ((((15 as i32)) as u32)))) as i32);
    if is_msm_dmic_enabled(component, ((decimator) as i32)) {
        lpass_cdc_va_macro_enable_dmic(w, kcontrol, event, adc_mux0_reg);
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, ((dec_cfg_reg) as u32), (((6 as i32)) as u32), (((((*((((&raw mut (*(va_priv)).dec_mode)) as *mut i32)).wrapping_offset((decimator) as isize))) << (((1 as i32)) as u32))) as u32));
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            if (!(is_amic_enabled(component, ((decimator) as i32)))) {
                snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((1 as i32)) as u32), (0 as u32));
                usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
            }
            hpf_cut_off_freq = ((((((snd_soc_component_read(component, ((dec_cfg_reg) as u32))) & ((((96 as i32)) as u32)))) >> (((5 as i32)) as u32))) as u8);
            ((*((((&raw mut (*(va_priv)).va_hpf_work)) as *mut hpf_work)).wrapping_offset((decimator) as isize))).hpf_cut_off_freq = hpf_cut_off_freq;
            if ((((hpf_cut_off_freq) as i32)) != ((2 as i32))) {
                snd_soc_component_update_bits(component, ((dec_cfg_reg) as u32), (((96 as i32)) as u32), (((64 as i32)) as u32));
            }
            if is_amic_enabled(component, ((decimator) as i32)) {
                hpf_delay = (300 as i32);
                unmute_delay = (100 as i32);
                if ((va_tx_unmute_delay) < (unmute_delay)) {
                    va_tx_unmute_delay = unmute_delay;
                }
            }
            snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((3 as i32)) as u32), (((2 as i32)) as u32));
            if (!(is_amic_enabled(component, ((decimator) as i32)))) {
                snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((3 as i32)) as u32), (0 as u32));
            }
            usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
            snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((3 as i32)) as u32), (((1 as i32)) as u32));
            usleep_range((((6000 as i32)) as u64), (((6010 as i32)) as u64));
            if (!((*(va_priv)).swr_dmic_enable)) {
                lpass_cdc_va_macro_wake_enable(va_priv, ((1 as i32)) != 0);
                queue_delayed_work(system_freezable_wq, (((&raw mut ((*((((&raw mut (*(va_priv)).va_mute_dwork)) as *mut va_mute_work)).wrapping_offset((decimator) as isize))).dwork)) as *mut delayed_work), msecs_to_jiffies(((va_tx_unmute_delay) as u32)));
            }
            if ((((((*((((&raw mut (*(va_priv)).va_hpf_work)) as *mut hpf_work)).wrapping_offset((decimator) as isize))).hpf_cut_off_freq) as i32)) != ((2 as i32))) {
                lpass_cdc_va_macro_wake_enable(va_priv, ((1 as i32)) != 0);
                queue_delayed_work(system_freezable_wq, (((&raw mut ((*((((&raw mut (*(va_priv)).va_hpf_work)) as *mut hpf_work)).wrapping_offset((decimator) as isize))).dwork)) as *mut delayed_work), msecs_to_jiffies(((hpf_delay) as u32)));
            }
            snd_soc_component_write(component, ((tx_gain_ctl_reg) as u32), snd_soc_component_read(component, ((tx_gain_ctl_reg) as u32)));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            hpf_cut_off_freq = ((*((((&raw mut (*(va_priv)).va_hpf_work)) as *mut hpf_work)).wrapping_offset((decimator) as isize))).hpf_cut_off_freq;
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            if cancel_delayed_work_sync((((&raw mut ((*((((&raw mut (*(va_priv)).va_hpf_work)) as *mut hpf_work)).wrapping_offset((decimator) as isize))).dwork)) as *mut delayed_work)) {
                if ((((hpf_cut_off_freq) as i32)) != ((2 as i32))) {
                    snd_soc_component_update_bits(component, ((dec_cfg_reg) as u32), (((96 as i32)) as u32), ((((((hpf_cut_off_freq) as i32)) << (((5 as i32)) as u32))) as u32));
                    if is_amic_enabled(component, ((decimator) as i32)) {
                        snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((3 as i32)) as u32), (((2 as i32)) as u32));
                    } else {
                        snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((3 as i32)) as u32), (((3 as i32)) as u32));
                    }
                    usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                    snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((3 as i32)) as u32), (((1 as i32)) as u32));
                }
            }
            lpass_cdc_va_macro_wake_enable(va_priv, ((0 as i32)) != 0);
            if (!((*(va_priv)).swr_dmic_enable)) {
                cancel_delayed_work_sync((((&raw mut ((*((((&raw mut (*(va_priv)).va_mute_dwork)) as *mut va_mute_work)).wrapping_offset((decimator) as isize))).dwork)) as *mut delayed_work));
                lpass_cdc_va_macro_wake_enable(va_priv, ((0 as i32)) != 0);
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((32 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((64 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((16 as i32)) as u32), (0 as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1201
unsafe extern "C" fn lpass_cdc_va_macro_enable_tx(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut ret: i32 = (0 as i32);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_enable_tx\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    match ((event) as i128) {
        2 => '__kf_sw_1: {
            if (((*(va_priv)).dapm_tx_clk_status) > ((0 as i32))) {
                ret = lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (((*(va_priv)).default_clk_id) as i32), (0 as i32), ((0 as i32)) != 0);
                { let __lp = ((&raw mut (*(va_priv)).dapm_tx_clk_status)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = lpass_cdc_clk_rsc_request_clock((*(va_priv)).dev, (((*(va_priv)).default_clk_id) as i32), (0 as i32), ((1 as i32)) != 0);
            if (!((ret) != 0)) {
                { let __lp = ((&raw mut (*(va_priv)).dapm_tx_clk_status)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_enable_tx\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: invalid DAPM event %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_enable_tx\0".as_ptr()) as *const u8), event);
 };
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1244
unsafe extern "C" fn lpass_cdc_va_macro_enable_micbias(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut ret: i32 = (0 as i32);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_enable_micbias\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(va_priv)).micb_supply).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_enable_micbias\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((va_dev) as *const device), ((b"%s:regulator not provided in dtsi\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_enable_micbias\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if (({ let __lp = ((&raw mut (*(va_priv)).micb_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) > ((0 as i32))) {
                return (0 as i32);
            }
            ret = regulator_set_voltage((*(va_priv)).micb_supply, (((*(va_priv)).micb_voltage) as i32), (((*(va_priv)).micb_voltage) as i32));
            if (ret) != 0 {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_enable_micbias\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((va_dev) as *const device), ((b"%s: Setting voltage failed, err = %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_enable_micbias\0".as_ptr()) as *const u8), ret);
 };
                    }
                }
                return ret;
            }
            ret = regulator_set_load((*(va_priv)).micb_supply, (((*(va_priv)).micb_current) as i32));
            if (ret) != 0 {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_enable_micbias\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((va_dev) as *const device), ((b"%s: Setting current failed, err = %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_enable_micbias\0".as_ptr()) as *const u8), ret);
 };
                    }
                }
                return ret;
            }
            ret = regulator_enable((*(va_priv)).micb_supply);
            if (ret) != 0 {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_enable_micbias\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((va_dev) as *const device), ((b"%s: regulator enable failed, err = %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_enable_micbias\0".as_ptr()) as *const u8), ret);
 };
                    }
                }
                return ret;
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (({ let __lp = ((&raw mut (*(va_priv)).micb_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) > ((0 as i32))) {
                return (0 as i32);
            }
            if (((*(va_priv)).micb_users) < ((0 as i32))) {
                (*(va_priv)).micb_users = (0 as i32);
                {  };
                return (0 as i32);
            }
            ret = regulator_disable((*(va_priv)).micb_supply);
            if (ret) != 0 {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_enable_micbias\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((va_dev) as *const device), ((b"%s: regulator disable failed, err = %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_enable_micbias\0".as_ptr()) as *const u8), ret);
 };
                    }
                }
                return ret;
            }
            regulator_set_voltage((*(va_priv)).micb_supply, (0 as i32), (((*(va_priv)).micb_voltage) as i32));
            regulator_set_load((*(va_priv)).micb_supply, (0 as i32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1311
#[inline(always)]
unsafe extern "C" fn lpass_cdc_va_macro_path_get(mut wname: *const u8, mut path_num: *mut u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut widget_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut w_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut path_num_char: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut path_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_err: {
        ret = (0 as i32);
        widget_name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        w_name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        path_num_char = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        path_name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        widget_name = kstrndup(wname, (((10 as i32)) as u64), (3264 as u32));
        if (!(!(widget_name).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        w_name = widget_name;
        path_name = strsep((((&raw mut (widget_name))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(path_name).is_null())) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_path_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid widget name = %s\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_path_get\0".as_ptr()) as *const u8), widget_name) };
}
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        path_num_char = strpbrk(((path_name) as *const u8), ((b"01234567\0".as_ptr()) as *const u8));
        if (!(!(path_num_char).is_null())) {
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_path_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: va path index not found\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_path_get\0".as_ptr()) as *const u8)) };
}
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        ret = kstrtouint(((path_num_char) as *const u8), (((10 as i32)) as u32), path_num);
        if ((ret) < ((0 as i32))) {
            { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_path_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid tx path = %s\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_path_get\0".as_ptr()) as *const u8), w_name) };
}
 };
        }
    } // label: err
    kfree(((w_name) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1350
unsafe extern "C" fn lpass_cdc_va_macro_dec_mode_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut r#priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ret: i32 = (0 as i32);
    let mut path: i32 = (0 as i32);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (r#priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_dec_mode_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = lpass_cdc_va_macro_path_get((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((((&raw mut (path))) as *mut i32)) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(r#priv)).dec_mode)) as *mut i32)).wrapping_offset((path) as isize))) as i64);
    return (0 as i32);
}

// source line 1372
unsafe extern "C" fn lpass_cdc_va_macro_dec_mode_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut r#priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    let mut ret: i32 = (0 as i32);
    let mut path: i32 = (0 as i32);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (r#priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_dec_mode_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = lpass_cdc_va_macro_path_get((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((((&raw mut (path))) as *mut i32)) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    (*((((&raw mut (*(r#priv)).dec_mode)) as *mut i32)).wrapping_offset((path) as isize)) = value;
    return (0 as i32);
}

// source line 1395
unsafe extern "C" fn lpass_cdc_va_macro_hw_params(mut substream: *mut snd_pcm_substream, mut params: *mut snd_pcm_hw_params, mut dai: *mut snd_soc_dai) -> i32 {
    let mut tx_fs_rate: i32 = ((22 as i32)).wrapping_neg();
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut decimator: u32 = 0 as u32;
    let mut sample_rate: u32 = 0 as u32;
    let mut tx_fs_reg: u16 = (0 as u16);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_hw_params\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    sample_rate = params_rate(((params) as *const snd_pcm_hw_params));
    if ((sample_rate) > ((((16000 as i32)) as u32))) {
        (*(va_priv)).clk_div_switch = ((1 as i32)) != 0;
    } else {
        (*(va_priv)).clk_div_switch = ((0 as i32)) != 0;
    }
    match ((sample_rate) as i128) {
        8000 => '__kf_sw_1: {
            tx_fs_rate = (0 as i32);
            break '__kf_sw_1;
        },
        16000 => '__kf_sw_1: {
            tx_fs_rate = (1 as i32);
            break '__kf_sw_1;
        },
        32000 => '__kf_sw_1: {
            tx_fs_rate = (3 as i32);
            break '__kf_sw_1;
        },
        48000 => '__kf_sw_1: {
            tx_fs_rate = (4 as i32);
            break '__kf_sw_1;
        },
        96000 => '__kf_sw_1: {
            tx_fs_rate = (5 as i32);
            break '__kf_sw_1;
        },
        192000 => '__kf_sw_1: {
            tx_fs_rate = (6 as i32);
            break '__kf_sw_1;
        },
        384000 => '__kf_sw_1: {
            tx_fs_rate = (7 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_hw_params\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((va_dev) as *const device), ((b"%s: Invalid TX sample rate: %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_hw_params\0".as_ptr()) as *const u8), params_rate(((params) as *const snd_pcm_hw_params)));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    {
        decimator = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = decimator; let __nv = (__old).wrapping_add(1); decimator = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((((((((&raw mut (*(va_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64), (((4 as i32)) as u64), ((decimator) as u64))) as u32); decimator = __v; __v }; ((decimator) < ((((4 as i32)) as u32))) }) { break '__kf_loop_2; }
            if ((decimator) >= ((0 as u32))) {
                tx_fs_reg = (((((((13312 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
                {  };
                snd_soc_component_update_bits(component, ((tx_fs_reg) as u32), (((15 as i32)) as u32), ((tx_fs_rate) as u32));
            } else {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_hw_params\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((va_dev) as *const device), ((b"%s: ERROR: Invalid decimator: %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_hw_params\0".as_ptr()) as *const u8), decimator);
 };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 1466
unsafe extern "C" fn lpass_cdc_va_macro_get_channel_map(mut dai: *const snd_soc_dai, mut tx_num: *mut u32, mut tx_slot: *mut u32, mut rx_num: *mut u32, mut rx_slot: *mut u32) -> i32 {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_get_channel_map\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(dai)).id) as i128) {
        1 | 2 | 3 => '__kf_sw_1: {
            (*(tx_slot)) = (((*((((&raw mut (*(va_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as u32);
            (*(tx_num)) = (((*((((&raw mut (*(va_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_va_macro_get_channel_map\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((va_dev) as *const device), ((b"%s: Invalid AIF\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_get_channel_map\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1492
unsafe extern "C" fn lpass_cdc_va_mute_stream(mut dai: *mut snd_soc_dai, mut mute: i32, mut stream: i32) -> i32 {
    let mut decimator: u32 = (0 as u32);
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_mute_ctl_reg: u16 = (0 as u16);
    let mut adc_mux_reg: u16 = (0 as u16);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_mute_stream\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        decimator = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = decimator; let __nv = (__old).wrapping_add(1); decimator = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((((((((&raw mut (*(va_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64), (((4 as i32)) as u64), ((decimator) as u64))) as u32); decimator = __v; __v }; ((decimator) < ((((4 as i32)) as u32))) }) { break '__kf_loop_1; }
            adc_mux_reg = (((((((12548 as i32)) as u32)).wrapping_add((((((8 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
            if (((snd_soc_component_read(component, ((adc_mux_reg) as u32))) & ((((3 as i32)) as u32)))) != 0 {
                if (!((*(va_priv)).swr_dmic_enable)) {
                    continue '__kf_loop_1;
                }
            }
            va_mute_ctl_reg = (((((((13312 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
            if (mute) != 0 {
                snd_soc_component_update_bits(component, ((va_mute_ctl_reg) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            }
            {  };
        }
    }
    if (!((mute) != 0)) {
        ((*((((&raw mut (*(va_priv)).va_dec_unmute_work)) as *mut va_dec_unmute_work)).wrapping_offset(((*(dai)).id) as isize))).dai_id = (*(dai)).id;
        queue_delayed_work(system_freezable_wq, (((&raw mut ((*((((&raw mut (*(va_priv)).va_dec_unmute_work)) as *mut va_dec_unmute_work)).wrapping_offset(((*(dai)).id) as isize))).dwork)) as *mut delayed_work), msecs_to_jiffies((((10 as i32)) as u32)));
    }
    return (0 as i32);
}

// source line 1943
unsafe extern "C" fn lpass_cdc_va_macro_update_clk_div_factor(mut div_factor: u32, mut va_priv: *mut lpass_cdc_va_macro_priv, mut mic_pair: u32, mut is_override: bool) {
    let mut clk_div: *mut u16 = (if (((is_override) as i32)) != 0 { (((&raw mut (*(va_priv)).dmic_override_clk_div)) as *mut u16) } else { (((&raw mut (*(va_priv)).dmic_clk_div)) as *mut u16) });
    {  };
    if ((mic_pair) >= ((((4 as i32)) as u32))) {
        return;
    }
    match ((div_factor) as i128) {
        2 => '__kf_sw_1: {
            (*(clk_div).wrapping_offset((mic_pair) as isize)) = (0 as u16);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(clk_div).wrapping_offset((mic_pair) as isize)) = (((1 as i32)) as u16);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(clk_div).wrapping_offset((mic_pair) as isize)) = (((2 as i32)) as u16);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(clk_div).wrapping_offset((mic_pair) as isize)) = (((3 as i32)) as u16);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            (*(clk_div).wrapping_offset((mic_pair) as isize)) = (((4 as i32)) as u16);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            (*(clk_div).wrapping_offset((mic_pair) as isize)) = (((5 as i32)) as u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: Invalid div_factor %d mic_pair %d, is_override %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_update_clk_div_factor\0".as_ptr()) as *const u8), div_factor, mic_pair, ((is_override) as i32));
 };
        },
    }
}

// source line 1983
unsafe extern "C" fn lpass_cdc_va_macro_init(mut component: *mut snd_soc_component) -> i32 {
    let mut dapm: *mut snd_soc_dapm_context = snd_soc_component_to_dapm(component);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dai_idx: i32 = 0 as i32;
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    va_dev = lpass_cdc_get_device_ptr((*(component)).dev, (((3 as i32)) as u16));
    if (!(!(va_dev).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: null device for macro!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_init\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    va_priv = ((dev_get_drvdata(((va_dev) as *const device))) as *mut lpass_cdc_va_macro_priv);
    if (!(!(va_priv).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: priv is null for macro!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_init\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(va_priv)).lpi_enable = ((0 as i32)) != 0;
    (*(va_priv)).swr_dmic_enable = ((0 as i32)) != 0;
    (*(va_priv)).version = ((lpass_cdc_get_version(va_dev)) as u32);
    ret = snd_soc_dapm_new_controls(dapm, (((&raw const (lpass_cdc_va_macro_dapm_widgets))) as *const snd_soc_dapm_widget), (((31 as u64)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((va_dev) as *const device), ((b"%s: Failed to add controls\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = snd_soc_dapm_add_routes(dapm, (((&raw const (va_audio_map))) as *const snd_soc_dapm_route), (((108 as u64)) as i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((va_dev) as *const device), ((b"%s: Failed to add routes\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = snd_soc_dapm_new_widgets(snd_soc_dapm_to_card(dapm));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((va_dev) as *const device), ((b"%s: Failed to add widgets\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = snd_soc_component_add_controls(component, (((((&raw const (lpass_cdc_va_macro_snd_controls))) as *const [snd_kcontrol_new; 10])) as *const snd_kcontrol_new), (((10 as u64)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((va_dev) as *const device), ((b"%s: Failed to add snd_ctls\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    snd_soc_dapm_ignore_suspend(dapm, ((b"VA_AIF1 Capture\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"VA_AIF2 Capture\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"VA_AIF3 Capture\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"VA SWR_INPUT\0".as_ptr()) as *const u8));
    snd_soc_dapm_sync(dapm);
    (*(va_priv)).dev_up = ((1 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(va_priv)).va_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).va_priv = va_priv;
            ((*((((&raw mut (*(va_priv)).va_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).decimator = ((i) as u8);
            {
                {
                    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                    {
                        __init_work((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(lpass_cdc_va_macro_tx_hpf_corner_freq_callback);
                    }
                }
                timer_init_key((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            ((*((((&raw mut (*(va_priv)).va_mute_dwork)) as *mut va_mute_work)).wrapping_offset((i) as isize))).va_priv = va_priv;
            ((*((((&raw mut (*(va_priv)).va_mute_dwork)) as *mut va_mute_work)).wrapping_offset((i) as isize))).decimator = ((i) as u32);
            {
                {
                    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                    {
                        __init_work((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_mute_dwork)) as *mut va_mute_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_mute_dwork)) as *mut va_mute_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_mute_dwork)) as *mut va_mute_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_mute_dwork)) as *mut va_mute_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(lpass_cdc_va_macro_mute_update_callback);
                    }
                }
                timer_init_key((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_mute_dwork)) as *mut va_mute_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            }
        }
    }
    {
        dai_idx = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = dai_idx; let __nv = (__old).wrapping_add(1); dai_idx = __nv; __nv }; }
            if !(((dai_idx) < ((4 as i32)))) { break '__kf_loop_3; }
            ((*((((&raw mut (*(va_priv)).va_dec_unmute_work)) as *mut va_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).va_priv = va_priv;
            {
                {
                    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                    {
                        __init_work((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_dec_unmute_work)) as *mut va_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_dec_unmute_work)) as *mut va_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_dec_unmute_work)) as *mut va_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_dec_unmute_work)) as *mut va_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(mute_stream_dec_unmute);
                    }
                }
                timer_init_key((((&raw mut (*((((&raw mut ((*((((&raw mut (*(va_priv)).va_dec_unmute_work)) as *mut va_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).dwork)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            }
        }
    }
    (*(va_priv)).component = component;
    snd_soc_component_update_bits(component, (((12496 as i32)) as u32), (((238 as i32)) as u32), (((204 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12500 as i32)) as u32), (((238 as i32)) as u32), (((204 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12504 as i32)) as u32), (((238 as i32)) as u32), (((204 as i32)) as u32));
    return (0 as i32);
}

// source line 2081
unsafe extern "C" fn lpass_cdc_va_macro_deinit(mut component: *mut snd_soc_component) -> i32 {
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_deinit\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(va_priv)).component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    return (0 as i32);
}

// source line 2094
unsafe extern "C" fn lpass_cdc_va_macro_add_child_devices(mut work: *mut work_struct) {
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut swr_ctrl_data: *mut lpass_cdc_va_macro_swr_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_swr_ctrl_data);
    let mut temp: *mut lpass_cdc_va_macro_swr_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_swr_ctrl_data);
    let mut ret: i32 = 0 as i32;
    let mut count: u16 = 0 as u16;
    let mut ctrl_num: u16 = 0 as u16;
    let mut platdata: *mut lpass_cdc_va_macro_swr_ctrl_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_swr_ctrl_platform_data);
    let mut plat_dev_name: [u8; 80] = core::mem::zeroed::<[u8; 80]>();
    let mut va_swr_master_node: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        '__lbl_fail_pdev_add: {
            va_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
            pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
            node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            swr_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_swr_ctrl_data);
            temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_swr_ctrl_data);
            ret = (0 as i32);
            count = (0 as u16);
            ctrl_num = (0 as u16);
            platdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_swr_ctrl_platform_data);
            plat_dev_name = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
            va_swr_master_node = ((0 as i32)) != 0;
            va_priv = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1520 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lpass_cdc_va_macro_priv) };
            if (!(!(va_priv).is_null())) {
                { {
}
_printk(((b"\x013%s: Memory for va_priv does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_add_child_devices\0".as_ptr()) as *const u8)) };
                return;
            }
            if (!(!((*(va_priv)).dev).is_null())) {
                { {
}
_printk(((b"\x013%s: VA dev does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_add_child_devices\0".as_ptr()) as *const u8)) };
                return;
            }
            if (!(!((*((*(va_priv)).dev)).of_node).is_null())) {
                { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: DT node for va_priv does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_add_child_devices\0".as_ptr()) as *const u8));
 };
                return;
            }
            platdata = (((&raw mut (*(va_priv)).swr_plat_data)) as *mut lpass_cdc_va_macro_swr_ctrl_platform_data);
            (*(va_priv)).child_count = (0 as i32);
            {
                node = of_get_next_available_child((((*((*(va_priv)).dev)).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child((((*((*(va_priv)).dev)).of_node) as *const device_node), node); node = __v; __v }; }
                    if !(((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                    va_swr_master_node = ((0 as i32)) != 0;
                    if ((strnstr((*(node)).name, ((b"va_swr_master\0".as_ptr()) as *const u8), strlen(((b"va_swr_master\0".as_ptr()) as *const u8)))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                        va_swr_master_node = ((1 as i32)) != 0;
                    }
                    if va_swr_master_node {
                        sized_strscpy((((&raw mut (plat_dev_name))) as *mut u8), ((b"va_swr_ctrl\0".as_ptr()) as *const u8), (((79 as i32)) as u64));
                    } else {
                        sized_strscpy((((&raw mut (plat_dev_name))) as *mut u8), (*(node)).name, (((79 as i32)) as u64));
                    }
                    pdev = platform_device_alloc((((((&raw mut (plat_dev_name))) as *mut u8)) as *const u8), ((1 as i32)).wrapping_neg());
                    if (!(!(pdev).is_null())) {
                        { {
}
_dev_err((((*(va_priv)).dev) as *const device), ((b"%s: pdev memory alloc failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_add_child_devices\0".as_ptr()) as *const u8));
 };
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    ((*(pdev)).dev).parent = (*(va_priv)).dev;
                    ((*(pdev)).dev).of_node = node;
                    if va_swr_master_node {
                        ret = platform_device_add_data(pdev, ((platdata) as *const core::ffi::c_void), (56u64));
                        if (ret) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: cannot add plat data ctrl:%d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_add_child_devices\0".as_ptr()) as *const u8), ((ctrl_num) as i32));
 };
                            break '__lbl_fail_pdev_add;
                        }
                        temp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = krealloc_node_align_noprof(((swr_ctrl_data) as *const core::ffi::c_void), ((((((((ctrl_num) as i32)).wrapping_add((1 as i32)))) as u64)).wrapping_mul((8u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = krealloc_node_align_noprof(((swr_ctrl_data) as *const core::ffi::c_void), ((((((((ctrl_num) as i32)).wrapping_add((1 as i32)))) as u64)).wrapping_mul((8u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut lpass_cdc_va_macro_swr_ctrl_data);
                        if (!(!(temp).is_null())) {
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_fail_pdev_add;
                        }
                        swr_ctrl_data = temp;
                        ((*(swr_ctrl_data).wrapping_offset((ctrl_num) as isize))).va_swr_pdev = pdev;
                        { let __old = ctrl_num; let __nv = (__old).wrapping_add(1); ctrl_num = __nv; __old };
                        {  };
                        (*(va_priv)).swr_ctrl_data = swr_ctrl_data;
                    }
                    ret = platform_device_add(pdev);
                    if (ret) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Cannot add platform device\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_add_child_devices\0".as_ptr()) as *const u8));
 };
                        break '__lbl_fail_pdev_add;
                    }
                    if (((*(va_priv)).child_count) < ((3 as i32))) {
                        (*((((&raw mut (*(va_priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset(({ let __lp = ((&raw mut (*(va_priv)).child_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = pdev;
                    } else {
                        break '__lbl_err;
                    }
                }
            }
            return;
        } // label: fail_pdev_add
        {
            count = (0 as u16);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((((count) as i32)) < ((*(va_priv)).child_count))) { break '__kf_loop_2; }
                platform_device_put((*((((&raw mut (*(va_priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset((count) as isize)));
            }
        }
    } // label: err
    return;
}

// source line 2201
unsafe extern "C" fn lpass_cdc_va_macro_set_port_map(mut component: *mut snd_soc_component, mut usecase: u32, mut size: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut port_cfg: swrm_port_config = core::mem::zeroed::<swrm_port_config>();
    let mut ret: i32 = (0 as i32);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_set_port_map\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (port_cfg))) as *mut swrm_port_config)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (port_cfg).uc = usecase;
    (port_cfg).size = size;
    (port_cfg).params = data;
    if !((*(va_priv)).swr_ctrl_data).is_null() {
        ret = swrm_wcd_notify(((*((*(va_priv)).swr_ctrl_data).wrapping_offset(((0 as i32)) as isize))).va_swr_pdev, (((9 as i32)) as u32), (((((&raw mut (port_cfg))) as *mut swrm_port_config)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 2225
unsafe extern "C" fn lpass_cdc_va_macro_reg_wake_irq(mut component: *mut snd_soc_component, mut data: u32) -> i32 {
    let mut va_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut ipc_wakeup: u32 = data;
    let mut ret: i32 = (0 as i32);
    if (!(lpass_cdc_va_macro_get_data(component, (((&raw mut (va_dev))) as *mut *mut device), (((&raw mut (va_priv))) as *mut *mut lpass_cdc_va_macro_priv), ((b"lpass_cdc_va_macro_reg_wake_irq\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if !((*(va_priv)).swr_ctrl_data).is_null() {
        ret = swrm_wcd_notify(((*((*(va_priv)).swr_ctrl_data).wrapping_offset(((0 as i32)) as isize))).va_swr_pdev, (((8 as i32)) as u32), (((((&raw mut (ipc_wakeup))) as *mut u32)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 2245
unsafe extern "C" fn lpass_cdc_va_macro_init_ops(mut ops: *mut macro_ops, mut va_io_base: *mut u8) {
    memset(((ops) as *mut core::ffi::c_void), (0 as i32), (112u64));
    (*(ops)).dai_ptr = (((&raw mut (lpass_cdc_va_macro_dai))) as *mut snd_soc_dai_driver);
    (*(ops)).num_dais = (((3 as u64)) as u16);
    (*(ops)).init = Some(lpass_cdc_va_macro_init);
    (*(ops)).exit = Some(lpass_cdc_va_macro_deinit);
    (*(ops)).io_base = va_io_base;
    (*(ops)).event_handler = Some(lpass_cdc_va_macro_event_handler);
    (*(ops)).set_port_map = Some(lpass_cdc_va_macro_set_port_map);
    (*(ops)).reg_wake_irq = Some(lpass_cdc_va_macro_reg_wake_irq);
    (*(ops)).clk_div_get = Some(lpass_cdc_va_macro_clk_div_get);
}

// source line 2260
unsafe extern "C" fn lpass_cdc_va_macro_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ops: macro_ops = core::mem::zeroed::<macro_ops>();
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut va_base_addr: u32 = 0 as u32;
    let mut prop_size: u32 = 0 as u32;
    let mut temp: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut va_io_base: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut micb_supply_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut micb_supply_str1: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut micb_voltage_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut micb_current_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dmic_clk_div_factor: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dmic_override_clk_div_factor: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut default_clk_id: u32 = 0 as u32;
    let mut use_clk_id: u32 = 0 as u32;
    let mut lpass_audio_hw_vote: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut is_used_va_swr_gpio: u32 = 0 as u32;
    let mut is_used_va_swr_gpio_dt: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_reg_macro_fail: {
        micb_supply_str = ((b"va-vdd-micb-supply\0".as_ptr()) as *const u8);
        micb_supply_str1 = ((b"va-vdd-micb\0".as_ptr()) as *const u8);
        micb_voltage_str = ((b"qcom,va-vdd-micb-voltage\0".as_ptr()) as *const u8);
        micb_current_str = ((b"qcom,va-vdd-micb-current\0".as_ptr()) as *const u8);
        ret = (0 as i32);
        dmic_clk_div_factor = ((b"qcom,va-dmic-clk-div-factor\0".as_ptr()) as *const u8);
        dmic_override_clk_div_factor = ((b"qcom,va-dmic-override-clk-div-factor\0".as_ptr()) as *const u8);
        default_clk_id = (0 as u32);
        use_clk_id = (0 as u32);
        lpass_audio_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        is_used_va_swr_gpio = (0 as u32);
        is_used_va_swr_gpio_dt = ((b"qcom,is-used-swr-gpio\0".as_ptr()) as *const u8);
        va_priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (1688u64), (3264 as u32))) as *mut lpass_cdc_va_macro_priv);
        if (!(!(va_priv).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(va_priv)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((&raw mut (va_base_addr))) as *mut u32));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_probe\0".as_ptr()) as *const u8), ((b"reg\0".as_ptr()) as *mut u8));
 };
            return ret;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(va_priv)).dmic_clk_div)) as *mut u16)).wrapping_offset((i) as isize)) = (0 as u16);
                (*((((&raw mut (*(va_priv)).dmic_override_clk_div)) as *mut u16)).wrapping_offset((i) as isize)) = (((2 as i32)) as u16);
            }
        }
        if (!(!(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), dmic_clk_div_factor, (((((&raw mut (prop_size))) as *mut u32)) as *mut i32))).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find clk_div_factor entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_probe\0".as_ptr()) as *const u8));
 };
        } else {
            temp = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((prop_size) as u64), (3264 as u32))) as *mut u32);
            if (!(!(temp).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            if (!((of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), dmic_clk_div_factor, temp, { let __a: u64 = ((prop_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) != 0)) {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                        lpass_cdc_va_macro_update_clk_div_factor((*(temp).wrapping_offset((i) as isize)), va_priv, ((i) as u32), ((0 as i32)) != 0);
                    }
                }
            }
        }
        if (!(!(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), dmic_override_clk_div_factor, (((((&raw mut (prop_size))) as *mut u32)) as *mut i32))).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find override_clk_div_factor entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_probe\0".as_ptr()) as *const u8));
 };
        } else {
            temp = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((prop_size) as u64), (3264 as u32))) as *mut u32);
            if (!(!(temp).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            if (!((of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), dmic_override_clk_div_factor, temp, { let __a: u64 = ((prop_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) != 0)) {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_3; }
                        lpass_cdc_va_macro_update_clk_div_factor((*(temp).wrapping_offset((i) as isize)), va_priv, ((i) as u32), ((1 as i32)) != 0);
                    }
                }
            }
        }
        if !(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), is_used_va_swr_gpio_dt, (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), is_used_va_swr_gpio_dt, (((&raw mut (is_used_va_swr_gpio))) as *mut u32));
            if (ret) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: error reading %s in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_probe\0".as_ptr()) as *const u8), is_used_va_swr_gpio_dt);
 };
                is_used_va_swr_gpio = (0 as u32);
            }
        }
        (*(va_priv)).va_swr_gpio_p = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,va-swr-gpios\0".as_ptr()) as *const u8), (0 as i32));
        if (((!(!((*(va_priv)).va_swr_gpio_p).is_null()))) && ((is_used_va_swr_gpio) != 0)) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swr_gpios handle not provided!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((msm_cdc_pinctrl_get_state((*(va_priv)).va_swr_gpio_p)) < ((0 as i32)))) && ((is_used_va_swr_gpio) != 0)) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: failed to get swr pin state\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((517 as i32)).wrapping_neg();
        }
        va_io_base = ((devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), ((va_base_addr) as u64), (((4096 as i32)) as u64))) as *mut u8);
        if (!(!(va_io_base).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: ioremap failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(va_priv)).va_io_base = va_io_base;
        lpass_audio_hw_vote = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"lpass_audio_hw_vote\0".as_ptr()) as *const u8));
        if __kforge_is_err(((lpass_audio_hw_vote) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((lpass_audio_hw_vote) as *const core::ffi::c_void))) as i32);
            {  };
            lpass_audio_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            ret = (0 as i32);
        }
        (*(va_priv)).lpass_audio_hw_vote = lpass_audio_hw_vote;
        if !(of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), micb_supply_str, (0 as i32))).is_null() {
            (*(va_priv)).micb_supply = devm_regulator_get((((&raw mut (*(pdev)).dev)) as *mut device), micb_supply_str1);
            if __kforge_is_err((((*(va_priv)).micb_supply) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err((((*(va_priv)).micb_supply) as *const core::ffi::c_void))) as i32);
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s:Failed to get micbias supply for VA Mic %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_probe\0".as_ptr()) as *const u8), ret);
 };
                return ret;
            }
            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), micb_voltage_str, (((&raw mut (*(va_priv)).micb_voltage)) as *mut u32));
            if (ret) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s:Looking up %s property in node %s failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_probe\0".as_ptr()) as *const u8), micb_voltage_str, (*(((*(pdev)).dev).of_node)).full_name);
 };
                return ret;
            }
            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), micb_current_str, (((&raw mut (*(va_priv)).micb_current)) as *mut u32));
            if (ret) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s:Looking up %s property in node %s failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_probe\0".as_ptr()) as *const u8), micb_current_str, (*(((*(pdev)).dev).of_node)).full_name);
 };
                return ret;
            }
        }
        use_clk_id = (((3 as i32)) as u32);
        if !(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,use-clk-id\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,use-clk-id\0".as_ptr()) as *const u8), (((&raw mut (use_clk_id))) as *mut u32));
            if (ret) != 0 {
                {  };
                use_clk_id = (((3 as i32)) as u32);
            }
        }
        (*(va_priv)).clk_id = ((use_clk_id) as u16);
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,default-clk-id\0".as_ptr()) as *const u8), (((&raw mut (default_clk_id))) as *mut u32));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_probe\0".as_ptr()) as *const u8), ((b"qcom,default-clk-id\0".as_ptr()) as *mut u8));
 };
            default_clk_id = use_clk_id;
        }
        (*(va_priv)).default_clk_id = ((default_clk_id) as u16);
        (*(va_priv)).current_clk_id = (0 as u16);
        (*(va_priv)).wlock_holders = (0 as i32);
        (*(va_priv)).use_lpi_mixer_control = ((0 as i32)) != 0;
        if !(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"use-lpi-control\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            {  };
            (*(va_priv)).use_lpi_mixer_control = ((1 as i32)) != 0;
        }
        if (is_used_va_swr_gpio) != 0 {
            (*(va_priv)).reset_swr = ((1 as i32)) != 0;
            {
                {
                    __init_work((((&raw mut (*(va_priv)).lpass_cdc_va_macro_add_child_devices_work)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*(va_priv)).lpass_cdc_va_macro_add_child_devices_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(va_priv)).lpass_cdc_va_macro_add_child_devices_work)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*(va_priv)).lpass_cdc_va_macro_add_child_devices_work)) as *mut work_struct))).func = Some(lpass_cdc_va_macro_add_child_devices);
                }
            }
            ((*(va_priv)).swr_plat_data).handle = ((va_priv) as *mut core::ffi::c_void);
            ((*(va_priv)).swr_plat_data).read = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32>::None);
            ((*(va_priv)).swr_plat_data).write = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32, i32) -> i32>::None);
            ((*(va_priv)).swr_plat_data).bulk_write = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32, *mut u32, u64) -> i32>::None);
            ((*(va_priv)).swr_plat_data).clk = Some(lpass_cdc_va_macro_swrm_clock);
            ((*(va_priv)).swr_plat_data).core_vote = Some(lpass_cdc_va_macro_core_vote);
            ((*(va_priv)).swr_plat_data).handle_irq = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, *mut core::ffi::c_void, i32) -> i32>::None);
            {
                __mutex_init((((&raw mut (*(va_priv)).swr_clk_lock)) as *mut mutex), ((b"&va_priv->swr_clk_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
            }
        }
        (*(va_priv)).is_used_va_swr_gpio = is_used_va_swr_gpio;
        (*(va_priv)).pre_dev_up = ((1 as i32)) != 0;
        {
            __mutex_init((((&raw mut (*(va_priv)).mclk_lock)) as *mut mutex), ((b"&va_priv->mclk_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
        }
        {
            __mutex_init((((&raw mut (*(va_priv)).wlock)) as *mut mutex), ((b"&va_priv->wlock\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
        }
        dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((va_priv) as *mut core::ffi::c_void));
        lpass_cdc_va_macro_init_ops((((&raw mut (ops))) as *mut macro_ops), va_io_base);
        (ops).clk_id_req = (*(va_priv)).default_clk_id;
        (ops).default_clk_id = (*(va_priv)).default_clk_id;
        ret = lpass_cdc_register_macro((((&raw mut (*(pdev)).dev)) as *mut device), (((3 as i32)) as u16), (((&raw mut (ops))) as *mut macro_ops));
        if ((ret) < ((0 as i32))) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: register macro failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_va_macro_probe\0".as_ptr()) as *const u8));
 };
            break '__lbl_reg_macro_fail;
        }
        pm_runtime_set_autosuspend_delay((((&raw mut (*(pdev)).dev)) as *mut device), (100 as i32));
        pm_runtime_use_autosuspend((((&raw mut (*(pdev)).dev)) as *mut device));
        pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
        pm_suspend_ignore_children((((&raw mut (*(pdev)).dev)) as *mut device), ((1 as i32)) != 0);
        pm_runtime_enable((((&raw mut (*(pdev)).dev)) as *mut device));
        if (is_used_va_swr_gpio) != 0 {
            schedule_work((((&raw mut (*(va_priv)).lpass_cdc_va_macro_add_child_devices_work)) as *mut work_struct));
        }
        return ret;
    } // label: reg_macro_fail
    mutex_destroy((((&raw mut (*(va_priv)).mclk_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(va_priv)).wlock)) as *mut mutex));
    if (is_used_va_swr_gpio) != 0 {
        mutex_destroy((((&raw mut (*(va_priv)).swr_clk_lock)) as *mut mutex));
    }
    return ret;
    0 as i32
}

// source line 2478
unsafe extern "C" fn lpass_cdc_va_macro_remove(mut pdev: *mut platform_device) {
    let mut va_priv: *mut lpass_cdc_va_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_va_macro_priv);
    let mut dai_idx: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    va_priv = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut lpass_cdc_va_macro_priv);
    if (!(!(va_priv).is_null())) {
        return;
    }
    if ((*(va_priv)).is_used_va_swr_gpio) != 0 {
        if !((*(va_priv)).swr_ctrl_data).is_null() {
            kfree((((*(va_priv)).swr_ctrl_data) as *const core::ffi::c_void));
        }
        {
            count = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((((count) < ((*(va_priv)).child_count))) && (((count) < ((3 as i32)))))) { break '__kf_loop_1; }
                platform_device_unregister((*((((&raw mut (*(va_priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset((count) as isize)));
            }
        }
    }
    {
        dai_idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = dai_idx; let __nv = (__old).wrapping_add(1); dai_idx = __nv; __nv }; }
            if !(((dai_idx) < ((4 as i32)))) { break '__kf_loop_2; }
            cancel_delayed_work_sync((((&raw mut ((*((((&raw mut (*(va_priv)).va_dec_unmute_work)) as *mut va_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).dwork)) as *mut delayed_work));
        }
    }
    pm_runtime_disable((((&raw mut (*(pdev)).dev)) as *mut device));
    pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
    lpass_cdc_unregister_macro((((&raw mut (*(pdev)).dev)) as *mut device), (((3 as i32)) as u16));
    mutex_destroy((((&raw mut (*(va_priv)).mclk_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(va_priv)).wlock)) as *mut mutex));
    if ((*(va_priv)).is_used_va_swr_gpio) != 0 {
        mutex_destroy((((&raw mut (*(va_priv)).swr_clk_lock)) as *mut mutex));
    }
}

// source line 129
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn lpass_cdc_va_macro_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (lpass_cdc_va_macro_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"lpass_cdc_va_macro_dlkm\0".as_ptr()) as *const u8));
}

// source line 137
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn lpass_cdc_va_macro_driver_exit() {
    platform_driver_unregister((((&raw mut (lpass_cdc_va_macro_driver))) as *mut platform_driver));
}

