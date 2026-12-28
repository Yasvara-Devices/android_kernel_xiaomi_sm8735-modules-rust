// ===========================================================================
// LAYER 1: Module Core Logic — lpass_cdc_tx_macro
// Source: qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc-tx-macro.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    #[unsafe(no_mangle)]
    pub static mut g_lpass_cdc_tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    pub static mut tx_unmute_delay: i32 = (40 as i32);
    pub static __param_str_tx_unmute_delay: [u8; 16] = [116u8, 120u8, 95u8, 117u8, 110u8, 109u8, 117u8, 116u8, 101u8, 95u8, 100u8, 101u8, 108u8, 97u8, 121u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_tx_unmute_delay: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_tx_unmute_delay))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.perm = (((436 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (tx_unmute_delay))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static digital_gain: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((8u64)) as u32);
__init[2] = (0 as u32);
__init[3] = (((1 as i32)) as u32);
__init } };
    pub static mut bcs_ch_sel_mux_text: [*const u8; 12] = unsafe { { let mut __init: [*const u8; 12] = core::mem::zeroed();
__init[0] = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[1] = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[2] = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[3] = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[4] = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[5] = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[6] = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[7] = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[8] = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[9] = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[10] = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[11] = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init } };
    pub static bcs_ch_sel_mux_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((12 as u64)) as u32);
__init.texts = (((&raw mut (bcs_ch_sel_mux_text))) as *const *const u8);
__init } };
    pub static mut cf_text: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"CF_NEG_3DB_4HZ\0".as_ptr()) as *const u8);
__init[1] = ((b"CF_NEG_3DB_75HZ\0".as_ptr()) as *const u8);
__init[2] = ((b"CF_NEG_3DB_150HZ\0".as_ptr()) as *const u8);
__init } };
    pub static cf_dec0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1028 as i32);
__init.shift_l = (((5 as i32)) as u8);
__init.shift_r = (((5 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (cf_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static cf_dec1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1156 as i32);
__init.shift_l = (((5 as i32)) as u8);
__init.shift_r = (((5 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (cf_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static cf_dec2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1284 as i32);
__init.shift_l = (((5 as i32)) as u8);
__init.shift_r = (((5 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (cf_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static cf_dec3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1412 as i32);
__init.shift_l = (((5 as i32)) as u8);
__init.shift_r = (((5 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (cf_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static cf_dec4_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1540 as i32);
__init.shift_l = (((5 as i32)) as u8);
__init.shift_r = (((5 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (cf_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static cf_dec5_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1668 as i32);
__init.shift_l = (((5 as i32)) as u8);
__init.shift_r = (((5 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (cf_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static cf_dec6_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1796 as i32);
__init.shift_l = (((5 as i32)) as u8);
__init.shift_r = (((5 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (cf_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static cf_dec7_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1924 as i32);
__init.shift_l = (((5 as i32)) as u8);
__init.shift_r = (((5 as i32)) as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (cf_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static mut lpass_cdc_tx_macro_dai_ops: snd_soc_dai_ops = unsafe { { let mut __init: snd_soc_dai_ops = core::mem::zeroed();
__init.hw_params = Some(lpass_cdc_tx_macro_hw_params);
__init.get_channel_map = Some(lpass_cdc_tx_macro_get_channel_map);
__init.mute_stream = Some(lpass_cdc_tx_mute_stream);
__init } };
    pub static mut lpass_cdc_tx_macro_dai: [snd_soc_dai_driver; 3] = unsafe { { let mut __init: [snd_soc_dai_driver; 3] = core::mem::zeroed();
__init[0].name = ((b"tx_macro_tx1\0".as_ptr()) as *const u8);
__init[0].id = (((1 as i32)) as u32);
__init[0].capture.stream_name = ((b"TX_AIF1 Capture\0".as_ptr()) as *const u8);
__init[0].capture.rates = (5290 as u32);
__init[0].capture.formats = (4294967364 as u64);
__init[0].capture.rate_max = (((192000 as i32)) as u32);
__init[0].capture.rate_min = (((8000 as i32)) as u32);
__init[0].capture.channels_min = (((1 as i32)) as u32);
__init[0].capture.channels_max = (((8 as i32)) as u32);
__init[0].ops = (((((&raw mut (lpass_cdc_tx_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[1].name = ((b"tx_macro_tx2\0".as_ptr()) as *const u8);
__init[1].id = (((2 as i32)) as u32);
__init[1].capture.stream_name = ((b"TX_AIF2 Capture\0".as_ptr()) as *const u8);
__init[1].capture.rates = (5290 as u32);
__init[1].capture.formats = (4294967364 as u64);
__init[1].capture.rate_max = (((192000 as i32)) as u32);
__init[1].capture.rate_min = (((8000 as i32)) as u32);
__init[1].capture.channels_min = (((1 as i32)) as u32);
__init[1].capture.channels_max = (((8 as i32)) as u32);
__init[1].ops = (((((&raw mut (lpass_cdc_tx_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[2].name = ((b"tx_macro_tx3\0".as_ptr()) as *const u8);
__init[2].id = (((3 as i32)) as u32);
__init[2].capture.stream_name = ((b"TX_AIF3 Capture\0".as_ptr()) as *const u8);
__init[2].capture.rates = (5290 as u32);
__init[2].capture.formats = (4294967364 as u64);
__init[2].capture.rate_max = (((192000 as i32)) as u32);
__init[2].capture.rate_min = (((8000 as i32)) as u32);
__init[2].capture.channels_min = (((1 as i32)) as u32);
__init[2].capture.channels_max = (((8 as i32)) as u32);
__init[2].ops = (((((&raw mut (lpass_cdc_tx_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init } };
    pub static mut adc_mux_text: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[1] = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[2] = ((b"ANC_FB_TUNE1\0".as_ptr()) as *const u8);
__init } };
    pub static tx_dec0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (260 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (adc_mux_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static tx_dec0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dec0\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dec0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dec1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (268 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (adc_mux_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static tx_dec1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dec1\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dec1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dec2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (276 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (adc_mux_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static tx_dec2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dec2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dec2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dec3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (284 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (adc_mux_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static tx_dec3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dec3\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dec3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dec4_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (292 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (adc_mux_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static tx_dec4_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dec4\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dec4_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dec5_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (300 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (adc_mux_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static tx_dec5_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dec5\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dec5_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dec6_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (308 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (adc_mux_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static tx_dec6_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dec6\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dec6_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dec7_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (316 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (adc_mux_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static tx_dec7_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dec7\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dec7_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static tx_dmic0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (256 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (dmic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_dmic0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dmic0\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dmic0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dmic1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (264 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (dmic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_dmic1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dmic1\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dmic1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dmic2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (272 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (dmic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_dmic2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dmic2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dmic2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dmic3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (280 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (dmic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_dmic3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dmic3\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dmic3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dmic4_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (288 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (dmic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_dmic4_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dmic4\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dmic4_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dmic5_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (296 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (dmic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_dmic5_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dmic5\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dmic5_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dmic6_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (304 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (dmic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_dmic6_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dmic6\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dmic6_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_dmic7_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (312 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (dmic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_dmic7_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_dmic7\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_dmic7_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static tx_smic0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (256 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((13 as u64)) as u32);
__init.texts = (((&raw mut (smic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_smic0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_smic0\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_smic0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_smic1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (264 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((13 as u64)) as u32);
__init.texts = (((&raw mut (smic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_smic1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_smic1\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_smic1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_smic2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (272 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((13 as u64)) as u32);
__init.texts = (((&raw mut (smic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_smic2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_smic2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_smic2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_smic3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (280 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((13 as u64)) as u32);
__init.texts = (((&raw mut (smic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_smic3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_smic3\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_smic3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_smic4_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (288 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((13 as u64)) as u32);
__init.texts = (((&raw mut (smic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_smic4_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_smic4\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_smic4_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_smic5_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (296 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((13 as u64)) as u32);
__init.texts = (((&raw mut (smic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_smic5_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_smic5\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_smic5_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_smic6_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (304 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((13 as u64)) as u32);
__init.texts = (((&raw mut (smic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_smic6_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_smic6\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_smic6_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_smic7_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (312 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((13 as u64)) as u32);
__init.texts = (((&raw mut (smic_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static tx_smic7_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"tx_smic7\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_tx_macro_put_dec_enum);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_smic7_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static mut bcs_ch_enum_text: [*const u8; 12] = unsafe { { let mut __init: [*const u8; 12] = core::mem::zeroed();
__init[0] = ((b"CH0\0".as_ptr()) as *const u8);
__init[1] = ((b"CH1\0".as_ptr()) as *const u8);
__init[2] = ((b"CH2\0".as_ptr()) as *const u8);
__init[3] = ((b"CH3\0".as_ptr()) as *const u8);
__init[4] = ((b"CH4\0".as_ptr()) as *const u8);
__init[5] = ((b"CH5\0".as_ptr()) as *const u8);
__init[6] = ((b"CH6\0".as_ptr()) as *const u8);
__init[7] = ((b"CH7\0".as_ptr()) as *const u8);
__init[8] = ((b"CH8\0".as_ptr()) as *const u8);
__init[9] = ((b"CH9\0".as_ptr()) as *const u8);
__init[10] = ((b"CH10\0".as_ptr()) as *const u8);
__init[11] = ((b"CH11\0".as_ptr()) as *const u8);
__init } };
    pub static bcs_ch_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((12 as u64)) as u32);
__init.texts = (((&raw mut (bcs_ch_enum_text))) as *const *const u8);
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
    pub static mut __kforge_cl_4: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((4 as i32)) as u32);
__init.rshift = (((4 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_5: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((5 as i32)) as u32);
__init.rshift = (((5 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_6: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((6 as i32)) as u32);
__init.rshift = (((6 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_7: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((7 as i32)) as u32);
__init.rshift = (((7 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static tx_aif1_cap_mixer: core::mem::MaybeUninit<[snd_kcontrol_new; 8]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 8]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"DEC0\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[0].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"DEC1\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[1].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"DEC2\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[2].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"DEC3\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[3].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_3))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"DEC4\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_volsw);
(*__p)[4].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[4].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_4))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"DEC5\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_volsw);
(*__p)[5].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[5].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_5))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"DEC6\0".as_ptr()) as *const u8);
(*__p)[6].info = Some(snd_soc_info_volsw);
(*__p)[6].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[6].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_6))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"DEC7\0".as_ptr()) as *const u8);
(*__p)[7].info = Some(snd_soc_info_volsw);
(*__p)[7].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[7].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_7))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static mut __kforge_cl_12: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((4 as i32)) as u32);
__init.rshift = (((4 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_13: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((5 as i32)) as u32);
__init.rshift = (((5 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_14: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((6 as i32)) as u32);
__init.rshift = (((6 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_15: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((7 as i32)) as u32);
__init.rshift = (((7 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static tx_aif2_cap_mixer: core::mem::MaybeUninit<[snd_kcontrol_new; 8]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 8]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"DEC0\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[0].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_8))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"DEC1\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[1].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_9))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"DEC2\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[2].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_10))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"DEC3\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[3].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_11))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"DEC4\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_volsw);
(*__p)[4].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[4].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_12))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"DEC5\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_volsw);
(*__p)[5].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[5].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_13))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"DEC6\0".as_ptr()) as *const u8);
(*__p)[6].info = Some(snd_soc_info_volsw);
(*__p)[6].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[6].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_14))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"DEC7\0".as_ptr()) as *const u8);
(*__p)[7].info = Some(snd_soc_info_volsw);
(*__p)[7].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[7].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_15))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_16: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_17: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_18: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_19: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_20: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((4 as i32)) as u32);
__init.rshift = (((4 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_21: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((5 as i32)) as u32);
__init.rshift = (((5 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_22: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((6 as i32)) as u32);
__init.rshift = (((6 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_23: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (((7 as i32)) as u32);
__init.rshift = (((7 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static tx_aif3_cap_mixer: core::mem::MaybeUninit<[snd_kcontrol_new; 8]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 8]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"DEC0\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[0].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_16))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"DEC1\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[1].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_17))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"DEC2\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[2].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_18))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"DEC3\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[3].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_19))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"DEC4\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_volsw);
(*__p)[4].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[4].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_20))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"DEC5\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_volsw);
(*__p)[5].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[5].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_21))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"DEC6\0".as_ptr()) as *const u8);
(*__p)[6].info = Some(snd_soc_info_volsw);
(*__p)[6].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[6].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_22))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"DEC7\0".as_ptr()) as *const u8);
(*__p)[7].info = Some(snd_soc_info_volsw);
(*__p)[7].get = Some(lpass_cdc_tx_macro_tx_mixer_get);
(*__p)[7].put = Some(lpass_cdc_tx_macro_tx_mixer_put);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_23))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_tx_macro_dapm_widgets: [snd_soc_dapm_widget; 41] = unsafe { { let mut __init: [snd_soc_dapm_widget; 41] = core::mem::zeroed();
__init[0].id = (((25 as i32)) as u32);
__init[0].name = ((b"TX_AIF1 CAP\0".as_ptr()) as *const u8);
__init[0].sname = ((b"TX_AIF1 Capture\0".as_ptr()) as *const u8);
__init[0].channel = (0 as i32);
__init[0].reg = ((1 as i32)).wrapping_neg();
__init[0].mask = (((1 as i32)) as u32);
__init[0].shift = (((1 as i32)) as u8);
__init[0].on_val = (((1 as i32)) as u32);
__init[0].off_val = (0 as u32);
__init[1].id = (((25 as i32)) as u32);
__init[1].name = ((b"TX_AIF2 CAP\0".as_ptr()) as *const u8);
__init[1].sname = ((b"TX_AIF2 Capture\0".as_ptr()) as *const u8);
__init[1].channel = (0 as i32);
__init[1].reg = ((1 as i32)).wrapping_neg();
__init[1].mask = (((1 as i32)) as u32);
__init[1].shift = (((2 as i32)) as u8);
__init[1].on_val = (((1 as i32)) as u32);
__init[1].off_val = (0 as u32);
__init[2].id = (((25 as i32)) as u32);
__init[2].name = ((b"TX_AIF3 CAP\0".as_ptr()) as *const u8);
__init[2].sname = ((b"TX_AIF3 Capture\0".as_ptr()) as *const u8);
__init[2].channel = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init[2].mask = (((1 as i32)) as u32);
__init[2].shift = (((3 as i32)) as u8);
__init[2].on_val = (((1 as i32)) as u32);
__init[2].off_val = (0 as u32);
__init[3].id = (((5 as i32)) as u32);
__init[3].name = ((b"TX_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[3].reg = ((1 as i32)).wrapping_neg();
__init[3].mask = (((1 as i32)) as u32);
__init[3].shift = (((1 as i32)) as u8);
__init[3].on_val = (((1 as i32)) as u32);
__init[3].off_val = (0 as u32);
__init[3].kcontrol_news = (((((&raw const (tx_aif1_cap_mixer))) as *const [snd_kcontrol_new; 8])) as *const snd_kcontrol_new);
__init[3].num_kcontrols = (((8 as u64)) as i32);
__init[4].id = (((5 as i32)) as u32);
__init[4].name = ((b"TX_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[4].reg = ((1 as i32)).wrapping_neg();
__init[4].mask = (((1 as i32)) as u32);
__init[4].shift = (((2 as i32)) as u8);
__init[4].on_val = (((1 as i32)) as u32);
__init[4].off_val = (0 as u32);
__init[4].kcontrol_news = (((((&raw const (tx_aif2_cap_mixer))) as *const [snd_kcontrol_new; 8])) as *const snd_kcontrol_new);
__init[4].num_kcontrols = (((8 as u64)) as i32);
__init[5].id = (((5 as i32)) as u32);
__init[5].name = ((b"TX_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[5].reg = ((1 as i32)).wrapping_neg();
__init[5].mask = (((1 as i32)) as u32);
__init[5].shift = (((3 as i32)) as u8);
__init[5].on_val = (((1 as i32)) as u32);
__init[5].off_val = (0 as u32);
__init[5].kcontrol_news = (((((&raw const (tx_aif3_cap_mixer))) as *const [snd_kcontrol_new; 8])) as *const snd_kcontrol_new);
__init[5].num_kcontrols = (((8 as u64)) as i32);
__init[6].id = (((2 as i32)) as u32);
__init[6].name = ((b"TX DMIC MUX0\0".as_ptr()) as *const u8);
__init[6].reg = ((1 as i32)).wrapping_neg();
__init[6].mask = (((1 as i32)) as u32);
__init[6].shift = (0 as u8);
__init[6].on_val = (((1 as i32)) as u32);
__init[6].off_val = (0 as u32);
__init[6].kcontrol_news = (((((&raw const (tx_dmic0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[6].num_kcontrols = (1 as i32);
__init[7].id = (((2 as i32)) as u32);
__init[7].name = ((b"TX DMIC MUX1\0".as_ptr()) as *const u8);
__init[7].reg = ((1 as i32)).wrapping_neg();
__init[7].mask = (((1 as i32)) as u32);
__init[7].shift = (0 as u8);
__init[7].on_val = (((1 as i32)) as u32);
__init[7].off_val = (0 as u32);
__init[7].kcontrol_news = (((((&raw const (tx_dmic1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[7].num_kcontrols = (1 as i32);
__init[8].id = (((2 as i32)) as u32);
__init[8].name = ((b"TX DMIC MUX2\0".as_ptr()) as *const u8);
__init[8].reg = ((1 as i32)).wrapping_neg();
__init[8].mask = (((1 as i32)) as u32);
__init[8].shift = (0 as u8);
__init[8].on_val = (((1 as i32)) as u32);
__init[8].off_val = (0 as u32);
__init[8].kcontrol_news = (((((&raw const (tx_dmic2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[8].num_kcontrols = (1 as i32);
__init[9].id = (((2 as i32)) as u32);
__init[9].name = ((b"TX DMIC MUX3\0".as_ptr()) as *const u8);
__init[9].reg = ((1 as i32)).wrapping_neg();
__init[9].mask = (((1 as i32)) as u32);
__init[9].shift = (0 as u8);
__init[9].on_val = (((1 as i32)) as u32);
__init[9].off_val = (0 as u32);
__init[9].kcontrol_news = (((((&raw const (tx_dmic3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[9].num_kcontrols = (1 as i32);
__init[10].id = (((2 as i32)) as u32);
__init[10].name = ((b"TX DMIC MUX4\0".as_ptr()) as *const u8);
__init[10].reg = ((1 as i32)).wrapping_neg();
__init[10].mask = (((1 as i32)) as u32);
__init[10].shift = (0 as u8);
__init[10].on_val = (((1 as i32)) as u32);
__init[10].off_val = (0 as u32);
__init[10].kcontrol_news = (((((&raw const (tx_dmic4_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[10].num_kcontrols = (1 as i32);
__init[11].id = (((2 as i32)) as u32);
__init[11].name = ((b"TX DMIC MUX5\0".as_ptr()) as *const u8);
__init[11].reg = ((1 as i32)).wrapping_neg();
__init[11].mask = (((1 as i32)) as u32);
__init[11].shift = (0 as u8);
__init[11].on_val = (((1 as i32)) as u32);
__init[11].off_val = (0 as u32);
__init[11].kcontrol_news = (((((&raw const (tx_dmic5_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[11].num_kcontrols = (1 as i32);
__init[12].id = (((2 as i32)) as u32);
__init[12].name = ((b"TX DMIC MUX6\0".as_ptr()) as *const u8);
__init[12].reg = ((1 as i32)).wrapping_neg();
__init[12].mask = (((1 as i32)) as u32);
__init[12].shift = (0 as u8);
__init[12].on_val = (((1 as i32)) as u32);
__init[12].off_val = (0 as u32);
__init[12].kcontrol_news = (((((&raw const (tx_dmic6_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[12].num_kcontrols = (1 as i32);
__init[13].id = (((2 as i32)) as u32);
__init[13].name = ((b"TX DMIC MUX7\0".as_ptr()) as *const u8);
__init[13].reg = ((1 as i32)).wrapping_neg();
__init[13].mask = (((1 as i32)) as u32);
__init[13].shift = (0 as u8);
__init[13].on_val = (((1 as i32)) as u32);
__init[13].off_val = (0 as u32);
__init[13].kcontrol_news = (((((&raw const (tx_dmic7_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[13].num_kcontrols = (1 as i32);
__init[14].id = (((2 as i32)) as u32);
__init[14].name = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[14].reg = ((1 as i32)).wrapping_neg();
__init[14].mask = (((1 as i32)) as u32);
__init[14].shift = (0 as u8);
__init[14].on_val = (((1 as i32)) as u32);
__init[14].off_val = (0 as u32);
__init[14].kcontrol_news = (((((&raw const (tx_smic0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[14].num_kcontrols = (1 as i32);
__init[15].id = (((2 as i32)) as u32);
__init[15].name = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[15].reg = ((1 as i32)).wrapping_neg();
__init[15].mask = (((1 as i32)) as u32);
__init[15].shift = (0 as u8);
__init[15].on_val = (((1 as i32)) as u32);
__init[15].off_val = (0 as u32);
__init[15].kcontrol_news = (((((&raw const (tx_smic1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[15].num_kcontrols = (1 as i32);
__init[16].id = (((2 as i32)) as u32);
__init[16].name = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[16].reg = ((1 as i32)).wrapping_neg();
__init[16].mask = (((1 as i32)) as u32);
__init[16].shift = (0 as u8);
__init[16].on_val = (((1 as i32)) as u32);
__init[16].off_val = (0 as u32);
__init[16].kcontrol_news = (((((&raw const (tx_smic2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[16].num_kcontrols = (1 as i32);
__init[17].id = (((2 as i32)) as u32);
__init[17].name = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[17].reg = ((1 as i32)).wrapping_neg();
__init[17].mask = (((1 as i32)) as u32);
__init[17].shift = (0 as u8);
__init[17].on_val = (((1 as i32)) as u32);
__init[17].off_val = (0 as u32);
__init[17].kcontrol_news = (((((&raw const (tx_smic3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[17].num_kcontrols = (1 as i32);
__init[18].id = (((2 as i32)) as u32);
__init[18].name = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[18].reg = ((1 as i32)).wrapping_neg();
__init[18].mask = (((1 as i32)) as u32);
__init[18].shift = (0 as u8);
__init[18].on_val = (((1 as i32)) as u32);
__init[18].off_val = (0 as u32);
__init[18].kcontrol_news = (((((&raw const (tx_smic4_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[18].num_kcontrols = (1 as i32);
__init[19].id = (((2 as i32)) as u32);
__init[19].name = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[19].reg = ((1 as i32)).wrapping_neg();
__init[19].mask = (((1 as i32)) as u32);
__init[19].shift = (0 as u8);
__init[19].on_val = (((1 as i32)) as u32);
__init[19].off_val = (0 as u32);
__init[19].kcontrol_news = (((((&raw const (tx_smic5_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[19].num_kcontrols = (1 as i32);
__init[20].id = (((2 as i32)) as u32);
__init[20].name = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[20].reg = ((1 as i32)).wrapping_neg();
__init[20].mask = (((1 as i32)) as u32);
__init[20].shift = (0 as u8);
__init[20].on_val = (((1 as i32)) as u32);
__init[20].off_val = (0 as u32);
__init[20].kcontrol_news = (((((&raw const (tx_smic6_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[20].num_kcontrols = (1 as i32);
__init[21].id = (((2 as i32)) as u32);
__init[21].name = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[21].reg = ((1 as i32)).wrapping_neg();
__init[21].mask = (((1 as i32)) as u32);
__init[21].shift = (0 as u8);
__init[21].on_val = (((1 as i32)) as u32);
__init[21].off_val = (0 as u32);
__init[21].kcontrol_news = (((((&raw const (tx_smic7_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[21].num_kcontrols = (1 as i32);
__init[22].id = (((20 as i32)) as u32);
__init[22].name = ((b"TX MIC BIAS1\0".as_ptr()) as *const u8);
__init[22].reg = ((1 as i32)).wrapping_neg();
__init[22].mask = (((1 as i32)) as u32);
__init[22].shift = (0 as u8);
__init[22].on_val = (((1 as i32)) as u32);
__init[22].off_val = (0 as u32);
__init[22].event = Some(lpass_cdc_tx_macro_enable_micbias);
__init[22].event_flags = (((9 as i32)) as u16);
__init[23].id = (((9 as i32)) as u32);
__init[23].name = ((b"TX DMIC0\0".as_ptr()) as *const u8);
__init[23].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[23].reg = ((1 as i32)).wrapping_neg();
__init[23].mask = (((1 as i32)) as u32);
__init[23].shift = (0 as u8);
__init[23].on_val = (((1 as i32)) as u32);
__init[23].off_val = (0 as u32);
__init[24].id = (((9 as i32)) as u32);
__init[24].name = ((b"TX DMIC1\0".as_ptr()) as *const u8);
__init[24].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[24].reg = ((1 as i32)).wrapping_neg();
__init[24].mask = (((1 as i32)) as u32);
__init[24].shift = (0 as u8);
__init[24].on_val = (((1 as i32)) as u32);
__init[24].off_val = (0 as u32);
__init[25].id = (((9 as i32)) as u32);
__init[25].name = ((b"TX DMIC2\0".as_ptr()) as *const u8);
__init[25].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[25].reg = ((1 as i32)).wrapping_neg();
__init[25].mask = (((1 as i32)) as u32);
__init[25].shift = (0 as u8);
__init[25].on_val = (((1 as i32)) as u32);
__init[25].off_val = (0 as u32);
__init[26].id = (((9 as i32)) as u32);
__init[26].name = ((b"TX DMIC3\0".as_ptr()) as *const u8);
__init[26].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[26].reg = ((1 as i32)).wrapping_neg();
__init[26].mask = (((1 as i32)) as u32);
__init[26].shift = (0 as u8);
__init[26].on_val = (((1 as i32)) as u32);
__init[26].off_val = (0 as u32);
__init[27].id = (((9 as i32)) as u32);
__init[27].name = ((b"TX DMIC4\0".as_ptr()) as *const u8);
__init[27].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[27].reg = ((1 as i32)).wrapping_neg();
__init[27].mask = (((1 as i32)) as u32);
__init[27].shift = (0 as u8);
__init[27].on_val = (((1 as i32)) as u32);
__init[27].off_val = (0 as u32);
__init[28].id = (((9 as i32)) as u32);
__init[28].name = ((b"TX DMIC5\0".as_ptr()) as *const u8);
__init[28].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[28].reg = ((1 as i32)).wrapping_neg();
__init[28].mask = (((1 as i32)) as u32);
__init[28].shift = (0 as u8);
__init[28].on_val = (((1 as i32)) as u32);
__init[28].off_val = (0 as u32);
__init[29].id = (((9 as i32)) as u32);
__init[29].name = ((b"TX DMIC6\0".as_ptr()) as *const u8);
__init[29].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[29].reg = ((1 as i32)).wrapping_neg();
__init[29].mask = (((1 as i32)) as u32);
__init[29].shift = (0 as u8);
__init[29].on_val = (((1 as i32)) as u32);
__init[29].off_val = (0 as u32);
__init[30].id = (((9 as i32)) as u32);
__init[30].name = ((b"TX DMIC7\0".as_ptr()) as *const u8);
__init[30].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[30].reg = ((1 as i32)).wrapping_neg();
__init[30].mask = (((1 as i32)) as u32);
__init[30].shift = (0 as u8);
__init[30].on_val = (((1 as i32)) as u32);
__init[30].off_val = (0 as u32);
__init[31].id = (0 as u32);
__init[31].name = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[31].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[31].num_kcontrols = (0 as i32);
__init[31].reg = ((1 as i32)).wrapping_neg();
__init[32].id = (((2 as i32)) as u32);
__init[32].name = ((b"TX DEC0 MUX\0".as_ptr()) as *const u8);
__init[32].reg = ((1 as i32)).wrapping_neg();
__init[32].mask = (((1 as i32)) as u32);
__init[32].shift = (0 as u8);
__init[32].on_val = (((1 as i32)) as u32);
__init[32].off_val = (0 as u32);
__init[32].kcontrol_news = (((((&raw const (tx_dec0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[32].num_kcontrols = (1 as i32);
__init[32].event = Some(lpass_cdc_tx_macro_enable_dec);
__init[32].event_flags = (((15 as i32)) as u16);
__init[33].id = (((2 as i32)) as u32);
__init[33].name = ((b"TX DEC1 MUX\0".as_ptr()) as *const u8);
__init[33].reg = ((1 as i32)).wrapping_neg();
__init[33].mask = (((1 as i32)) as u32);
__init[33].shift = (((1 as i32)) as u8);
__init[33].on_val = (((1 as i32)) as u32);
__init[33].off_val = (0 as u32);
__init[33].kcontrol_news = (((((&raw const (tx_dec1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[33].num_kcontrols = (1 as i32);
__init[33].event = Some(lpass_cdc_tx_macro_enable_dec);
__init[33].event_flags = (((15 as i32)) as u16);
__init[34].id = (((2 as i32)) as u32);
__init[34].name = ((b"TX DEC2 MUX\0".as_ptr()) as *const u8);
__init[34].reg = ((1 as i32)).wrapping_neg();
__init[34].mask = (((1 as i32)) as u32);
__init[34].shift = (((2 as i32)) as u8);
__init[34].on_val = (((1 as i32)) as u32);
__init[34].off_val = (0 as u32);
__init[34].kcontrol_news = (((((&raw const (tx_dec2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[34].num_kcontrols = (1 as i32);
__init[34].event = Some(lpass_cdc_tx_macro_enable_dec);
__init[34].event_flags = (((15 as i32)) as u16);
__init[35].id = (((2 as i32)) as u32);
__init[35].name = ((b"TX DEC3 MUX\0".as_ptr()) as *const u8);
__init[35].reg = ((1 as i32)).wrapping_neg();
__init[35].mask = (((1 as i32)) as u32);
__init[35].shift = (((3 as i32)) as u8);
__init[35].on_val = (((1 as i32)) as u32);
__init[35].off_val = (0 as u32);
__init[35].kcontrol_news = (((((&raw const (tx_dec3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[35].num_kcontrols = (1 as i32);
__init[35].event = Some(lpass_cdc_tx_macro_enable_dec);
__init[35].event_flags = (((15 as i32)) as u16);
__init[36].id = (((2 as i32)) as u32);
__init[36].name = ((b"TX DEC4 MUX\0".as_ptr()) as *const u8);
__init[36].reg = ((1 as i32)).wrapping_neg();
__init[36].mask = (((1 as i32)) as u32);
__init[36].shift = (((4 as i32)) as u8);
__init[36].on_val = (((1 as i32)) as u32);
__init[36].off_val = (0 as u32);
__init[36].kcontrol_news = (((((&raw const (tx_dec4_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[36].num_kcontrols = (1 as i32);
__init[36].event = Some(lpass_cdc_tx_macro_enable_dec);
__init[36].event_flags = (((15 as i32)) as u16);
__init[37].id = (((2 as i32)) as u32);
__init[37].name = ((b"TX DEC5 MUX\0".as_ptr()) as *const u8);
__init[37].reg = ((1 as i32)).wrapping_neg();
__init[37].mask = (((1 as i32)) as u32);
__init[37].shift = (((5 as i32)) as u8);
__init[37].on_val = (((1 as i32)) as u32);
__init[37].off_val = (0 as u32);
__init[37].kcontrol_news = (((((&raw const (tx_dec5_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[37].num_kcontrols = (1 as i32);
__init[37].event = Some(lpass_cdc_tx_macro_enable_dec);
__init[37].event_flags = (((15 as i32)) as u16);
__init[38].id = (((2 as i32)) as u32);
__init[38].name = ((b"TX DEC6 MUX\0".as_ptr()) as *const u8);
__init[38].reg = ((1 as i32)).wrapping_neg();
__init[38].mask = (((1 as i32)) as u32);
__init[38].shift = (((6 as i32)) as u8);
__init[38].on_val = (((1 as i32)) as u32);
__init[38].off_val = (0 as u32);
__init[38].kcontrol_news = (((((&raw const (tx_dec6_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[38].num_kcontrols = (1 as i32);
__init[38].event = Some(lpass_cdc_tx_macro_enable_dec);
__init[38].event_flags = (((15 as i32)) as u16);
__init[39].id = (((2 as i32)) as u32);
__init[39].name = ((b"TX DEC7 MUX\0".as_ptr()) as *const u8);
__init[39].reg = ((1 as i32)).wrapping_neg();
__init[39].mask = (((1 as i32)) as u32);
__init[39].shift = (((7 as i32)) as u8);
__init[39].on_val = (((1 as i32)) as u32);
__init[39].off_val = (0 as u32);
__init[39].kcontrol_news = (((((&raw const (tx_dec7_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[39].num_kcontrols = (1 as i32);
__init[39].event = Some(lpass_cdc_tx_macro_enable_dec);
__init[39].event_flags = (((15 as i32)) as u16);
__init[40].id = (((20 as i32)) as u32);
__init[40].name = ((b"TX_MCLK\0".as_ptr()) as *const u8);
__init[40].reg = ((1 as i32)).wrapping_neg();
__init[40].mask = (((1 as i32)) as u32);
__init[40].shift = (0 as u8);
__init[40].on_val = (((1 as i32)) as u32);
__init[40].off_val = (0 as u32);
__init[40].event = Some(lpass_cdc_tx_macro_mclk_event);
__init[40].event_flags = (((9 as i32)) as u16);
__init[40].subseq = (0 as i32);
__init } };
    pub static tx_audio_map: [snd_soc_dapm_route; 214] = unsafe { { let mut __init: [snd_soc_dapm_route; 214] = core::mem::zeroed();
__init[0].sink = ((b"TX_AIF1 CAP\0".as_ptr()) as *const u8);
__init[0].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[0].source = ((b"TX_MCLK\0".as_ptr()) as *const u8);
__init[1].sink = ((b"TX_AIF2 CAP\0".as_ptr()) as *const u8);
__init[1].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[1].source = ((b"TX_MCLK\0".as_ptr()) as *const u8);
__init[2].sink = ((b"TX_AIF3 CAP\0".as_ptr()) as *const u8);
__init[2].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[2].source = ((b"TX_MCLK\0".as_ptr()) as *const u8);
__init[3].sink = ((b"TX_AIF1 CAP\0".as_ptr()) as *const u8);
__init[3].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[3].source = ((b"TX_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[4].sink = ((b"TX_AIF2 CAP\0".as_ptr()) as *const u8);
__init[4].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[4].source = ((b"TX_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[5].sink = ((b"TX_AIF3 CAP\0".as_ptr()) as *const u8);
__init[5].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[5].source = ((b"TX_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[6].sink = ((b"TX_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[6].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[6].source = ((b"TX DEC0 MUX\0".as_ptr()) as *const u8);
__init[7].sink = ((b"TX_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[7].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[7].source = ((b"TX DEC1 MUX\0".as_ptr()) as *const u8);
__init[8].sink = ((b"TX_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[8].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[8].source = ((b"TX DEC2 MUX\0".as_ptr()) as *const u8);
__init[9].sink = ((b"TX_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[9].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[9].source = ((b"TX DEC3 MUX\0".as_ptr()) as *const u8);
__init[10].sink = ((b"TX_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[10].control = ((b"DEC4\0".as_ptr()) as *const u8);
__init[10].source = ((b"TX DEC4 MUX\0".as_ptr()) as *const u8);
__init[11].sink = ((b"TX_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[11].control = ((b"DEC5\0".as_ptr()) as *const u8);
__init[11].source = ((b"TX DEC5 MUX\0".as_ptr()) as *const u8);
__init[12].sink = ((b"TX_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[12].control = ((b"DEC6\0".as_ptr()) as *const u8);
__init[12].source = ((b"TX DEC6 MUX\0".as_ptr()) as *const u8);
__init[13].sink = ((b"TX_AIF1_CAP Mixer\0".as_ptr()) as *const u8);
__init[13].control = ((b"DEC7\0".as_ptr()) as *const u8);
__init[13].source = ((b"TX DEC7 MUX\0".as_ptr()) as *const u8);
__init[14].sink = ((b"TX_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[14].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[14].source = ((b"TX DEC0 MUX\0".as_ptr()) as *const u8);
__init[15].sink = ((b"TX_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[15].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[15].source = ((b"TX DEC1 MUX\0".as_ptr()) as *const u8);
__init[16].sink = ((b"TX_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[16].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[16].source = ((b"TX DEC2 MUX\0".as_ptr()) as *const u8);
__init[17].sink = ((b"TX_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[17].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[17].source = ((b"TX DEC3 MUX\0".as_ptr()) as *const u8);
__init[18].sink = ((b"TX_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[18].control = ((b"DEC4\0".as_ptr()) as *const u8);
__init[18].source = ((b"TX DEC4 MUX\0".as_ptr()) as *const u8);
__init[19].sink = ((b"TX_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[19].control = ((b"DEC5\0".as_ptr()) as *const u8);
__init[19].source = ((b"TX DEC5 MUX\0".as_ptr()) as *const u8);
__init[20].sink = ((b"TX_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[20].control = ((b"DEC6\0".as_ptr()) as *const u8);
__init[20].source = ((b"TX DEC6 MUX\0".as_ptr()) as *const u8);
__init[21].sink = ((b"TX_AIF2_CAP Mixer\0".as_ptr()) as *const u8);
__init[21].control = ((b"DEC7\0".as_ptr()) as *const u8);
__init[21].source = ((b"TX DEC7 MUX\0".as_ptr()) as *const u8);
__init[22].sink = ((b"TX_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[22].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[22].source = ((b"TX DEC0 MUX\0".as_ptr()) as *const u8);
__init[23].sink = ((b"TX_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[23].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[23].source = ((b"TX DEC1 MUX\0".as_ptr()) as *const u8);
__init[24].sink = ((b"TX_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[24].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[24].source = ((b"TX DEC2 MUX\0".as_ptr()) as *const u8);
__init[25].sink = ((b"TX_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[25].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[25].source = ((b"TX DEC3 MUX\0".as_ptr()) as *const u8);
__init[26].sink = ((b"TX_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[26].control = ((b"DEC4\0".as_ptr()) as *const u8);
__init[26].source = ((b"TX DEC4 MUX\0".as_ptr()) as *const u8);
__init[27].sink = ((b"TX_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[27].control = ((b"DEC5\0".as_ptr()) as *const u8);
__init[27].source = ((b"TX DEC5 MUX\0".as_ptr()) as *const u8);
__init[28].sink = ((b"TX_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[28].control = ((b"DEC6\0".as_ptr()) as *const u8);
__init[28].source = ((b"TX DEC6 MUX\0".as_ptr()) as *const u8);
__init[29].sink = ((b"TX_AIF3_CAP Mixer\0".as_ptr()) as *const u8);
__init[29].control = ((b"DEC7\0".as_ptr()) as *const u8);
__init[29].source = ((b"TX DEC7 MUX\0".as_ptr()) as *const u8);
__init[30].sink = ((b"TX DEC0 MUX\0".as_ptr()) as *const u8);
__init[30].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[30].source = ((b"TX_MCLK\0".as_ptr()) as *const u8);
__init[31].sink = ((b"TX DEC1 MUX\0".as_ptr()) as *const u8);
__init[31].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[31].source = ((b"TX_MCLK\0".as_ptr()) as *const u8);
__init[32].sink = ((b"TX DEC2 MUX\0".as_ptr()) as *const u8);
__init[32].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[32].source = ((b"TX_MCLK\0".as_ptr()) as *const u8);
__init[33].sink = ((b"TX DEC3 MUX\0".as_ptr()) as *const u8);
__init[33].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[33].source = ((b"TX_MCLK\0".as_ptr()) as *const u8);
__init[34].sink = ((b"TX DEC4 MUX\0".as_ptr()) as *const u8);
__init[34].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[34].source = ((b"TX_MCLK\0".as_ptr()) as *const u8);
__init[35].sink = ((b"TX DEC5 MUX\0".as_ptr()) as *const u8);
__init[35].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[35].source = ((b"TX_MCLK\0".as_ptr()) as *const u8);
__init[36].sink = ((b"TX DEC6 MUX\0".as_ptr()) as *const u8);
__init[36].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[36].source = ((b"TX_MCLK\0".as_ptr()) as *const u8);
__init[37].sink = ((b"TX DEC7 MUX\0".as_ptr()) as *const u8);
__init[37].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[37].source = ((b"TX_MCLK\0".as_ptr()) as *const u8);
__init[38].sink = ((b"TX DEC0 MUX\0".as_ptr()) as *const u8);
__init[38].control = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[38].source = ((b"TX DMIC MUX0\0".as_ptr()) as *const u8);
__init[39].sink = ((b"TX DMIC MUX0\0".as_ptr()) as *const u8);
__init[39].control = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[39].source = ((b"TX DMIC0\0".as_ptr()) as *const u8);
__init[40].sink = ((b"TX DMIC MUX0\0".as_ptr()) as *const u8);
__init[40].control = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[40].source = ((b"TX DMIC1\0".as_ptr()) as *const u8);
__init[41].sink = ((b"TX DMIC MUX0\0".as_ptr()) as *const u8);
__init[41].control = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[41].source = ((b"TX DMIC2\0".as_ptr()) as *const u8);
__init[42].sink = ((b"TX DMIC MUX0\0".as_ptr()) as *const u8);
__init[42].control = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[42].source = ((b"TX DMIC3\0".as_ptr()) as *const u8);
__init[43].sink = ((b"TX DMIC MUX0\0".as_ptr()) as *const u8);
__init[43].control = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[43].source = ((b"TX DMIC4\0".as_ptr()) as *const u8);
__init[44].sink = ((b"TX DMIC MUX0\0".as_ptr()) as *const u8);
__init[44].control = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[44].source = ((b"TX DMIC5\0".as_ptr()) as *const u8);
__init[45].sink = ((b"TX DMIC MUX0\0".as_ptr()) as *const u8);
__init[45].control = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[45].source = ((b"TX DMIC6\0".as_ptr()) as *const u8);
__init[46].sink = ((b"TX DMIC MUX0\0".as_ptr()) as *const u8);
__init[46].control = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[46].source = ((b"TX DMIC7\0".as_ptr()) as *const u8);
__init[47].sink = ((b"TX DEC0 MUX\0".as_ptr()) as *const u8);
__init[47].control = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[47].source = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[48].sink = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[48].control = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[48].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[49].sink = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[49].control = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[49].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[50].sink = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[50].control = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[50].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[51].sink = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[51].control = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[51].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[52].sink = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[52].control = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[52].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[53].sink = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[53].control = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[53].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[54].sink = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[54].control = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[54].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[55].sink = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[55].control = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[55].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[56].sink = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[56].control = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[56].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[57].sink = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[57].control = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[57].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[58].sink = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[58].control = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[58].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[59].sink = ((b"TX SMIC MUX0\0".as_ptr()) as *const u8);
__init[59].control = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init[59].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[60].sink = ((b"TX DEC1 MUX\0".as_ptr()) as *const u8);
__init[60].control = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[60].source = ((b"TX DMIC MUX1\0".as_ptr()) as *const u8);
__init[61].sink = ((b"TX DMIC MUX1\0".as_ptr()) as *const u8);
__init[61].control = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[61].source = ((b"TX DMIC0\0".as_ptr()) as *const u8);
__init[62].sink = ((b"TX DMIC MUX1\0".as_ptr()) as *const u8);
__init[62].control = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[62].source = ((b"TX DMIC1\0".as_ptr()) as *const u8);
__init[63].sink = ((b"TX DMIC MUX1\0".as_ptr()) as *const u8);
__init[63].control = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[63].source = ((b"TX DMIC2\0".as_ptr()) as *const u8);
__init[64].sink = ((b"TX DMIC MUX1\0".as_ptr()) as *const u8);
__init[64].control = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[64].source = ((b"TX DMIC3\0".as_ptr()) as *const u8);
__init[65].sink = ((b"TX DMIC MUX1\0".as_ptr()) as *const u8);
__init[65].control = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[65].source = ((b"TX DMIC4\0".as_ptr()) as *const u8);
__init[66].sink = ((b"TX DMIC MUX1\0".as_ptr()) as *const u8);
__init[66].control = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[66].source = ((b"TX DMIC5\0".as_ptr()) as *const u8);
__init[67].sink = ((b"TX DMIC MUX1\0".as_ptr()) as *const u8);
__init[67].control = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[67].source = ((b"TX DMIC6\0".as_ptr()) as *const u8);
__init[68].sink = ((b"TX DMIC MUX1\0".as_ptr()) as *const u8);
__init[68].control = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[68].source = ((b"TX DMIC7\0".as_ptr()) as *const u8);
__init[69].sink = ((b"TX DEC1 MUX\0".as_ptr()) as *const u8);
__init[69].control = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[69].source = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[70].sink = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[70].control = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[70].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[71].sink = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[71].control = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[71].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[72].sink = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[72].control = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[72].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[73].sink = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[73].control = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[73].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[74].sink = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[74].control = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[74].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[75].sink = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[75].control = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[75].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[76].sink = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[76].control = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[76].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[77].sink = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[77].control = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[77].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[78].sink = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[78].control = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[78].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[79].sink = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[79].control = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[79].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[80].sink = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[80].control = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[80].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[81].sink = ((b"TX SMIC MUX1\0".as_ptr()) as *const u8);
__init[81].control = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init[81].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[82].sink = ((b"TX DEC2 MUX\0".as_ptr()) as *const u8);
__init[82].control = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[82].source = ((b"TX DMIC MUX2\0".as_ptr()) as *const u8);
__init[83].sink = ((b"TX DMIC MUX2\0".as_ptr()) as *const u8);
__init[83].control = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[83].source = ((b"TX DMIC0\0".as_ptr()) as *const u8);
__init[84].sink = ((b"TX DMIC MUX2\0".as_ptr()) as *const u8);
__init[84].control = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[84].source = ((b"TX DMIC1\0".as_ptr()) as *const u8);
__init[85].sink = ((b"TX DMIC MUX2\0".as_ptr()) as *const u8);
__init[85].control = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[85].source = ((b"TX DMIC2\0".as_ptr()) as *const u8);
__init[86].sink = ((b"TX DMIC MUX2\0".as_ptr()) as *const u8);
__init[86].control = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[86].source = ((b"TX DMIC3\0".as_ptr()) as *const u8);
__init[87].sink = ((b"TX DMIC MUX2\0".as_ptr()) as *const u8);
__init[87].control = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[87].source = ((b"TX DMIC4\0".as_ptr()) as *const u8);
__init[88].sink = ((b"TX DMIC MUX2\0".as_ptr()) as *const u8);
__init[88].control = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[88].source = ((b"TX DMIC5\0".as_ptr()) as *const u8);
__init[89].sink = ((b"TX DMIC MUX2\0".as_ptr()) as *const u8);
__init[89].control = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[89].source = ((b"TX DMIC6\0".as_ptr()) as *const u8);
__init[90].sink = ((b"TX DMIC MUX2\0".as_ptr()) as *const u8);
__init[90].control = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[90].source = ((b"TX DMIC7\0".as_ptr()) as *const u8);
__init[91].sink = ((b"TX DEC2 MUX\0".as_ptr()) as *const u8);
__init[91].control = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[91].source = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[92].sink = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[92].control = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[92].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[93].sink = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[93].control = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[93].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[94].sink = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[94].control = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[94].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[95].sink = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[95].control = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[95].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[96].sink = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[96].control = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[96].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[97].sink = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[97].control = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[97].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[98].sink = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[98].control = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[98].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[99].sink = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[99].control = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[99].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[100].sink = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[100].control = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[100].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[101].sink = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[101].control = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[101].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[102].sink = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[102].control = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[102].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[103].sink = ((b"TX SMIC MUX2\0".as_ptr()) as *const u8);
__init[103].control = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init[103].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[104].sink = ((b"TX DEC3 MUX\0".as_ptr()) as *const u8);
__init[104].control = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[104].source = ((b"TX DMIC MUX3\0".as_ptr()) as *const u8);
__init[105].sink = ((b"TX DMIC MUX3\0".as_ptr()) as *const u8);
__init[105].control = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[105].source = ((b"TX DMIC0\0".as_ptr()) as *const u8);
__init[106].sink = ((b"TX DMIC MUX3\0".as_ptr()) as *const u8);
__init[106].control = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[106].source = ((b"TX DMIC1\0".as_ptr()) as *const u8);
__init[107].sink = ((b"TX DMIC MUX3\0".as_ptr()) as *const u8);
__init[107].control = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[107].source = ((b"TX DMIC2\0".as_ptr()) as *const u8);
__init[108].sink = ((b"TX DMIC MUX3\0".as_ptr()) as *const u8);
__init[108].control = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[108].source = ((b"TX DMIC3\0".as_ptr()) as *const u8);
__init[109].sink = ((b"TX DMIC MUX3\0".as_ptr()) as *const u8);
__init[109].control = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[109].source = ((b"TX DMIC4\0".as_ptr()) as *const u8);
__init[110].sink = ((b"TX DMIC MUX3\0".as_ptr()) as *const u8);
__init[110].control = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[110].source = ((b"TX DMIC5\0".as_ptr()) as *const u8);
__init[111].sink = ((b"TX DMIC MUX3\0".as_ptr()) as *const u8);
__init[111].control = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[111].source = ((b"TX DMIC6\0".as_ptr()) as *const u8);
__init[112].sink = ((b"TX DMIC MUX3\0".as_ptr()) as *const u8);
__init[112].control = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[112].source = ((b"TX DMIC7\0".as_ptr()) as *const u8);
__init[113].sink = ((b"TX DEC3 MUX\0".as_ptr()) as *const u8);
__init[113].control = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[113].source = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[114].sink = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[114].control = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[114].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[115].sink = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[115].control = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[115].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[116].sink = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[116].control = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[116].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[117].sink = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[117].control = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[117].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[118].sink = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[118].control = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[118].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[119].sink = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[119].control = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[119].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[120].sink = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[120].control = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[120].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[121].sink = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[121].control = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[121].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[122].sink = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[122].control = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[122].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[123].sink = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[123].control = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[123].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[124].sink = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[124].control = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[124].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[125].sink = ((b"TX SMIC MUX3\0".as_ptr()) as *const u8);
__init[125].control = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init[125].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[126].sink = ((b"TX DEC4 MUX\0".as_ptr()) as *const u8);
__init[126].control = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[126].source = ((b"TX DMIC MUX4\0".as_ptr()) as *const u8);
__init[127].sink = ((b"TX DMIC MUX4\0".as_ptr()) as *const u8);
__init[127].control = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[127].source = ((b"TX DMIC0\0".as_ptr()) as *const u8);
__init[128].sink = ((b"TX DMIC MUX4\0".as_ptr()) as *const u8);
__init[128].control = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[128].source = ((b"TX DMIC1\0".as_ptr()) as *const u8);
__init[129].sink = ((b"TX DMIC MUX4\0".as_ptr()) as *const u8);
__init[129].control = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[129].source = ((b"TX DMIC2\0".as_ptr()) as *const u8);
__init[130].sink = ((b"TX DMIC MUX4\0".as_ptr()) as *const u8);
__init[130].control = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[130].source = ((b"TX DMIC3\0".as_ptr()) as *const u8);
__init[131].sink = ((b"TX DMIC MUX4\0".as_ptr()) as *const u8);
__init[131].control = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[131].source = ((b"TX DMIC4\0".as_ptr()) as *const u8);
__init[132].sink = ((b"TX DMIC MUX4\0".as_ptr()) as *const u8);
__init[132].control = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[132].source = ((b"TX DMIC5\0".as_ptr()) as *const u8);
__init[133].sink = ((b"TX DMIC MUX4\0".as_ptr()) as *const u8);
__init[133].control = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[133].source = ((b"TX DMIC6\0".as_ptr()) as *const u8);
__init[134].sink = ((b"TX DMIC MUX4\0".as_ptr()) as *const u8);
__init[134].control = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[134].source = ((b"TX DMIC7\0".as_ptr()) as *const u8);
__init[135].sink = ((b"TX DEC4 MUX\0".as_ptr()) as *const u8);
__init[135].control = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[135].source = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[136].sink = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[136].control = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[136].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[137].sink = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[137].control = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[137].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[138].sink = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[138].control = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[138].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[139].sink = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[139].control = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[139].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[140].sink = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[140].control = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[140].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[141].sink = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[141].control = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[141].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[142].sink = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[142].control = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[142].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[143].sink = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[143].control = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[143].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[144].sink = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[144].control = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[144].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[145].sink = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[145].control = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[145].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[146].sink = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[146].control = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[146].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[147].sink = ((b"TX SMIC MUX4\0".as_ptr()) as *const u8);
__init[147].control = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init[147].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[148].sink = ((b"TX DEC5 MUX\0".as_ptr()) as *const u8);
__init[148].control = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[148].source = ((b"TX DMIC MUX5\0".as_ptr()) as *const u8);
__init[149].sink = ((b"TX DMIC MUX5\0".as_ptr()) as *const u8);
__init[149].control = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[149].source = ((b"TX DMIC0\0".as_ptr()) as *const u8);
__init[150].sink = ((b"TX DMIC MUX5\0".as_ptr()) as *const u8);
__init[150].control = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[150].source = ((b"TX DMIC1\0".as_ptr()) as *const u8);
__init[151].sink = ((b"TX DMIC MUX5\0".as_ptr()) as *const u8);
__init[151].control = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[151].source = ((b"TX DMIC2\0".as_ptr()) as *const u8);
__init[152].sink = ((b"TX DMIC MUX5\0".as_ptr()) as *const u8);
__init[152].control = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[152].source = ((b"TX DMIC3\0".as_ptr()) as *const u8);
__init[153].sink = ((b"TX DMIC MUX5\0".as_ptr()) as *const u8);
__init[153].control = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[153].source = ((b"TX DMIC4\0".as_ptr()) as *const u8);
__init[154].sink = ((b"TX DMIC MUX5\0".as_ptr()) as *const u8);
__init[154].control = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[154].source = ((b"TX DMIC5\0".as_ptr()) as *const u8);
__init[155].sink = ((b"TX DMIC MUX5\0".as_ptr()) as *const u8);
__init[155].control = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[155].source = ((b"TX DMIC6\0".as_ptr()) as *const u8);
__init[156].sink = ((b"TX DMIC MUX5\0".as_ptr()) as *const u8);
__init[156].control = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[156].source = ((b"TX DMIC7\0".as_ptr()) as *const u8);
__init[157].sink = ((b"TX DEC5 MUX\0".as_ptr()) as *const u8);
__init[157].control = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[157].source = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[158].sink = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[158].control = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[158].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[159].sink = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[159].control = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[159].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[160].sink = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[160].control = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[160].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[161].sink = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[161].control = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[161].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[162].sink = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[162].control = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[162].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[163].sink = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[163].control = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[163].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[164].sink = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[164].control = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[164].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[165].sink = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[165].control = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[165].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[166].sink = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[166].control = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[166].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[167].sink = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[167].control = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[167].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[168].sink = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[168].control = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[168].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[169].sink = ((b"TX SMIC MUX5\0".as_ptr()) as *const u8);
__init[169].control = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init[169].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[170].sink = ((b"TX DEC6 MUX\0".as_ptr()) as *const u8);
__init[170].control = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[170].source = ((b"TX DMIC MUX6\0".as_ptr()) as *const u8);
__init[171].sink = ((b"TX DMIC MUX6\0".as_ptr()) as *const u8);
__init[171].control = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[171].source = ((b"TX DMIC0\0".as_ptr()) as *const u8);
__init[172].sink = ((b"TX DMIC MUX6\0".as_ptr()) as *const u8);
__init[172].control = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[172].source = ((b"TX DMIC1\0".as_ptr()) as *const u8);
__init[173].sink = ((b"TX DMIC MUX6\0".as_ptr()) as *const u8);
__init[173].control = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[173].source = ((b"TX DMIC2\0".as_ptr()) as *const u8);
__init[174].sink = ((b"TX DMIC MUX6\0".as_ptr()) as *const u8);
__init[174].control = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[174].source = ((b"TX DMIC3\0".as_ptr()) as *const u8);
__init[175].sink = ((b"TX DMIC MUX6\0".as_ptr()) as *const u8);
__init[175].control = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[175].source = ((b"TX DMIC4\0".as_ptr()) as *const u8);
__init[176].sink = ((b"TX DMIC MUX6\0".as_ptr()) as *const u8);
__init[176].control = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[176].source = ((b"TX DMIC5\0".as_ptr()) as *const u8);
__init[177].sink = ((b"TX DMIC MUX6\0".as_ptr()) as *const u8);
__init[177].control = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[177].source = ((b"TX DMIC6\0".as_ptr()) as *const u8);
__init[178].sink = ((b"TX DMIC MUX6\0".as_ptr()) as *const u8);
__init[178].control = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[178].source = ((b"TX DMIC7\0".as_ptr()) as *const u8);
__init[179].sink = ((b"TX DEC6 MUX\0".as_ptr()) as *const u8);
__init[179].control = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[179].source = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[180].sink = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[180].control = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[180].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[181].sink = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[181].control = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[181].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[182].sink = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[182].control = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[182].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[183].sink = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[183].control = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[183].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[184].sink = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[184].control = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[184].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[185].sink = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[185].control = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[185].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[186].sink = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[186].control = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[186].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[187].sink = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[187].control = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[187].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[188].sink = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[188].control = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[188].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[189].sink = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[189].control = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[189].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[190].sink = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[190].control = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[190].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[191].sink = ((b"TX SMIC MUX6\0".as_ptr()) as *const u8);
__init[191].control = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init[191].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[192].sink = ((b"TX DEC7 MUX\0".as_ptr()) as *const u8);
__init[192].control = ((b"MSM_DMIC\0".as_ptr()) as *const u8);
__init[192].source = ((b"TX DMIC MUX7\0".as_ptr()) as *const u8);
__init[193].sink = ((b"TX DMIC MUX7\0".as_ptr()) as *const u8);
__init[193].control = ((b"DMIC0\0".as_ptr()) as *const u8);
__init[193].source = ((b"TX DMIC0\0".as_ptr()) as *const u8);
__init[194].sink = ((b"TX DMIC MUX7\0".as_ptr()) as *const u8);
__init[194].control = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[194].source = ((b"TX DMIC1\0".as_ptr()) as *const u8);
__init[195].sink = ((b"TX DMIC MUX7\0".as_ptr()) as *const u8);
__init[195].control = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[195].source = ((b"TX DMIC2\0".as_ptr()) as *const u8);
__init[196].sink = ((b"TX DMIC MUX7\0".as_ptr()) as *const u8);
__init[196].control = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[196].source = ((b"TX DMIC3\0".as_ptr()) as *const u8);
__init[197].sink = ((b"TX DMIC MUX7\0".as_ptr()) as *const u8);
__init[197].control = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[197].source = ((b"TX DMIC4\0".as_ptr()) as *const u8);
__init[198].sink = ((b"TX DMIC MUX7\0".as_ptr()) as *const u8);
__init[198].control = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[198].source = ((b"TX DMIC5\0".as_ptr()) as *const u8);
__init[199].sink = ((b"TX DMIC MUX7\0".as_ptr()) as *const u8);
__init[199].control = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[199].source = ((b"TX DMIC6\0".as_ptr()) as *const u8);
__init[200].sink = ((b"TX DMIC MUX7\0".as_ptr()) as *const u8);
__init[200].control = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[200].source = ((b"TX DMIC7\0".as_ptr()) as *const u8);
__init[201].sink = ((b"TX DEC7 MUX\0".as_ptr()) as *const u8);
__init[201].control = ((b"SWR_MIC\0".as_ptr()) as *const u8);
__init[201].source = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[202].sink = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[202].control = ((b"SWR_MIC0\0".as_ptr()) as *const u8);
__init[202].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[203].sink = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[203].control = ((b"SWR_MIC1\0".as_ptr()) as *const u8);
__init[203].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[204].sink = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[204].control = ((b"SWR_MIC2\0".as_ptr()) as *const u8);
__init[204].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[205].sink = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[205].control = ((b"SWR_MIC3\0".as_ptr()) as *const u8);
__init[205].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[206].sink = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[206].control = ((b"SWR_MIC4\0".as_ptr()) as *const u8);
__init[206].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[207].sink = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[207].control = ((b"SWR_MIC5\0".as_ptr()) as *const u8);
__init[207].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[208].sink = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[208].control = ((b"SWR_MIC6\0".as_ptr()) as *const u8);
__init[208].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[209].sink = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[209].control = ((b"SWR_MIC7\0".as_ptr()) as *const u8);
__init[209].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[210].sink = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[210].control = ((b"SWR_MIC8\0".as_ptr()) as *const u8);
__init[210].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[211].sink = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[211].control = ((b"SWR_MIC9\0".as_ptr()) as *const u8);
__init[211].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[212].sink = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[212].control = ((b"SWR_MIC10\0".as_ptr()) as *const u8);
__init[212].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init[213].sink = ((b"TX SMIC MUX7\0".as_ptr()) as *const u8);
__init[213].control = ((b"SWR_MIC11\0".as_ptr()) as *const u8);
__init[213].source = ((b"TX SWR_INPUT\0".as_ptr()) as *const u8);
__init } };
    pub static mut __kforge_cl_24: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1036 as i32);
__init.rreg = (1036 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_25: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1164 as i32);
__init.rreg = (1164 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_26: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1292 as i32);
__init.rreg = (1292 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_27: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1420 as i32);
__init.rreg = (1420 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_28: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1548 as i32);
__init.rreg = (1548 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_29: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1676 as i32);
__init.rreg = (1676 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_30: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1804 as i32);
__init.rreg = (1804 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_31: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1932 as i32);
__init.rreg = (1932 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_32: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_33: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_34: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static lpass_cdc_tx_macro_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 29]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 29]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"TX_DEC0 Volume\0".as_ptr()) as *const u8);
(*__p)[0].access = (((19 as i32)) as u32);
(*__p)[0].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_get_volsw);
(*__p)[0].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_24))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"TX_DEC1 Volume\0".as_ptr()) as *const u8);
(*__p)[1].access = (((19 as i32)) as u32);
(*__p)[1].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(snd_soc_get_volsw);
(*__p)[1].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_25))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"TX_DEC2 Volume\0".as_ptr()) as *const u8);
(*__p)[2].access = (((19 as i32)) as u32);
(*__p)[2].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(snd_soc_get_volsw);
(*__p)[2].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_26))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"TX_DEC3 Volume\0".as_ptr()) as *const u8);
(*__p)[3].access = (((19 as i32)) as u32);
(*__p)[3].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(snd_soc_get_volsw);
(*__p)[3].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_27))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"TX_DEC4 Volume\0".as_ptr()) as *const u8);
(*__p)[4].access = (((19 as i32)) as u32);
(*__p)[4].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[4].info = Some(snd_soc_info_volsw);
(*__p)[4].get = Some(snd_soc_get_volsw);
(*__p)[4].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_28))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"TX_DEC5 Volume\0".as_ptr()) as *const u8);
(*__p)[5].access = (((19 as i32)) as u32);
(*__p)[5].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[5].info = Some(snd_soc_info_volsw);
(*__p)[5].get = Some(snd_soc_get_volsw);
(*__p)[5].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_29))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"TX_DEC6 Volume\0".as_ptr()) as *const u8);
(*__p)[6].access = (((19 as i32)) as u32);
(*__p)[6].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[6].info = Some(snd_soc_info_volsw);
(*__p)[6].get = Some(snd_soc_get_volsw);
(*__p)[6].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_30))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"TX_DEC7 Volume\0".as_ptr()) as *const u8);
(*__p)[7].access = (((19 as i32)) as u32);
(*__p)[7].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[7].info = Some(snd_soc_info_volsw);
(*__p)[7].get = Some(snd_soc_get_volsw);
(*__p)[7].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_31))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[8].iface = (2 as i32);
(*__p)[8].name = ((b"DEC0 MODE\0".as_ptr()) as *const u8);
(*__p)[8].info = Some(snd_soc_info_enum_double);
(*__p)[8].get = Some(lpass_cdc_tx_macro_dec_mode_get);
(*__p)[8].put = Some(lpass_cdc_tx_macro_dec_mode_put);
*((&raw mut (*__p)[8].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (dec_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[9].iface = (2 as i32);
(*__p)[9].name = ((b"DEC1 MODE\0".as_ptr()) as *const u8);
(*__p)[9].info = Some(snd_soc_info_enum_double);
(*__p)[9].get = Some(lpass_cdc_tx_macro_dec_mode_get);
(*__p)[9].put = Some(lpass_cdc_tx_macro_dec_mode_put);
*((&raw mut (*__p)[9].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (dec_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[10].iface = (2 as i32);
(*__p)[10].name = ((b"DEC2 MODE\0".as_ptr()) as *const u8);
(*__p)[10].info = Some(snd_soc_info_enum_double);
(*__p)[10].get = Some(lpass_cdc_tx_macro_dec_mode_get);
(*__p)[10].put = Some(lpass_cdc_tx_macro_dec_mode_put);
*((&raw mut (*__p)[10].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (dec_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[11].iface = (2 as i32);
(*__p)[11].name = ((b"DEC3 MODE\0".as_ptr()) as *const u8);
(*__p)[11].info = Some(snd_soc_info_enum_double);
(*__p)[11].get = Some(lpass_cdc_tx_macro_dec_mode_get);
(*__p)[11].put = Some(lpass_cdc_tx_macro_dec_mode_put);
*((&raw mut (*__p)[11].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (dec_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[12].iface = (2 as i32);
(*__p)[12].name = ((b"DEC4 MODE\0".as_ptr()) as *const u8);
(*__p)[12].info = Some(snd_soc_info_enum_double);
(*__p)[12].get = Some(lpass_cdc_tx_macro_dec_mode_get);
(*__p)[12].put = Some(lpass_cdc_tx_macro_dec_mode_put);
*((&raw mut (*__p)[12].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (dec_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[13].iface = (2 as i32);
(*__p)[13].name = ((b"DEC5 MODE\0".as_ptr()) as *const u8);
(*__p)[13].info = Some(snd_soc_info_enum_double);
(*__p)[13].get = Some(lpass_cdc_tx_macro_dec_mode_get);
(*__p)[13].put = Some(lpass_cdc_tx_macro_dec_mode_put);
*((&raw mut (*__p)[13].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (dec_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[14].iface = (2 as i32);
(*__p)[14].name = ((b"DEC6 MODE\0".as_ptr()) as *const u8);
(*__p)[14].info = Some(snd_soc_info_enum_double);
(*__p)[14].get = Some(lpass_cdc_tx_macro_dec_mode_get);
(*__p)[14].put = Some(lpass_cdc_tx_macro_dec_mode_put);
*((&raw mut (*__p)[14].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (dec_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[15].iface = (2 as i32);
(*__p)[15].name = ((b"DEC7 MODE\0".as_ptr()) as *const u8);
(*__p)[15].info = Some(snd_soc_info_enum_double);
(*__p)[15].get = Some(lpass_cdc_tx_macro_dec_mode_get);
(*__p)[15].put = Some(lpass_cdc_tx_macro_dec_mode_put);
*((&raw mut (*__p)[15].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (dec_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[16].iface = (2 as i32);
(*__p)[16].name = ((b"TX0 HPF cut off\0".as_ptr()) as *const u8);
(*__p)[16].info = Some(snd_soc_info_enum_double);
(*__p)[16].get = Some(snd_soc_get_enum_double);
(*__p)[16].put = Some(snd_soc_put_enum_double);
*((&raw mut (*__p)[16].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (cf_dec0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[17].iface = (2 as i32);
(*__p)[17].name = ((b"TX1 HPF cut off\0".as_ptr()) as *const u8);
(*__p)[17].info = Some(snd_soc_info_enum_double);
(*__p)[17].get = Some(snd_soc_get_enum_double);
(*__p)[17].put = Some(snd_soc_put_enum_double);
*((&raw mut (*__p)[17].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (cf_dec1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[18].iface = (2 as i32);
(*__p)[18].name = ((b"TX2 HPF cut off\0".as_ptr()) as *const u8);
(*__p)[18].info = Some(snd_soc_info_enum_double);
(*__p)[18].get = Some(snd_soc_get_enum_double);
(*__p)[18].put = Some(snd_soc_put_enum_double);
*((&raw mut (*__p)[18].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (cf_dec2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[19].iface = (2 as i32);
(*__p)[19].name = ((b"TX3 HPF cut off\0".as_ptr()) as *const u8);
(*__p)[19].info = Some(snd_soc_info_enum_double);
(*__p)[19].get = Some(snd_soc_get_enum_double);
(*__p)[19].put = Some(snd_soc_put_enum_double);
*((&raw mut (*__p)[19].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (cf_dec3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[20].iface = (2 as i32);
(*__p)[20].name = ((b"TX4 HPF cut off\0".as_ptr()) as *const u8);
(*__p)[20].info = Some(snd_soc_info_enum_double);
(*__p)[20].get = Some(snd_soc_get_enum_double);
(*__p)[20].put = Some(snd_soc_put_enum_double);
*((&raw mut (*__p)[20].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (cf_dec4_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[21].iface = (2 as i32);
(*__p)[21].name = ((b"TX5 HPF cut off\0".as_ptr()) as *const u8);
(*__p)[21].info = Some(snd_soc_info_enum_double);
(*__p)[21].get = Some(snd_soc_get_enum_double);
(*__p)[21].put = Some(snd_soc_put_enum_double);
*((&raw mut (*__p)[21].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (cf_dec5_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[22].iface = (2 as i32);
(*__p)[22].name = ((b"TX6 HPF cut off\0".as_ptr()) as *const u8);
(*__p)[22].info = Some(snd_soc_info_enum_double);
(*__p)[22].get = Some(snd_soc_get_enum_double);
(*__p)[22].put = Some(snd_soc_put_enum_double);
*((&raw mut (*__p)[22].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (cf_dec6_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[23].iface = (2 as i32);
(*__p)[23].name = ((b"TX7 HPF cut off\0".as_ptr()) as *const u8);
(*__p)[23].info = Some(snd_soc_info_enum_double);
(*__p)[23].get = Some(snd_soc_get_enum_double);
(*__p)[23].put = Some(snd_soc_put_enum_double);
*((&raw mut (*__p)[23].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (cf_dec7_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[24].iface = (2 as i32);
(*__p)[24].name = ((b"DEC0_BCS Switch\0".as_ptr()) as *const u8);
(*__p)[24].info = Some(snd_soc_info_volsw);
(*__p)[24].get = Some(lpass_cdc_tx_macro_get_bcs);
(*__p)[24].put = Some(lpass_cdc_tx_macro_set_bcs);
*((&raw mut (*__p)[24].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_32))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[25].iface = (2 as i32);
(*__p)[25].name = ((b"TX_SWR_DMIC Enable\0".as_ptr()) as *const u8);
(*__p)[25].info = Some(snd_soc_info_volsw);
(*__p)[25].get = Some(lpass_cdc_tx_macro_swr_dmic_get);
(*__p)[25].put = Some(lpass_cdc_tx_macro_swr_dmic_put);
*((&raw mut (*__p)[25].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_33))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[26].iface = (2 as i32);
(*__p)[26].name = ((b"BCS Channel\0".as_ptr()) as *const u8);
(*__p)[26].info = Some(snd_soc_info_enum_double);
(*__p)[26].get = Some(lpass_cdc_tx_macro_bcs_ch_get);
(*__p)[26].put = Some(lpass_cdc_tx_macro_bcs_ch_put);
*((&raw mut (*__p)[26].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (bcs_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[27].iface = (2 as i32);
(*__p)[27].name = ((b"BCS CH_SEL\0".as_ptr()) as *const u8);
(*__p)[27].info = Some(snd_soc_info_enum_double);
(*__p)[27].get = Some(lpass_cdc_tx_macro_get_bcs_ch_sel);
(*__p)[27].put = Some(lpass_cdc_tx_macro_put_bcs_ch_sel);
*((&raw mut (*__p)[27].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (bcs_ch_sel_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[28].iface = (2 as i32);
(*__p)[28].name = ((b"DEC_GAIN_BYPASS Enable\0".as_ptr()) as *const u8);
(*__p)[28].info = Some(snd_soc_info_volsw);
(*__p)[28].get = Some(lpass_cdc_tx_macro_get_dec_gain_bypass);
(*__p)[28].put = Some(lpass_cdc_tx_macro_put_dec_gain_bypass);
*((&raw mut (*__p)[28].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_34))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_tx_macro_reg_init: [lpass_cdc_tx_macro_reg_mask_val; 1] = unsafe { { let mut __init: [lpass_cdc_tx_macro_reg_mask_val; 1] = core::mem::zeroed();
__init[0].reg = (((1068 as i32)) as u16);
__init[0].mask = (((63 as i32)) as u8);
__init[0].val = (((10 as i32)) as u8);
__init } };
    pub static lpass_cdc_tx_macro_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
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
__init[0].compatible[15] = 116u8;
__init[0].compatible[16] = 120u8;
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
    pub static mut lpass_cdc_tx_macro_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"lpass_cdc_tx_macro\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.pm = (((&raw const (lpass_cdc_dev_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (lpass_cdc_tx_macro_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(lpass_cdc_tx_macro_probe);
__init.remove = Some(lpass_cdc_tx_macro_remove);
__init } };
}
pub use __globals::g_lpass_cdc_tx_priv;
use __globals::tx_unmute_delay;
use __globals::__param_str_tx_unmute_delay;
use __globals::__param_tx_unmute_delay;
use __globals::digital_gain;
use __globals::bcs_ch_sel_mux_text;
use __globals::bcs_ch_sel_mux_enum;
use __globals::cf_text;
use __globals::cf_dec0_enum;
use __globals::cf_dec1_enum;
use __globals::cf_dec2_enum;
use __globals::cf_dec3_enum;
use __globals::cf_dec4_enum;
use __globals::cf_dec5_enum;
use __globals::cf_dec6_enum;
use __globals::cf_dec7_enum;
use __globals::lpass_cdc_tx_macro_dai_ops;
use __globals::lpass_cdc_tx_macro_dai;
use __globals::adc_mux_text;
use __globals::tx_dec0_enum;
use __globals::tx_dec0_mux;
use __globals::tx_dec1_enum;
use __globals::tx_dec1_mux;
use __globals::tx_dec2_enum;
use __globals::tx_dec2_mux;
use __globals::tx_dec3_enum;
use __globals::tx_dec3_mux;
use __globals::tx_dec4_enum;
use __globals::tx_dec4_mux;
use __globals::tx_dec5_enum;
use __globals::tx_dec5_mux;
use __globals::tx_dec6_enum;
use __globals::tx_dec6_mux;
use __globals::tx_dec7_enum;
use __globals::tx_dec7_mux;
use __globals::dmic_mux_text;
use __globals::tx_dmic0_enum;
use __globals::tx_dmic0_mux;
use __globals::tx_dmic1_enum;
use __globals::tx_dmic1_mux;
use __globals::tx_dmic2_enum;
use __globals::tx_dmic2_mux;
use __globals::tx_dmic3_enum;
use __globals::tx_dmic3_mux;
use __globals::tx_dmic4_enum;
use __globals::tx_dmic4_mux;
use __globals::tx_dmic5_enum;
use __globals::tx_dmic5_mux;
use __globals::tx_dmic6_enum;
use __globals::tx_dmic6_mux;
use __globals::tx_dmic7_enum;
use __globals::tx_dmic7_mux;
use __globals::smic_mux_text;
use __globals::tx_smic0_enum;
use __globals::tx_smic0_mux;
use __globals::tx_smic1_enum;
use __globals::tx_smic1_mux;
use __globals::tx_smic2_enum;
use __globals::tx_smic2_mux;
use __globals::tx_smic3_enum;
use __globals::tx_smic3_mux;
use __globals::tx_smic4_enum;
use __globals::tx_smic4_mux;
use __globals::tx_smic5_enum;
use __globals::tx_smic5_mux;
use __globals::tx_smic6_enum;
use __globals::tx_smic6_mux;
use __globals::tx_smic7_enum;
use __globals::tx_smic7_mux;
use __globals::dec_mode_mux_text;
use __globals::dec_mode_mux_enum;
use __globals::bcs_ch_enum_text;
use __globals::bcs_ch_enum;
use __globals::__kforge_cl_0;
use __globals::__kforge_cl_1;
use __globals::__kforge_cl_2;
use __globals::__kforge_cl_3;
use __globals::__kforge_cl_4;
use __globals::__kforge_cl_5;
use __globals::__kforge_cl_6;
use __globals::__kforge_cl_7;
use __globals::tx_aif1_cap_mixer;
use __globals::__kforge_cl_8;
use __globals::__kforge_cl_9;
use __globals::__kforge_cl_10;
use __globals::__kforge_cl_11;
use __globals::__kforge_cl_12;
use __globals::__kforge_cl_13;
use __globals::__kforge_cl_14;
use __globals::__kforge_cl_15;
use __globals::tx_aif2_cap_mixer;
use __globals::__kforge_cl_16;
use __globals::__kforge_cl_17;
use __globals::__kforge_cl_18;
use __globals::__kforge_cl_19;
use __globals::__kforge_cl_20;
use __globals::__kforge_cl_21;
use __globals::__kforge_cl_22;
use __globals::__kforge_cl_23;
use __globals::tx_aif3_cap_mixer;
use __globals::lpass_cdc_tx_macro_dapm_widgets;
use __globals::tx_audio_map;
use __globals::__kforge_cl_24;
use __globals::__kforge_cl_25;
use __globals::__kforge_cl_26;
use __globals::__kforge_cl_27;
use __globals::__kforge_cl_28;
use __globals::__kforge_cl_29;
use __globals::__kforge_cl_30;
use __globals::__kforge_cl_31;
use __globals::__kforge_cl_32;
use __globals::__kforge_cl_33;
use __globals::__kforge_cl_34;
use __globals::lpass_cdc_tx_macro_snd_controls;
use __globals::lpass_cdc_tx_macro_reg_init;
use __globals::lpass_cdc_tx_macro_dt_match;
use __globals::lpass_cdc_dev_pm_ops;
use __globals::lpass_cdc_tx_macro_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, lpass_cdc_tx_macro_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, lpass_cdc_tx_macro_driver_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_tx_macro_mute_hs: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_tx_macro_mute_hs ; .previous");

// source line 172
unsafe extern "C" fn lpass_cdc_tx_macro_wake_enable(mut tx_priv: *mut lpass_cdc_tx_macro_priv, mut wake_enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(tx_priv)).wlock)) as *mut mutex));
    if wake_enable {
        if (({ let __lp = ((&raw mut (*(tx_priv)).wlock_holders)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) == ((0 as i32))) {
            {  };
            pm_stay_awake((*(tx_priv)).dev);
        }
    } else {
        if (({ let __lp = ((&raw mut (*(tx_priv)).wlock_holders)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))) {
            {  };
            pm_relax((*(tx_priv)).dev);
        }
        if (((*(tx_priv)).wlock_holders) < ((0 as i32))) {
            (*(tx_priv)).wlock_holders = (0 as i32);
        }
    }
    mutex_unlock((((&raw mut (*(tx_priv)).wlock)) as *mut mutex));
    return ret;
}

// source line 195
unsafe extern "C" fn lpass_cdc_tx_macro_get_data(mut component: *mut snd_soc_component, mut tx_dev: *mut *mut device, mut tx_priv: *mut *mut lpass_cdc_tx_macro_priv, mut func_name: *const u8) -> bool {
    (*(tx_dev)) = lpass_cdc_get_device_ptr((*(component)).dev, (0 as u16));
    if (!(!((*(tx_dev))).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_get_data\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: null device for macro!\n\0".as_ptr()) as *const u8), func_name);
 };
            }
        }
        return ((0 as i32)) != 0;
    }
    (*(tx_priv)) = ((dev_get_drvdata((((*(tx_dev))) as *const device))) as *mut lpass_cdc_tx_macro_priv);
    if (!(!((*(tx_priv))).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_get_data\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: priv is null for macro!\n\0".as_ptr()) as *const u8), func_name);
 };
            }
        }
        return ((0 as i32)) != 0;
    }
    if (!(!((*((*(tx_priv)))).component).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_get_data\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: tx_priv->component not initialized!\n\0".as_ptr()) as *const u8), func_name);
 };
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 223
unsafe extern "C" fn lpass_cdc_tx_macro_mclk_enable(mut tx_priv: *mut lpass_cdc_tx_macro_priv, mut mclk_enable: bool) -> i32 {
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
    '__lbl_exit: {
        regmap = dev_get_regmap((*((*(tx_priv)).dev)).parent, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
        ret = (0 as i32);
        if ((regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(tx_priv)).dev) as *const device), ((b"%s: regmap is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {  };
        mutex_lock((((&raw mut (*(tx_priv)).mclk_lock)) as *mut mutex));
        if mclk_enable {
            ret = lpass_cdc_clk_rsc_request_clock((*(tx_priv)).dev, (0 as i32), (0 as i32), ((1 as i32)) != 0);
            if ((ret) < ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(tx_priv)).dev) as *const device), ((b"%s: request clock enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                    }
                }
                break '__lbl_exit;
            }
            lpass_cdc_clk_rsc_fs_gen_request((*(tx_priv)).dev, ((1 as i32)) != 0);
            regcache_mark_dirty(regmap);
            regcache_sync_region(regmap, (0 as u32), (((1960 as i32)) as u32));
            if (((*(tx_priv)).tx_mclk_users) == ((0 as i32))) {
                regmap_update_bits(regmap, (0 as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                regmap_update_bits(regmap, (((4 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            }
            { let __lp = ((&raw mut (*(tx_priv)).tx_mclk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if (((*(tx_priv)).tx_mclk_users) <= ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(tx_priv)).dev) as *const device), ((b"%s: clock already disabled\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                    }
                }
                (*(tx_priv)).tx_mclk_users = (0 as i32);
                break '__lbl_exit;
            }
            { let __lp = ((&raw mut (*(tx_priv)).tx_mclk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((*(tx_priv)).tx_mclk_users) == ((0 as i32))) {
                regmap_update_bits(regmap, (((4 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                regmap_update_bits(regmap, (0 as u32), (((1 as i32)) as u32), (0 as u32));
            }
            lpass_cdc_clk_rsc_fs_gen_request((*(tx_priv)).dev, ((0 as i32)) != 0);
            lpass_cdc_clk_rsc_request_clock((*(tx_priv)).dev, (0 as i32), (0 as i32), ((0 as i32)) != 0);
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(tx_priv)).mclk_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 294
unsafe extern "C" fn __lpass_cdc_tx_macro_mclk_enable(mut component: *mut snd_soc_component, mut enable: bool) -> i32 {
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"__lpass_cdc_tx_macro_mclk_enable\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    return lpass_cdc_tx_macro_mclk_enable(tx_priv, enable);
}

// source line 306
unsafe extern "C" fn lpass_cdc_tx_macro_mclk_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut ret: i32 = (0 as i32);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_mclk_event\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            ret = lpass_cdc_tx_macro_mclk_enable(tx_priv, ((1 as i32)) != 0);
            if (ret) != 0 {
                (*(tx_priv)).dapm_mclk_enable = ((0 as i32)) != 0;
            } else {
                (*(tx_priv)).dapm_mclk_enable = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (*(tx_priv)).dapm_mclk_enable {
                ret = lpass_cdc_tx_macro_mclk_enable(tx_priv, ((0 as i32)) != 0);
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_mclk_event\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(tx_priv)).dev) as *const device), ((b"%s: invalid DAPM event %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_mclk_event\0".as_ptr()) as *const u8), event);
 };
                }
            }
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 339
unsafe extern "C" fn lpass_cdc_tx_macro_event_handler(mut component: *mut snd_soc_component, mut event: u16, mut data: u32) -> i32 {
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut ret: i32 = (0 as i32);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_event_handler\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((((event) as i32)) as i128) {
        4 => '__kf_sw_1: {
            if (((!(pm_runtime_enabled(tx_dev)))) || ((!(pm_runtime_suspended(tx_dev))))) {
                ret = lpass_cdc_runtime_suspend(tx_dev);
                if (!((ret) != 0)) {
                    pm_runtime_disable(tx_dev);
                    pm_runtime_set_suspended(tx_dev);
                    pm_runtime_enable(tx_dev);
                }
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            lpass_cdc_rsc_clk_reset(tx_dev, (0 as i32));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            if (*(tx_priv)).bcs_clk_en {
                snd_soc_component_update_bits(component, (((1068 as i32)) as u32), (((64 as i32)) as u32), ((data) << (((6 as i32)) as u32)));
            }
            if (data) != 0 {
                (*(tx_priv)).hs_slow_insert_complete = ((1 as i32)) != 0;
            } else {
                (*(tx_priv)).hs_slow_insert_complete = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (0 as i32);
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 382
unsafe extern "C" fn is_amic_enabled(mut component: *mut snd_soc_component, mut decimator: i32) -> bool {
    let mut adc_mux_reg: u16 = (0 as u16);
    let mut ret: bool = ((0 as i32)) != 0;
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"is_amic_enabled\0".as_ptr()) as *const u8)))) {
        return ret;
    }
    adc_mux_reg = (((((260 as i32)).wrapping_add((((8 as i32)).wrapping_mul(decimator))))) as u16);
    if (((snd_soc_component_read(component, ((adc_mux_reg) as u32))) & ((((1 as i32)) as u32)))) != 0 {
        if (!((*(tx_priv)).swr_dmic_enable)) {
            return ((1 as i32)) != 0;
        }
    }
    return ret;
}

// source line 411
unsafe extern "C" fn is_msm_dmic_enabled(mut component: *mut snd_soc_component, mut decimator: i32) -> bool {
    let mut adc_mux_reg: u16 = (0 as u16);
    let mut ret: bool = ((0 as i32)) != 0;
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"is_msm_dmic_enabled\0".as_ptr()) as *const u8)))) {
        return ret;
    }
    adc_mux_reg = (((((260 as i32)).wrapping_add((((8 as i32)).wrapping_mul(decimator))))) as u16);
    if ((((snd_soc_component_read(component, ((adc_mux_reg) as u32))) & ((((3 as i32)) as u32)))) == ((0 as u32))) {
        return ((1 as i32)) != 0;
    }
    return ret;
}

// source line 431
unsafe extern "C" fn lpass_cdc_tx_macro_tx_hpf_corner_freq_callback(mut work: *mut work_struct) {
    let mut hpf_delayed_work: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut hpf_work: *mut hpf_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hpf_work);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut dec_cfg_reg: u16 = (0 as u16);
    let mut hpf_gate_reg: u16 = (0 as u16);
    let mut hpf_cut_off_freq: u8 = (0 as u8);
    let mut adc_reg: u16 = (0 as u16);
    let mut adc_n: u16 = (0 as u16);
    hpf_delayed_work = to_delayed_work(work);
    hpf_work = { {
}
(((((((hpf_delayed_work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hpf_work) };
    tx_priv = (*(hpf_work)).tx_priv;
    component = (*(tx_priv)).component;
    hpf_cut_off_freq = (*(hpf_work)).hpf_cut_off_freq;
    dec_cfg_reg = (((((1028 as i32)).wrapping_add((((128 as i32)).wrapping_mul((((*(hpf_work)).decimator) as i32)))))) as u16);
    hpf_gate_reg = (((((1048 as i32)).wrapping_add((((128 as i32)).wrapping_mul((((*(hpf_work)).decimator) as i32)))))) as u16);
    {  };
    if is_amic_enabled(component, (((*(hpf_work)).decimator) as i32)) {
        adc_reg = (((((256 as i32)).wrapping_add((((8 as i32)).wrapping_mul((((*(hpf_work)).decimator) as i32)))))) as u16);
        adc_n = ((((snd_soc_component_read(component, ((adc_reg) as u32))) & ((((15 as i32)) as u32)))) as u16);
        lpass_cdc_clear_amic_tx_hold((*(component)).dev, adc_n);
        snd_soc_component_update_bits(component, ((dec_cfg_reg) as u32), (((96 as i32)) as u32), ((((((hpf_cut_off_freq) as i32)) << (((5 as i32)) as u32))) as u32));
        snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((3 as i32)) as u32), (((2 as i32)) as u32));
        match (((*((((&raw mut (*(tx_priv)).pcm_rate)) as *mut i32)).wrapping_offset(((*(hpf_work)).decimator) as isize))) as i128) {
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
                usleep_range((((20 as i32)) as u64), (((40 as i32)) as u64));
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
    lpass_cdc_tx_macro_wake_enable(tx_priv, ((0 as i32)) != 0);
}

// source line 506
unsafe extern "C" fn lpass_cdc_tx_macro_mute_update_callback(mut work: *mut work_struct) {
    let mut tx_mute_dwork: *mut tx_mute_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_mute_work);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut delayed_work: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut tx_vol_ctl_reg: u16 = (0 as u16);
    let mut decimator: u8 = (0 as u8);
    delayed_work = to_delayed_work(work);
    tx_mute_dwork = { {
}
(((((((delayed_work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tx_mute_work) };
    tx_priv = (*(tx_mute_dwork)).tx_priv;
    component = (*(tx_priv)).component;
    decimator = (((*(tx_mute_dwork)).decimator) as u8);
    tx_vol_ctl_reg = (((((1024 as i32)).wrapping_add((((128 as i32)).wrapping_mul(((decimator) as i32)))))) as u16);
    snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((16 as i32)) as u32), (0 as u32));
    {  };
    lpass_cdc_tx_macro_wake_enable(tx_priv, ((0 as i32)) != 0);
}

// source line 530
unsafe extern "C" fn mute_stream_dec_unmute(mut work: *mut work_struct) {
    let mut unmute_delayed_work: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut tx_dec_unmute_work: *mut tx_dec_unmute_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_dec_unmute_work);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut dai_id: i32 = (0 as i32);
    let mut tx_mute_ctl_reg: u16 = (0 as u16);
    let mut dec_gain_reg: u16 = (0 as u16);
    let mut decimator: u32 = (0 as u32);
    unmute_delayed_work = to_delayed_work(work);
    tx_dec_unmute_work = { {
}
(((((((unmute_delayed_work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tx_dec_unmute_work) };
    tx_priv = (*(tx_dec_unmute_work)).tx_priv;
    component = (*(tx_priv)).component;
    dai_id = (*(tx_dec_unmute_work)).dai_id;
    {
        decimator = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = decimator; let __nv = (__old).wrapping_add(1); decimator = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((((((((&raw mut (*(tx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64), (((8 as i32)) as u64), ((decimator) as u64))) as u32); decimator = __v; __v }; ((decimator) < ((((8 as i32)) as u32))) }) { break '__kf_loop_1; }
            tx_mute_ctl_reg = (((((((1024 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
            snd_soc_component_update_bits(component, ((tx_mute_ctl_reg) as u32), (((16 as i32)) as u32), (0 as u32));
            { let __lp = ((((((&raw mut (*(tx_priv)).dec_ref_cnt)) as *mut i32)).wrapping_offset((decimator) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (*(tx_priv)).swr_dmic_gain_disable {
                dec_gain_reg = (((((((1032 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
                snd_soc_component_update_bits(component, ((dec_gain_reg) as u32), (((1 as i32)) as u32), (0 as u32));
            }
        }
    }
}

// source line 561
unsafe extern "C" fn lpass_cdc_tx_macro_put_dec_enum(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut e: *mut soc_enum = (((*(kcontrol)).private_value) as *mut soc_enum);
    let mut val: u32 = (0 as u32);
    let mut mic_sel_reg: u16 = (0 as u16);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_put_dec_enum\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    val = (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if ((val) > ((((*(e)).items).wrapping_sub((((1 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    match (((*(e)).reg) as i128) {
        256 => '__kf_sw_1: {
            mic_sel_reg = (((1028 as i32)) as u16);
            break '__kf_sw_1;
        },
        264 => '__kf_sw_1: {
            mic_sel_reg = (((1156 as i32)) as u16);
            break '__kf_sw_1;
        },
        272 => '__kf_sw_1: {
            mic_sel_reg = (((1284 as i32)) as u16);
            break '__kf_sw_1;
        },
        280 => '__kf_sw_1: {
            mic_sel_reg = (((1412 as i32)) as u16);
            break '__kf_sw_1;
        },
        288 => '__kf_sw_1: {
            mic_sel_reg = (((1540 as i32)) as u16);
            break '__kf_sw_1;
        },
        296 => '__kf_sw_1: {
            mic_sel_reg = (((1668 as i32)) as u16);
            break '__kf_sw_1;
        },
        304 => '__kf_sw_1: {
            mic_sel_reg = (((1796 as i32)) as u16);
            break '__kf_sw_1;
        },
        312 => '__kf_sw_1: {
            mic_sel_reg = (((1924 as i32)) as u16);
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_put_dec_enum\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: e->reg: 0x%x not expected\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_put_dec_enum\0".as_ptr()) as *const u8), (*(e)).reg);
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    if !(strnstr((*(widget)).name, ((b"SMIC\0".as_ptr()) as *const u8), strlen((*(widget)).name))).is_null() {
        if ((val) != ((0 as u32))) {
            if (!((*(tx_priv)).swr_dmic_enable)) {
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

// source line 639
unsafe extern "C" fn lpass_cdc_tx_macro_tx_mixer_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut mixer: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    let mut dai_id: u32 = (((*(widget)).shift) as u32);
    let mut dec_id: u32 = (*(mixer)).shift;
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_tx_mixer_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((generic_test_bit(((dec_id) as u64), (((((((((&raw mut (*(tx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32)) != 0 {
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as i64);
    } else {
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (0 as i64);
    }
    return (0 as i32);
}

// source line 663
unsafe extern "C" fn lpass_cdc_tx_macro_tx_mixer_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut update: *mut snd_soc_dapm_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_update);
    let mut mixer: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    let mut dai_id: u32 = (((*(widget)).shift) as u32);
    let mut dec_id: u32 = (*(mixer)).shift;
    let mut enable: u32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_tx_mixer_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (enable) != 0 {
        if (((generic_test_bit(((dec_id) as u64), (((((((((&raw mut (*(tx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32)) != 0 {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: channel is already enabled, dec_id = %d, dai_id = %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_tx_mixer_put\0".as_ptr()) as *const u8), dec_id, dai_id);
 };
        } else {
            set_bit(((dec_id) as i64), (((((((((&raw mut (*(tx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *mut u64));
            { let __lp = ((((((&raw mut (*(tx_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } else {
        if (!((((generic_test_bit(((dec_id) as u64), (((((((((&raw mut (*(tx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32)) != 0)) {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: channel is already disabled, dec_id = %d, dai_id = %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_tx_mixer_put\0".as_ptr()) as *const u8), dec_id, dai_id);
 };
        } else {
            { let __lp = ((((((&raw mut (*(tx_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            clear_bit(((dec_id) as i64), (((((((((&raw mut (*(tx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *mut u64));
        }
    }
    snd_soc_dapm_mixer_update_power((*(widget)).dapm, kcontrol, ((enable) as i32), update);
    return (0 as i32);
}

// source line 704
#[inline(always)]
unsafe extern "C" fn lpass_cdc_tx_macro_path_get(mut wname: *const u8, mut path_num: *mut u32) -> i32 {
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
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_path_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid widget name = %s\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_path_get\0".as_ptr()) as *const u8), widget_name) };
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
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_path_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: tx path index not found\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_path_get\0".as_ptr()) as *const u8)) };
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
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_path_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid tx path = %s\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_path_get\0".as_ptr()) as *const u8), w_name) };
}
 };
        }
    } // label: err
    kfree(((w_name) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 743
unsafe extern "C" fn tx_macro_hs_unmute_dwork(mut work: *mut work_struct) {
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut lpass_cdc_tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut delayed_work: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut tx_mute_ctl_reg: u16 = (0 as u16);
    let mut decimator: u16 = (0 as u16);
    let mut reg_val: u16 = (0 as u16);
    delayed_work = to_delayed_work(work);
    lpass_cdc_tx_priv = { {
}
(((((((delayed_work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lpass_cdc_tx_macro_priv) };
    component = (*(lpass_cdc_tx_priv)).component;
    {
        decimator = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = decimator; let __nv = (__old).wrapping_add(1); decimator = __nv; __old }; }
            if !({ { let __v: u16 = ((find_next_bit((((((((((&raw mut (*(lpass_cdc_tx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as *mut u64)) as *const u64), (((8 as i32)) as u64), ((decimator) as u64))) as u16); decimator = __v; __v }; ((((decimator) as i32)) < ((8 as i32))) }) { break '__kf_loop_1; }
            tx_mute_ctl_reg = (((((1024 as i32)).wrapping_add((((128 as i32)).wrapping_mul(((decimator) as i32)))))) as u16);
            snd_soc_component_update_bits(component, ((tx_mute_ctl_reg) as u32), (((16 as i32)) as u32), (((*((((&raw mut (*(lpass_cdc_tx_priv)).reg_before_mute)) as *mut u16)).wrapping_offset((decimator) as isize))) as u32));
            reg_val = ((snd_soc_component_read(component, ((tx_mute_ctl_reg) as u32))) as u16);
            { {
}
_dev_info((((*(lpass_cdc_tx_priv)).dev) as *const device), ((b"%s: decimator %d, the reg value after unmute is: %#x \n\0".as_ptr()) as *const u8), ((b"tx_macro_hs_unmute_dwork\0".as_ptr()) as *const u8), ((decimator) as i32), ((reg_val) as i32));
 };
        }
    }
}

// source line 768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_tx_macro_mute_hs() {
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut reg_val: u16 = (0 as u16);
    let mut __loc_tx_unmute_delay: i32 = (1200 as i32);
    let mut tx_mute_ctl_reg: u16 = (0 as u16);
    let mut decimator: u16 = (0 as u16);
    if (!(!(g_lpass_cdc_tx_priv).is_null())) {
        return;
    }
    component = (*(g_lpass_cdc_tx_priv)).component;
    {
        decimator = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = decimator; let __nv = (__old).wrapping_add(1); decimator = __nv; __old }; }
            if !({ { let __v: u16 = ((find_next_bit((((((((((&raw mut (*(g_lpass_cdc_tx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) as *mut u64)) as *const u64), (((8 as i32)) as u64), ((decimator) as u64))) as u16); decimator = __v; __v }; ((((decimator) as i32)) < ((8 as i32))) }) { break '__kf_loop_1; }
            tx_mute_ctl_reg = (((((1024 as i32)).wrapping_add((((128 as i32)).wrapping_mul(((decimator) as i32)))))) as u16);
            (*((((&raw mut (*(g_lpass_cdc_tx_priv)).reg_before_mute)) as *mut u16)).wrapping_offset((decimator) as isize)) = ((snd_soc_component_read(component, ((tx_mute_ctl_reg) as u32))) as u16);
            { {
}
_dev_info((((*(component)).dev) as *const device), ((b"%s: decimator %d, the reg value before mute is: %#x \n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_mute_hs\0".as_ptr()) as *const u8), ((decimator) as i32), (((*((((&raw mut (*(g_lpass_cdc_tx_priv)).reg_before_mute)) as *mut u16)).wrapping_offset((decimator) as isize))) as i32));
 };
            snd_soc_component_update_bits(component, ((tx_mute_ctl_reg) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            reg_val = ((snd_soc_component_read(component, ((tx_mute_ctl_reg) as u32))) as u16);
            { {
}
_dev_info((((*(component)).dev) as *const device), ((b"%s: decimator %d, the reg value after mute is: %#x \n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_mute_hs\0".as_ptr()) as *const u8), ((decimator) as i32), ((reg_val) as i32));
 };
        }
    }
    schedule_delayed_work((((&raw mut (*(g_lpass_cdc_tx_priv)).tx_hs_unmute_dwork)) as *mut delayed_work), msecs_to_jiffies(((__loc_tx_unmute_delay) as u32)));
    return;
}

// source line 799
unsafe extern "C" fn lpass_cdc_tx_macro_dec_mode_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ret: i32 = (0 as i32);
    let mut path: i32 = (0 as i32);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_dec_mode_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = lpass_cdc_tx_macro_path_get((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((((&raw mut (path))) as *mut i32)) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(tx_priv)).dec_mode)) as *mut i32)).wrapping_offset((path) as isize))) as i64);
    return (0 as i32);
}

// source line 821
unsafe extern "C" fn lpass_cdc_tx_macro_dec_mode_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    let mut ret: i32 = (0 as i32);
    let mut path: i32 = (0 as i32);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_dec_mode_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = lpass_cdc_tx_macro_path_get((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((((&raw mut (path))) as *mut i32)) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    (*((((&raw mut (*(tx_priv)).dec_mode)) as *mut i32)).wrapping_offset((path) as isize)) = value;
    return (0 as i32);
}

// source line 844
unsafe extern "C" fn lpass_cdc_tx_macro_bcs_ch_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_bcs_ch_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*(tx_priv)).bcs_ch) as u32);
    return (0 as i32);
}

// source line 860
unsafe extern "C" fn lpass_cdc_tx_macro_bcs_ch_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_bcs_ch_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(tx_priv)).bcs_ch = value;
    return (0 as i32);
}

// source line 877
unsafe extern "C" fn lpass_cdc_tx_macro_swr_dmic_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_swr_dmic_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(tx_priv)).swr_dmic_enable) as i64);
    return (0 as i32);
}

// source line 893
unsafe extern "C" fn lpass_cdc_tx_macro_swr_dmic_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_swr_dmic_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(tx_priv)).swr_dmic_enable = (value) != 0;
    return (0 as i32);
}

// source line 911
unsafe extern "C" fn lpass_cdc_tx_macro_get_dec_gain_bypass(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_get_dec_gain_bypass\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(tx_priv)).swr_dmic_gain_disable) as i64);
    return (0 as i32);
}

// source line 927
unsafe extern "C" fn lpass_cdc_tx_macro_put_dec_gain_bypass(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_put_dec_gain_bypass\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(tx_priv)).swr_dmic_gain_disable = (value) != 0;
    return (0 as i32);
}

// source line 944
unsafe extern "C" fn lpass_cdc_tx_macro_get_bcs(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_get_bcs\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(tx_priv)).bcs_enable) as i64);
    return (0 as i32);
}

// source line 960
unsafe extern "C" fn lpass_cdc_tx_macro_set_bcs(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_set_bcs\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(tx_priv)).bcs_enable = (value) != 0;
    return (0 as i32);
}

// source line 987
unsafe extern "C" fn lpass_cdc_tx_macro_get_bcs_ch_sel(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut value: i32 = (0 as i32);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_get_bcs_ch_sel\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    value = ((((snd_soc_component_read(component, (((12508 as i32)) as u32))) & ((((15 as i32)) as u32)))) as i32);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((value) as i64);
    return (0 as i32);
}

// source line 1006
unsafe extern "C" fn lpass_cdc_tx_macro_put_bcs_ch_sel(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut value: i32 = 0 as i32;
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_put_bcs_ch_sel\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) < ((0 as i64)))) || ((((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u64)) > ((12 as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    value = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    snd_soc_component_update_bits(component, (((12508 as i32)) as u32), (((15 as i32)) as u32), ((value) as u32));
    return (0 as i32);
}

// source line 1029
unsafe extern "C" fn lpass_cdc_tx_macro_enable_dmic(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32, mut adc_mux0_cfg: u16) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut dmic: u32 = (0 as u32);
    dmic = ((((snd_soc_component_read(component, ((adc_mux0_cfg) as u32))) >> (((4 as i32)) as u32))).wrapping_sub((((1 as i32)) as u32)));
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            lpass_cdc_dmic_clk_enable(component, dmic, (0 as u32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            lpass_cdc_dmic_clk_enable(component, dmic, (0 as u32), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1053
unsafe extern "C" fn lpass_cdc_tx_macro_enable_dec(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut decimator: u32 = (0 as u32);
    let mut tx_vol_ctl_reg: u16 = (0 as u16);
    let mut dec_cfg_reg: u16 = (0 as u16);
    let mut dec_gain_reg: u16 = (0 as u16);
    let mut hpf_gate_reg: u16 = (0 as u16);
    let mut tx_gain_ctl_reg: u16 = (0 as u16);
    let mut tx_fs_reg: u16 = (0 as u16);
    let mut hpf_cut_off_freq: u8 = (0 as u8);
    let mut swr_micn: u8 = (0 as u8);
    let mut adc_mux_reg: u16 = (0 as u16);
    let mut adc_mux0_reg: u16 = (0 as u16);
    let mut dmic_clk_reg: u16 = (0 as u16);
    let mut hpf_delay: i32 = (300 as i32);
    let mut unmute_delay: i32 = (40 as i32);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut mic_pair: u32 = (0 as u32);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_enable_dec\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    decimator = (((*(w)).shift) as u32);
    {  };
    tx_vol_ctl_reg = (((((((1024 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    hpf_gate_reg = (((((((1048 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    dec_cfg_reg = (((((((1028 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    dec_gain_reg = (((((((1032 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    tx_gain_ctl_reg = (((((((1036 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    adc_mux_reg = (((((((260 as i32)) as u32)).wrapping_add((((((8 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    adc_mux0_reg = (((((((256 as i32)) as u32)).wrapping_add((((((8 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    tx_fs_reg = (((((((1024 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
    (*((((&raw mut (*(tx_priv)).pcm_rate)) as *mut i32)).wrapping_offset((decimator) as isize)) = ((((snd_soc_component_read(component, ((tx_fs_reg) as u32))) & ((((15 as i32)) as u32)))) as i32);
    if is_msm_dmic_enabled(component, ((decimator) as i32)) {
        lpass_cdc_tx_macro_enable_dmic(w, kcontrol, event, adc_mux0_reg);
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, ((dec_cfg_reg) as u32), (((6 as i32)) as u32), (((((*((((&raw mut (*(tx_priv)).dec_mode)) as *mut i32)).wrapping_offset((decimator) as isize))) << (((1 as i32)) as u32))) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (*(tx_priv)).swr_dmic_enable {
                swr_micn = ((((snd_soc_component_read(component, ((adc_mux0_reg) as u32))) & ((((15 as i32)) as u32)))) as u8);
                if ((((((swr_micn) as i32)) > ((0 as i32)))) && (((((swr_micn) as i32)) <= ((4 as i32))))) {
                    dmic_clk_reg = (((208 as i32)) as u16);
                    mic_pair = (0 as u32);
                } else {
                    if ((((((swr_micn) as i32)) > ((4 as i32)))) && (((((swr_micn) as i32)) <= ((7 as i32))))) {
                        dmic_clk_reg = (((212 as i32)) as u16);
                        mic_pair = (((1 as i32)) as u32);
                    } else {
                        if ((((((swr_micn) as i32)) > ((7 as i32)))) && (((((swr_micn) as i32)) <= ((11 as i32))))) {
                            dmic_clk_reg = (((192 as i32)) as u16);
                            mic_pair = (((2 as i32)) as u32);
                        }
                    }
                }
                if (dmic_clk_reg) != 0 {
                    snd_soc_component_update_bits(component, ((dmic_clk_reg) as u32), (((14 as i32)) as u32), (((((((*((((&raw mut (*(tx_priv)).dmic_clk_div)) as *mut u16)).wrapping_offset((mic_pair) as isize))) as i32)) << (((1 as i32)) as u32))) as u32));
                }
            }
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            if (!(is_amic_enabled(component, ((decimator) as i32)))) {
                snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((1 as i32)) as u32), (0 as u32));
                usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
            }
            hpf_cut_off_freq = ((((((snd_soc_component_read(component, ((dec_cfg_reg) as u32))) & ((((96 as i32)) as u32)))) >> (((5 as i32)) as u32))) as u8);
            ((*((((&raw mut (*(tx_priv)).tx_hpf_work)) as *mut hpf_work)).wrapping_offset((decimator) as isize))).hpf_cut_off_freq = hpf_cut_off_freq;
            if ((((hpf_cut_off_freq) as i32)) != ((2 as i32))) {
                snd_soc_component_update_bits(component, ((dec_cfg_reg) as u32), (((96 as i32)) as u32), (((64 as i32)) as u32));
            }
            if is_amic_enabled(component, ((decimator) as i32)) {
                hpf_delay = (300 as i32);
                unmute_delay = (100 as i32);
            }
            if ((((((*((((&raw mut (*(tx_priv)).tx_hpf_work)) as *mut hpf_work)).wrapping_offset((decimator) as isize))).hpf_cut_off_freq) as i32)) != ((2 as i32))) {
                lpass_cdc_tx_macro_wake_enable(tx_priv, ((1 as i32)) != 0);
                queue_delayed_work(system_freezable_wq, (((&raw mut ((*((((&raw mut (*(tx_priv)).tx_hpf_work)) as *mut hpf_work)).wrapping_offset((decimator) as isize))).dwork)) as *mut delayed_work), msecs_to_jiffies(((hpf_delay) as u32)));
                snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((3 as i32)) as u32), (((2 as i32)) as u32));
                if (!(is_amic_enabled(component, ((decimator) as i32)))) {
                    snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((3 as i32)) as u32), (0 as u32));
                }
                snd_soc_component_update_bits(component, ((hpf_gate_reg) as u32), (((3 as i32)) as u32), (((1 as i32)) as u32));
                usleep_range((((6000 as i32)) as u64), (((6010 as i32)) as u64));
            }
            snd_soc_component_write(component, ((tx_gain_ctl_reg) as u32), snd_soc_component_read(component, ((tx_gain_ctl_reg) as u32)));
            if (*(tx_priv)).bcs_enable {
                snd_soc_component_update_bits(component, (((12508 as i32)) as u32), (((15 as i32)) as u32), (((*(tx_priv)).bcs_ch) as u32));
                snd_soc_component_update_bits(component, ((dec_cfg_reg) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                (*(tx_priv)).bcs_clk_en = ((1 as i32)) != 0;
                if (*(tx_priv)).hs_slow_insert_complete {
                    snd_soc_component_update_bits(component, (((1068 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            hpf_cut_off_freq = ((*((((&raw mut (*(tx_priv)).tx_hpf_work)) as *mut hpf_work)).wrapping_offset((decimator) as isize))).hpf_cut_off_freq;
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            if cancel_delayed_work_sync((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_hpf_work)) as *mut hpf_work)).wrapping_offset((decimator) as isize))).dwork)) as *mut delayed_work)) {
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
            lpass_cdc_tx_macro_wake_enable(tx_priv, ((0 as i32)) != 0);
            if (((snd_soc_component_read(component, ((adc_mux_reg) as u32))) & ((((1 as i32)) as u32)))) != 0 {
                snd_soc_component_update_bits(component, (((136 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            }
            if (*(tx_priv)).swr_dmic_gain_disable {
                snd_soc_component_update_bits(component, ((dec_gain_reg) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((32 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((64 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((dec_cfg_reg) as u32), (((6 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((16 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((tx_fs_reg) as u32), (((15 as i32)) as u32), (((4 as i32)) as u32));
            if (*(tx_priv)).bcs_enable {
                snd_soc_component_update_bits(component, ((dec_cfg_reg) as u32), (((1 as i32)) as u32), (0 as u32));
                snd_soc_component_update_bits(component, (((1068 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
                (*(tx_priv)).bcs_clk_en = ((0 as i32)) != 0;
                snd_soc_component_update_bits(component, (((12508 as i32)) as u32), (((15 as i32)) as u32), (0 as u32));
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1267
unsafe extern "C" fn lpass_cdc_tx_macro_enable_micbias(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    return (0 as i32);
}

// source line 1295
unsafe extern "C" fn lpass_cdc_tx_macro_hw_params(mut substream: *mut snd_pcm_substream, mut params: *mut snd_pcm_hw_params, mut dai: *mut snd_soc_dai) -> i32 {
    let mut tx_fs_rate: i32 = ((22 as i32)).wrapping_neg();
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut decimator: u32 = (0 as u32);
    let mut tx_vol_ctl_reg: u16 = (0 as u16);
    let mut sample_rate: u32 = (0 as u32);
    let mut tx_fs_reg: u16 = (0 as u16);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_hw_params\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    sample_rate = params_rate(((params) as *const snd_pcm_hw_params));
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_hw_params\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid TX sample rate: %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_hw_params\0".as_ptr()) as *const u8), params_rate(((params) as *const snd_pcm_hw_params)));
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
            if !({ { let __v: u32 = ((find_next_bit((((((((((&raw mut (*(tx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64), (((8 as i32)) as u64), ((decimator) as u64))) as u32); decimator = __v; __v }; ((decimator) < ((((8 as i32)) as u32))) }) { break '__kf_loop_2; }
            if ((decimator) >= ((0 as u32))) {
                tx_fs_reg = (((((((1024 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
                tx_vol_ctl_reg = (((((((1024 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
                {  };
                snd_soc_component_update_bits(component, ((tx_fs_reg) as u32), (((15 as i32)) as u32), ((tx_fs_rate) as u32));
                snd_soc_component_update_bits(component, ((tx_vol_ctl_reg) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            } else {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_hw_params\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: ERROR: Invalid decimator: %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_hw_params\0".as_ptr()) as *const u8), decimator);
 };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 1367
unsafe extern "C" fn lpass_cdc_tx_macro_get_channel_map(mut dai: *const snd_soc_dai, mut tx_num: *mut u32, mut tx_slot: *mut u32, mut rx_num: *mut u32, mut rx_slot: *mut u32) -> i32 {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_get_channel_map\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(dai)).id) as i128) {
        1 | 2 | 3 => '__kf_sw_1: {
            (*(tx_slot)) = (((*((((&raw mut (*(tx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as u32);
            (*(tx_num)) = (((*((((&raw mut (*(tx_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as u32);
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_tx_macro_get_channel_map\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((tx_dev) as *const device), ((b"%s: Invalid AIF\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_get_channel_map\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1392
unsafe extern "C" fn lpass_cdc_tx_mute_stream(mut dai: *mut snd_soc_dai, mut mute: i32, mut stream: i32) -> i32 {
    let mut decimator: u32 = (0 as u32);
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_mute_ctl_reg: u16 = (0 as u16);
    let mut adc_mux_reg: u16 = (0 as u16);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_mute_stream\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        decimator = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = decimator; let __nv = (__old).wrapping_add(1); decimator = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((((((((&raw mut (*(tx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64), (((8 as i32)) as u64), ((decimator) as u64))) as u32); decimator = __v; __v }; ((decimator) < ((((8 as i32)) as u32))) }) { break '__kf_loop_1; }
            adc_mux_reg = (((((((260 as i32)) as u32)).wrapping_add((((((8 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
            if (((snd_soc_component_read(component, ((adc_mux_reg) as u32))) & ((((3 as i32)) as u32)))) != 0 {
                if (!((*(tx_priv)).swr_dmic_enable)) {
                    continue '__kf_loop_1;
                }
            }
            tx_mute_ctl_reg = (((((((1024 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(decimator))))) as u16);
            if (mute) != 0 {
                if (((*((((&raw mut (*(tx_priv)).dec_ref_cnt)) as *mut i32)).wrapping_offset((decimator) as isize))) > ((0 as i32))) {
                    { let __lp = ((((((&raw mut (*(tx_priv)).dec_ref_cnt)) as *mut i32)).wrapping_offset((decimator) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                if (!(((*((((&raw mut (*(tx_priv)).dec_ref_cnt)) as *mut i32)).wrapping_offset((decimator) as isize))) != 0)) {
                    snd_soc_component_update_bits(component, ((tx_mute_ctl_reg) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
                }
            } else {
                if (!(is_msm_dmic_enabled(component, ((decimator) as i32)))) {
                    snd_soc_component_update_bits(component, ((tx_mute_ctl_reg) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
                    usleep_range((((2000 as i32)) as u64), (((2100 as i32)) as u64));
                    snd_soc_component_update_bits(component, ((tx_mute_ctl_reg) as u32), (((64 as i32)) as u32), (0 as u32));
                }
            }
            {  };
        }
    }
    if (!((mute) != 0)) {
        ((*((((&raw mut (*(tx_priv)).tx_dec_unmute_work)) as *mut tx_dec_unmute_work)).wrapping_offset(((*(dai)).id) as isize))).dai_id = (*(dai)).id;
        queue_delayed_work(system_freezable_wq, (((&raw mut ((*((((&raw mut (*(tx_priv)).tx_dec_unmute_work)) as *mut tx_dec_unmute_work)).wrapping_offset(((*(dai)).id) as isize))).dwork)) as *mut delayed_work), msecs_to_jiffies((((40 as i32)) as u32)));
    }
    return (0 as i32);
}

// source line 2115
unsafe extern "C" fn lpass_cdc_tx_macro_clk_div_get(mut component: *mut snd_soc_component, mut mic_pair: u32) -> i32 {
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_clk_div_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((mic_pair) >= ((((4 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((((&raw mut (*(tx_priv)).dmic_clk_div)) as *mut u16)).wrapping_offset((mic_pair) as isize))) as i32);
}

// source line 2129
unsafe extern "C" fn lpass_cdc_tx_macro_update_clk_div_factor(mut div_factor: u32, mut tx_priv: *mut lpass_cdc_tx_macro_priv, mut mic_pair: u32) {
    {  };
    if ((mic_pair) >= ((((4 as i32)) as u32))) {
        return;
    }
    match ((div_factor) as i128) {
        2 => '__kf_sw_1: {
            (*((((&raw mut (*(tx_priv)).dmic_clk_div)) as *mut u16)).wrapping_offset((mic_pair) as isize)) = (0 as u16);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*((((&raw mut (*(tx_priv)).dmic_clk_div)) as *mut u16)).wrapping_offset((mic_pair) as isize)) = (((1 as i32)) as u16);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*((((&raw mut (*(tx_priv)).dmic_clk_div)) as *mut u16)).wrapping_offset((mic_pair) as isize)) = (((2 as i32)) as u16);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*((((&raw mut (*(tx_priv)).dmic_clk_div)) as *mut u16)).wrapping_offset((mic_pair) as isize)) = (((3 as i32)) as u16);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            (*((((&raw mut (*(tx_priv)).dmic_clk_div)) as *mut u16)).wrapping_offset((mic_pair) as isize)) = (((4 as i32)) as u16);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            (*((((&raw mut (*(tx_priv)).dmic_clk_div)) as *mut u16)).wrapping_offset((mic_pair) as isize)) = (((5 as i32)) as u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_dev_err((((*(tx_priv)).dev) as *const device), ((b"%s: Invalid div factor %d, for mic_pair %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_update_clk_div_factor\0".as_ptr()) as *const u8), div_factor, mic_pair);
 };
        },
    }
}

// source line 2171
unsafe extern "C" fn lpass_cdc_tx_macro_init(mut component: *mut snd_soc_component) -> i32 {
    let mut dapm: *mut snd_soc_dapm_context = snd_soc_component_to_dapm(component);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut dai_idx: i32 = 0 as i32;
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    tx_dev = lpass_cdc_get_device_ptr((*(component)).dev, (0 as u16));
    if (!(!(tx_dev).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: null device for macro!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_init\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    tx_priv = ((dev_get_drvdata(((tx_dev) as *const device))) as *mut lpass_cdc_tx_macro_priv);
    if (!(!(tx_priv).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: priv is null for macro!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_init\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(tx_priv)).version = ((lpass_cdc_get_version(tx_dev)) as u32);
    ret = snd_soc_dapm_new_controls(dapm, (((&raw const (lpass_cdc_tx_macro_dapm_widgets))) as *const snd_soc_dapm_widget), (((41 as u64)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((tx_dev) as *const device), ((b"%s: Failed to add controls\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = snd_soc_dapm_add_routes(dapm, (((&raw const (tx_audio_map))) as *const snd_soc_dapm_route), (((214 as u64)) as i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((tx_dev) as *const device), ((b"%s: Failed to add routes\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = snd_soc_dapm_new_widgets(snd_soc_dapm_to_card(dapm));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((tx_dev) as *const device), ((b"%s: Failed to add widgets\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = snd_soc_component_add_controls(component, (((((&raw const (lpass_cdc_tx_macro_snd_controls))) as *const [snd_kcontrol_new; 29])) as *const snd_kcontrol_new), (((29 as u64)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((tx_dev) as *const device), ((b"%s: Failed to add snd_ctls\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    snd_soc_dapm_ignore_suspend(dapm, ((b"TX_AIF1 Capture\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"TX_AIF2 Capture\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"TX_AIF3 Capture\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"TX SWR_INPUT\0".as_ptr()) as *const u8));
    snd_soc_dapm_sync(dapm);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(tx_priv)).tx_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).tx_priv = tx_priv;
            ((*((((&raw mut (*(tx_priv)).tx_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).decimator = ((i) as u8);
            {
                {
                    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                    {
                        __init_work((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(lpass_cdc_tx_macro_tx_hpf_corner_freq_callback);
                    }
                }
                timer_init_key((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_hpf_work)) as *mut hpf_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
            ((*((((&raw mut (*(tx_priv)).tx_mute_dwork)) as *mut tx_mute_work)).wrapping_offset((i) as isize))).tx_priv = tx_priv;
            ((*((((&raw mut (*(tx_priv)).tx_mute_dwork)) as *mut tx_mute_work)).wrapping_offset((i) as isize))).decimator = ((i) as u32);
            {
                {
                    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                    {
                        __init_work((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_mute_dwork)) as *mut tx_mute_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_mute_dwork)) as *mut tx_mute_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_mute_dwork)) as *mut tx_mute_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_mute_dwork)) as *mut tx_mute_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(lpass_cdc_tx_macro_mute_update_callback);
                    }
                }
                timer_init_key((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_mute_dwork)) as *mut tx_mute_work)).wrapping_offset((i) as isize))).dwork)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            }
        }
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut (*(tx_priv)).tx_hs_unmute_dwork)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut (*(tx_priv)).tx_hs_unmute_dwork)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(tx_priv)).tx_hs_unmute_dwork)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(tx_priv)).tx_hs_unmute_dwork)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(tx_macro_hs_unmute_dwork);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(tx_priv)).tx_hs_unmute_dwork)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    {
        dai_idx = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = dai_idx; let __nv = (__old).wrapping_add(1); dai_idx = __nv; __nv }; }
            if !(((dai_idx) < ((4 as i32)))) { break '__kf_loop_3; }
            ((*((((&raw mut (*(tx_priv)).tx_dec_unmute_work)) as *mut tx_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).tx_priv = tx_priv;
            {
                {
                    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                    {
                        __init_work((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_dec_unmute_work)) as *mut tx_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_dec_unmute_work)) as *mut tx_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_dec_unmute_work)) as *mut tx_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_dec_unmute_work)) as *mut tx_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(mute_stream_dec_unmute);
                    }
                }
                timer_init_key((((&raw mut (*((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_dec_unmute_work)) as *mut tx_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).dwork)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            }
        }
    }
    (*(tx_priv)).component = component;
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((1 as u64)))) { break '__kf_loop_4; }
            snd_soc_component_update_bits(component, ((((*((((&raw const (lpass_cdc_tx_macro_reg_init))) as *const lpass_cdc_tx_macro_reg_mask_val)).wrapping_offset((i) as isize))).reg) as u32), ((((*((((&raw const (lpass_cdc_tx_macro_reg_init))) as *const lpass_cdc_tx_macro_reg_mask_val)).wrapping_offset((i) as isize))).mask) as u32), ((((*((((&raw const (lpass_cdc_tx_macro_reg_init))) as *const lpass_cdc_tx_macro_reg_mask_val)).wrapping_offset((i) as isize))).val) as u32));
        }
    }
    return (0 as i32);
}

// source line 2260
unsafe extern "C" fn lpass_cdc_tx_macro_deinit(mut component: *mut snd_soc_component) -> i32 {
    let mut tx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    if (!(lpass_cdc_tx_macro_get_data(component, (((&raw mut (tx_dev))) as *mut *mut device), (((&raw mut (tx_priv))) as *mut *mut lpass_cdc_tx_macro_priv), ((b"lpass_cdc_tx_macro_deinit\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(tx_priv)).component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    return (0 as i32);
}

// source line 2272
unsafe extern "C" fn lpass_cdc_tx_macro_init_ops(mut ops: *mut macro_ops, mut tx_io_base: *mut u8) {
    memset(((ops) as *mut core::ffi::c_void), (0 as i32), (112u64));
    (*(ops)).init = Some(lpass_cdc_tx_macro_init);
    (*(ops)).exit = Some(lpass_cdc_tx_macro_deinit);
    (*(ops)).io_base = tx_io_base;
    (*(ops)).dai_ptr = (((&raw mut (lpass_cdc_tx_macro_dai))) as *mut snd_soc_dai_driver);
    (*(ops)).num_dais = (((3 as u64)) as u16);
    (*(ops)).event_handler = Some(lpass_cdc_tx_macro_event_handler);
    (*(ops)).clk_div_get = Some(lpass_cdc_tx_macro_clk_div_get);
    (*(ops)).clk_enable = Some(__lpass_cdc_tx_macro_mclk_enable);
}

// source line 2286
unsafe extern "C" fn lpass_cdc_tx_macro_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ops: macro_ops = core::mem::zeroed::<macro_ops>();
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut tx_base_addr: u32 = 0 as u32;
    let mut prop_size: u32 = 0 as u32;
    let mut temp: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tx_io_base: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dmic_clk_div_factor: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_reg_macro: {
        ops = { let mut __init: macro_ops = core::mem::zeroed();
__init.init = (Option::<unsafe extern "C" fn(*mut snd_soc_component) -> i32>::None);
__init };
        tx_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
        tx_base_addr = (0 as u32);
        tx_io_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ret = (0 as i32);
        dmic_clk_div_factor = ((b"qcom,tx-dmic-clk-div-factor\0".as_ptr()) as *const u8);
        if (!(lpass_cdc_is_va_macro_registered((((&raw mut (*(pdev)).dev)) as *mut device)))) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: va-macro not registered yet, defer\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((517 as i32)).wrapping_neg();
        }
        tx_priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (2496u64), (3264 as u32))) as *mut lpass_cdc_tx_macro_priv);
        if (!(!(tx_priv).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        platform_set_drvdata(pdev, ((tx_priv) as *mut core::ffi::c_void));
        g_lpass_cdc_tx_priv = tx_priv;
        (*(tx_priv)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((&raw mut (tx_base_addr))) as *mut u32));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_probe\0".as_ptr()) as *const u8), ((b"reg\0".as_ptr()) as *mut u8));
 };
            return ret;
        }
        dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((tx_priv) as *mut core::ffi::c_void));
        tx_io_base = ((devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), ((tx_base_addr) as u64), (((4096 as i32)) as u64))) as *mut u8);
        if (!(!(tx_io_base).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: ioremap failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        (*(tx_priv)).tx_io_base = tx_io_base;
        (*(tx_priv)).swr_dmic_enable = ((0 as i32)) != 0;
        (*(tx_priv)).swr_dmic_gain_disable = ((0 as i32)) != 0;
        (*(tx_priv)).wlock_holders = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(tx_priv)).dmic_clk_div)) as *mut u16)).wrapping_offset((i) as isize)) = (0 as u16);
            }
        }
        if (!(!(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), dmic_clk_div_factor, (((((&raw mut (prop_size))) as *mut u32)) as *mut i32))).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find div_clk_factor entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_probe\0".as_ptr()) as *const u8));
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
                        lpass_cdc_tx_macro_update_clk_div_factor((*(temp).wrapping_offset((i) as isize)), tx_priv, ((i) as u32));
                    }
                }
            }
        }
        {
            __mutex_init((((&raw mut (*(tx_priv)).mclk_lock)) as *mut mutex), ((b"&tx_priv->mclk_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        {
            __mutex_init((((&raw mut (*(tx_priv)).wlock)) as *mut mutex), ((b"&tx_priv->wlock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
        }
        lpass_cdc_tx_macro_init_ops((((&raw mut (ops))) as *mut macro_ops), tx_io_base);
        (ops).clk_id_req = (0 as u16);
        (ops).default_clk_id = (0 as u16);
        ret = lpass_cdc_register_macro((((&raw mut (*(pdev)).dev)) as *mut device), (0 as u16), (((&raw mut (ops))) as *mut macro_ops));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: register macro failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_tx_macro_probe\0".as_ptr()) as *const u8));
 };
            break '__lbl_err_reg_macro;
        }
        pm_runtime_set_autosuspend_delay((((&raw mut (*(pdev)).dev)) as *mut device), (50 as i32));
        pm_runtime_use_autosuspend((((&raw mut (*(pdev)).dev)) as *mut device));
        pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
        pm_suspend_ignore_children((((&raw mut (*(pdev)).dev)) as *mut device), ((1 as i32)) != 0);
        pm_runtime_enable((((&raw mut (*(pdev)).dev)) as *mut device));
        return (0 as i32);
    } // label: err_reg_macro
    mutex_destroy((((&raw mut (*(tx_priv)).mclk_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(tx_priv)).wlock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2374
unsafe extern "C" fn lpass_cdc_tx_macro_remove(mut pdev: *mut platform_device) {
    let mut tx_priv: *mut lpass_cdc_tx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_tx_macro_priv);
    let mut dai_idx: i32 = 0 as i32;
    tx_priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut lpass_cdc_tx_macro_priv);
    if (!(!(tx_priv).is_null())) {
        return;
    }
    {
        dai_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dai_idx; let __nv = (__old).wrapping_add(1); dai_idx = __nv; __nv }; }
            if !(((dai_idx) < ((4 as i32)))) { break '__kf_loop_1; }
            cancel_delayed_work_sync((((&raw mut ((*((((&raw mut (*(tx_priv)).tx_dec_unmute_work)) as *mut tx_dec_unmute_work)).wrapping_offset((dai_idx) as isize))).dwork)) as *mut delayed_work));
        }
    }
    pm_runtime_disable((((&raw mut (*(pdev)).dev)) as *mut device));
    pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
    mutex_destroy((((&raw mut (*(tx_priv)).mclk_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(tx_priv)).wlock)) as *mut mutex));
    lpass_cdc_unregister_macro((((&raw mut (*(pdev)).dev)) as *mut device), (0 as u16));
}

// source line 195
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn lpass_cdc_tx_macro_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (lpass_cdc_tx_macro_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"lpass_cdc_tx_macro_dlkm\0".as_ptr()) as *const u8));
}

// source line 2
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn lpass_cdc_tx_macro_driver_exit() {
    platform_driver_unregister((((&raw mut (lpass_cdc_tx_macro_driver))) as *mut platform_driver));
}

