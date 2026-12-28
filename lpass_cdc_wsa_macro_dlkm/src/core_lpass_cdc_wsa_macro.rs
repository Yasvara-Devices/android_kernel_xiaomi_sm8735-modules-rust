// ===========================================================================
// LAYER 1: Module Core Logic — lpass_cdc_wsa_macro
// Source: qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc-wsa-macro.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut comp_setting_table: [lpass_cdc_comp_setting; 19] = unsafe { { let mut __init: [lpass_cdc_comp_setting; 19] = core::mem::zeroed();
__init[0].upper_gain_int = (42 as i32);
__init[0].lower_gain_int = (0 as i32);
__init[0].ana_addr_map = (42 as i32);
__init[1].upper_gain_int = (39 as i32);
__init[1].lower_gain_int = (0 as i32);
__init[1].ana_addr_map = (42 as i32);
__init[2].upper_gain_int = (36 as i32);
__init[2].lower_gain_int = (0 as i32);
__init[2].ana_addr_map = (42 as i32);
__init[3].upper_gain_int = (33 as i32);
__init[3].lower_gain_int = (0 as i32);
__init[3].ana_addr_map = (42 as i32);
__init[4].upper_gain_int = (30 as i32);
__init[4].lower_gain_int = (0 as i32);
__init[4].ana_addr_map = (42 as i32);
__init[5].upper_gain_int = (27 as i32);
__init[5].lower_gain_int = (0 as i32);
__init[5].ana_addr_map = (42 as i32);
__init[6].upper_gain_int = (24 as i32);
__init[6].lower_gain_int = (0 as i32);
__init[6].ana_addr_map = (42 as i32);
__init[7].upper_gain_int = (21 as i32);
__init[7].lower_gain_int = (0 as i32);
__init[7].ana_addr_map = (42 as i32);
__init[8].upper_gain_int = (18 as i32);
__init[8].lower_gain_int = (0 as i32);
__init[8].ana_addr_map = (42 as i32);
__init } };
    pub static mut int_prim_sample_rate_val: [interp_sample_rate; 9] = unsafe { { let mut __init: [interp_sample_rate; 9] = core::mem::zeroed();
__init[0].sample_rate = (8000 as i32);
__init[0].rate_val = (0 as i32);
__init[1].sample_rate = (16000 as i32);
__init[1].rate_val = (1 as i32);
__init[2].sample_rate = (24000 as i32);
__init[2].rate_val = ((22 as i32)).wrapping_neg();
__init[3].sample_rate = (32000 as i32);
__init[3].rate_val = (3 as i32);
__init[4].sample_rate = (48000 as i32);
__init[4].rate_val = (4 as i32);
__init[5].sample_rate = (96000 as i32);
__init[5].rate_val = (5 as i32);
__init[6].sample_rate = (192000 as i32);
__init[6].rate_val = (6 as i32);
__init[7].sample_rate = (384000 as i32);
__init[7].rate_val = (7 as i32);
__init[8].sample_rate = (44100 as i32);
__init[8].rate_val = (8 as i32);
__init } };
    pub static mut int_mix_sample_rate_val: [interp_sample_rate; 3] = unsafe { { let mut __init: [interp_sample_rate; 3] = core::mem::zeroed();
__init[0].sample_rate = (48000 as i32);
__init[0].rate_val = (4 as i32);
__init[1].sample_rate = (96000 as i32);
__init[1].rate_val = (5 as i32);
__init[2].sample_rate = (192000 as i32);
__init[2].rate_val = (6 as i32);
__init } };
    pub static mut lpass_cdc_wsa_macro_dai: [snd_soc_dai_driver; 6] = unsafe { { let mut __init: [snd_soc_dai_driver; 6] = core::mem::zeroed();
__init[0].name = ((b"wsa_macro_rx1\0".as_ptr()) as *const u8);
__init[0].id = (((1 as i32)) as u32);
__init[0].playback.stream_name = ((b"WSA_AIF1 Playback\0".as_ptr()) as *const u8);
__init[0].playback.rates = (5290 as u32);
__init[0].playback.formats = (4294968388 as u64);
__init[0].playback.rate_max = (((384000 as i32)) as u32);
__init[0].playback.rate_min = (((8000 as i32)) as u32);
__init[0].playback.channels_min = (((1 as i32)) as u32);
__init[0].playback.channels_max = (((2 as i32)) as u32);
__init[0].ops = (((((&raw mut (lpass_cdc_wsa_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[1].name = ((b"wsa_macro_rx_mix\0".as_ptr()) as *const u8);
__init[1].id = (((2 as i32)) as u32);
__init[1].playback.stream_name = ((b"WSA_AIF_MIX1 Playback\0".as_ptr()) as *const u8);
__init[1].playback.rates = (5248 as u32);
__init[1].playback.formats = (4294968388 as u64);
__init[1].playback.rate_max = (((192000 as i32)) as u32);
__init[1].playback.rate_min = (((48000 as i32)) as u32);
__init[1].playback.channels_min = (((1 as i32)) as u32);
__init[1].playback.channels_max = (((2 as i32)) as u32);
__init[1].ops = (((((&raw mut (lpass_cdc_wsa_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[2].name = ((b"wsa_macro_vifeedback\0".as_ptr()) as *const u8);
__init[2].id = (((3 as i32)) as u32);
__init[2].capture.stream_name = ((b"WSA_AIF_VI Capture\0".as_ptr()) as *const u8);
__init[2].capture.rates = (1194 as u32);
__init[2].capture.formats = (4294968388 as u64);
__init[2].capture.rate_max = (((96000 as i32)) as u32);
__init[2].capture.rate_min = (((8000 as i32)) as u32);
__init[2].capture.channels_min = (((1 as i32)) as u32);
__init[2].capture.channels_max = (((4 as i32)) as u32);
__init[2].ops = (((((&raw mut (lpass_cdc_wsa_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[3].name = ((b"wsa_macro_echo\0".as_ptr()) as *const u8);
__init[3].id = (((4 as i32)) as u32);
__init[3].capture.stream_name = ((b"WSA_AIF_ECHO Capture\0".as_ptr()) as *const u8);
__init[3].capture.rates = (138 as u32);
__init[3].capture.formats = (4294967364 as u64);
__init[3].capture.rate_max = (((48000 as i32)) as u32);
__init[3].capture.rate_min = (((8000 as i32)) as u32);
__init[3].capture.channels_min = (((1 as i32)) as u32);
__init[3].capture.channels_max = (((2 as i32)) as u32);
__init[3].ops = (((((&raw mut (lpass_cdc_wsa_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[4].name = ((b"wsa_macro_cpsfeedback\0".as_ptr()) as *const u8);
__init[4].id = (((5 as i32)) as u32);
__init[4].capture.stream_name = ((b"WSA_AIF_CPS Capture\0".as_ptr()) as *const u8);
__init[4].capture.rates = (((48000 as i32)) as u32);
__init[4].capture.formats = (1024 as u64);
__init[4].capture.rate_max = (((48000 as i32)) as u32);
__init[4].capture.rate_min = (((48000 as i32)) as u32);
__init[4].capture.channels_min = (((1 as i32)) as u32);
__init[4].capture.channels_max = (((2 as i32)) as u32);
__init[4].ops = (((((&raw mut (lpass_cdc_wsa_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[5].name = ((b"wsa_macro_rx4\0".as_ptr()) as *const u8);
__init[5].id = (((6 as i32)) as u32);
__init[5].playback.stream_name = ((b"WSA AIF4 Playback\0".as_ptr()) as *const u8);
__init[5].playback.rates = (5290 as u32);
__init[5].playback.formats = (4294968388 as u64);
__init[5].playback.rate_max = (((192000 as i32)) as u32);
__init[5].playback.rate_min = (((8000 as i32)) as u32);
__init[5].playback.channels_min = (((1 as i32)) as u32);
__init[5].playback.channels_max = (((2 as i32)) as u32);
__init[5].ops = (((((&raw mut (lpass_cdc_wsa_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init } };
    pub static digital_gain: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((8u64)) as u32);
__init[2] = (0 as u32);
__init[3] = (((1 as i32)) as u32);
__init } };
    pub static mut rx_text: [*const u8; 12] = unsafe { { let mut __init: [*const u8; 12] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX0\0".as_ptr()) as *const u8);
__init[2] = ((b"RX1\0".as_ptr()) as *const u8);
__init[3] = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[4] = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[5] = ((b"RX4\0".as_ptr()) as *const u8);
__init[6] = ((b"RX5\0".as_ptr()) as *const u8);
__init[7] = ((b"RX6\0".as_ptr()) as *const u8);
__init[8] = ((b"RX7\0".as_ptr()) as *const u8);
__init[9] = ((b"RX8\0".as_ptr()) as *const u8);
__init[10] = ((b"DEC0\0".as_ptr()) as *const u8);
__init[11] = ((b"DEC1\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_mix_text: [*const u8; 10] = unsafe { { let mut __init: [*const u8; 10] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX0\0".as_ptr()) as *const u8);
__init[2] = ((b"RX1\0".as_ptr()) as *const u8);
__init[3] = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[4] = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[5] = ((b"RX4\0".as_ptr()) as *const u8);
__init[6] = ((b"RX5\0".as_ptr()) as *const u8);
__init[7] = ((b"RX6\0".as_ptr()) as *const u8);
__init[8] = ((b"RX7\0".as_ptr()) as *const u8);
__init[9] = ((b"RX8\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_mix_ec_text: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX_MIX_TX0\0".as_ptr()) as *const u8);
__init[2] = ((b"RX_MIX_TX1\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_mux_text: [*const u8; 3] = unsafe { { let mut __init: [*const u8; 3] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[2] = ((b"AIF_MIX1_PB\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_sidetone_mix_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"SRC0\0".as_ptr()) as *const u8);
__init } };
    pub static mut lpass_cdc_wsa_macro_vbat_bcl_gsm_mode_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"OFF\0".as_ptr()) as *const u8);
__init[1] = ((b"ON\0".as_ptr()) as *const u8);
__init } };
    pub static mut lpass_cdc_wsa_macro_comp_mode_text: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"G_21_DB\0".as_ptr()) as *const u8);
__init[1] = ((b"G_19P5_DB\0".as_ptr()) as *const u8);
__init[2] = ((b"G_18_DB\0".as_ptr()) as *const u8);
__init[3] = ((b"G_16P5_DB\0".as_ptr()) as *const u8);
__init[4] = ((b"G_15_DB\0".as_ptr()) as *const u8);
__init[5] = ((b"G_13P5_DB\0".as_ptr()) as *const u8);
__init[6] = ((b"G_12_DB\0".as_ptr()) as *const u8);
__init[7] = ((b"G_10P5_DB\0".as_ptr()) as *const u8);
__init[8] = ((b"G_9_DB\0".as_ptr()) as *const u8);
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
    pub static wsa_int0_vbat_mix_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"WSA RX0 VBAT Enable\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_1: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static wsa_int1_vbat_mix_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"WSA RX1 VBAT Enable\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_wsa_macro_vbat_bcl_gsm_mode_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (lpass_cdc_wsa_macro_vbat_bcl_gsm_mode_text))) as *const *const u8);
__init } };
    pub static lpass_cdc_wsa_macro_comp_mode_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (lpass_cdc_wsa_macro_comp_mode_text))) as *const *const u8);
__init } };
    pub static rx0_prim_inp0_chain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (8448 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((12 as i32)) as u32);
__init.texts = (((&raw mut (rx_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx0_prim_inp1_chain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (8448 as i32);
__init.shift_l = (((3 as i32)) as u8);
__init.shift_r = (((3 as i32)) as u8);
__init.items = (((12 as i32)) as u32);
__init.texts = (((&raw mut (rx_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx0_prim_inp2_chain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (8452 as i32);
__init.shift_l = (((3 as i32)) as u8);
__init.shift_r = (((3 as i32)) as u8);
__init.items = (((12 as i32)) as u32);
__init.texts = (((&raw mut (rx_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx0_mix_chain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (8452 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((10 as i32)) as u32);
__init.texts = (((&raw mut (rx_mix_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx0_sidetone_mix_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as i32)) as u32);
__init.texts = (((&raw mut (rx_sidetone_mix_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static rx0_prim_inp0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"WSA_RX0 INP0 Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx0_prim_inp0_chain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx0_prim_inp1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"WSA_RX0 INP1 Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx0_prim_inp1_chain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx0_prim_inp2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"WSA_RX0 INP2 Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx0_prim_inp2_chain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx0_mix_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"WSA_RX0 MIX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx0_mix_chain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx0_sidetone_mix_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"WSA_RX0 SIDETONE MIX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx0_sidetone_mix_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx1_prim_inp0_chain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (8456 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((12 as i32)) as u32);
__init.texts = (((&raw mut (rx_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx1_prim_inp1_chain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (8456 as i32);
__init.shift_l = (((3 as i32)) as u8);
__init.shift_r = (((3 as i32)) as u8);
__init.items = (((12 as i32)) as u32);
__init.texts = (((&raw mut (rx_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx1_prim_inp2_chain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (8460 as i32);
__init.shift_l = (((3 as i32)) as u8);
__init.shift_r = (((3 as i32)) as u8);
__init.items = (((12 as i32)) as u32);
__init.texts = (((&raw mut (rx_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx1_mix_chain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (8460 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((10 as i32)) as u32);
__init.texts = (((&raw mut (rx_mix_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx1_prim_inp0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"WSA_RX1 INP0 Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx1_prim_inp0_chain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx1_prim_inp1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"WSA_RX1 INP1 Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx1_prim_inp1_chain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx1_prim_inp2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"WSA_RX1 INP2 Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx1_prim_inp2_chain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx1_mix_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"WSA_RX1 MIX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx1_mix_chain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_mix_ec0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (8464 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((3 as i32)) as u32);
__init.texts = (((&raw mut (rx_mix_ec_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static rx_mix_ec1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (8464 as i32);
__init.shift_l = (((3 as i32)) as u8);
__init.shift_r = (((3 as i32)) as u8);
__init.items = (((3 as i32)) as u32);
__init.texts = (((&raw mut (rx_mix_ec_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static rx_mix_ec0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"WSA RX_MIX EC0_Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_mix_ec0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_mix_ec1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"WSA RX_MIX EC1_Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_mix_ec1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut lpass_cdc_wsa_macro_dai_ops: snd_soc_dai_ops = unsafe { { let mut __init: snd_soc_dai_ops = core::mem::zeroed();
__init.hw_params = Some(lpass_cdc_wsa_macro_hw_params);
__init.get_channel_map = Some(lpass_cdc_wsa_macro_get_channel_map);
__init.mute_stream = Some(lpass_cdc_wsa_macro_mute_stream);
__init } };
    pub static mut __kforge_cl_2: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_3: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
__init.reg = (9236 as i32);
__init.rreg = (9236 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_7: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (9364 as i32);
__init.rreg = (9364 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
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
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_13: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_14: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_15: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static lpass_cdc_wsa_macro_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 18]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 18]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"GSM mode Enable\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_enum_double);
(*__p)[0].get = Some(lpass_cdc_wsa_macro_vbat_bcl_gsm_mode_func_get);
(*__p)[0].put = Some(lpass_cdc_wsa_macro_vbat_bcl_gsm_mode_func_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_wsa_macro_vbat_bcl_gsm_mode_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"WSA_RX0 comp_mode\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_enum_double);
(*__p)[1].get = Some(lpass_cdc_wsa_macro_comp_mode_get);
(*__p)[1].put = Some(lpass_cdc_wsa_macro_comp_mode_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_wsa_macro_comp_mode_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"WSA_RX1 comp_mode\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_enum_double);
(*__p)[2].get = Some(lpass_cdc_wsa_macro_comp_mode_get);
(*__p)[2].put = Some(lpass_cdc_wsa_macro_comp_mode_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_wsa_macro_comp_mode_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"WSA SPKRRECV\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(lpass_cdc_wsa_macro_ear_spkrrecv_get);
(*__p)[3].put = Some(lpass_cdc_wsa_macro_ear_spkrrecv_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"Idle Detect\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_volsw);
(*__p)[4].get = Some(lpass_cdc_wsa_macro_idle_detect_get);
(*__p)[4].put = Some(lpass_cdc_wsa_macro_idle_detect_put);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_3))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"WSA_Softclip0 Enable\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_volsw);
(*__p)[5].get = Some(lpass_cdc_wsa_macro_soft_clip_enable_get);
(*__p)[5].put = Some(lpass_cdc_wsa_macro_soft_clip_enable_put);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_4))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"WSA_Softclip1 Enable\0".as_ptr()) as *const u8);
(*__p)[6].info = Some(snd_soc_info_volsw);
(*__p)[6].get = Some(lpass_cdc_wsa_macro_soft_clip_enable_get);
(*__p)[6].put = Some(lpass_cdc_wsa_macro_soft_clip_enable_put);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_5))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"WSA_RX0 Digital Volume\0".as_ptr()) as *const u8);
(*__p)[7].access = (((19 as i32)) as u32);
(*__p)[7].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[7].info = Some(snd_soc_info_volsw);
(*__p)[7].get = Some(snd_soc_get_volsw);
(*__p)[7].put = Some(lpass_cdc_wsa_macro_set_digital_volume);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_6))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[8].iface = (2 as i32);
(*__p)[8].name = ((b"WSA_RX1 Digital Volume\0".as_ptr()) as *const u8);
(*__p)[8].access = (((19 as i32)) as u32);
(*__p)[8].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[8].info = Some(snd_soc_info_volsw);
(*__p)[8].get = Some(snd_soc_get_volsw);
(*__p)[8].put = Some(lpass_cdc_wsa_macro_set_digital_volume);
*((&raw mut (*__p)[8].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_7))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[9].iface = (2 as i32);
(*__p)[9].name = ((b"WSA_RX0 Digital Mute\0".as_ptr()) as *const u8);
(*__p)[9].info = Some(snd_soc_info_volsw);
(*__p)[9].get = Some(lpass_cdc_wsa_macro_get_rx_mute_status);
(*__p)[9].put = Some(lpass_cdc_wsa_macro_set_rx_mute_status);
*((&raw mut (*__p)[9].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_8))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[10].iface = (2 as i32);
(*__p)[10].name = ((b"WSA_RX1 Digital Mute\0".as_ptr()) as *const u8);
(*__p)[10].info = Some(snd_soc_info_volsw);
(*__p)[10].get = Some(lpass_cdc_wsa_macro_get_rx_mute_status);
(*__p)[10].put = Some(lpass_cdc_wsa_macro_set_rx_mute_status);
*((&raw mut (*__p)[10].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_9))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[11].iface = (2 as i32);
(*__p)[11].name = ((b"WSA_RX0_MIX Digital Mute\0".as_ptr()) as *const u8);
(*__p)[11].info = Some(snd_soc_info_volsw);
(*__p)[11].get = Some(lpass_cdc_wsa_macro_get_rx_mute_status);
(*__p)[11].put = Some(lpass_cdc_wsa_macro_set_rx_mute_status);
*((&raw mut (*__p)[11].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_10))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[12].iface = (2 as i32);
(*__p)[12].name = ((b"WSA_RX1_MIX Digital Mute\0".as_ptr()) as *const u8);
(*__p)[12].info = Some(snd_soc_info_volsw);
(*__p)[12].get = Some(lpass_cdc_wsa_macro_get_rx_mute_status);
(*__p)[12].put = Some(lpass_cdc_wsa_macro_set_rx_mute_status);
*((&raw mut (*__p)[12].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_11))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[13].iface = (2 as i32);
(*__p)[13].name = ((b"WSA_COMP1 Switch\0".as_ptr()) as *const u8);
(*__p)[13].info = Some(snd_soc_info_volsw);
(*__p)[13].get = Some(lpass_cdc_wsa_macro_get_compander);
(*__p)[13].put = Some(lpass_cdc_wsa_macro_set_compander);
*((&raw mut (*__p)[13].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_12))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[14].iface = (2 as i32);
(*__p)[14].name = ((b"WSA_COMP2 Switch\0".as_ptr()) as *const u8);
(*__p)[14].info = Some(snd_soc_info_volsw);
(*__p)[14].get = Some(lpass_cdc_wsa_macro_get_compander);
(*__p)[14].put = Some(lpass_cdc_wsa_macro_set_compander);
*((&raw mut (*__p)[14].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_13))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[15].iface = (2 as i32);
(*__p)[15].name = ((b"WSA_RX0 EC_HQ Switch\0".as_ptr()) as *const u8);
(*__p)[15].info = Some(snd_soc_info_volsw);
(*__p)[15].get = Some(lpass_cdc_wsa_macro_get_ec_hq);
(*__p)[15].put = Some(lpass_cdc_wsa_macro_set_ec_hq);
*((&raw mut (*__p)[15].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_14))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[16].iface = (2 as i32);
(*__p)[16].name = ((b"WSA_RX1 EC_HQ Switch\0".as_ptr()) as *const u8);
(*__p)[16].info = Some(snd_soc_info_volsw);
(*__p)[16].get = Some(lpass_cdc_wsa_macro_get_ec_hq);
(*__p)[16].put = Some(lpass_cdc_wsa_macro_set_ec_hq);
*((&raw mut (*__p)[16].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_15))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[17].iface = (2 as i32);
(*__p)[17].name = ((b"WSA PBR Enable\0".as_ptr()) as *const u8);
(*__p)[17].info = Some(snd_soc_info_volsw);
(*__p)[17].get = Some(lpass_cdc_wsa_macro_pbr_enable_get);
(*__p)[17].put = Some(lpass_cdc_wsa_macro_pbr_enable_put);
*((&raw mut (*__p)[17].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_16))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_mux_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((3 as u64)) as u32);
__init.texts = (((&raw mut (rx_mux_text))) as *const *const u8);
__init } };
    pub static rx_mux: core::mem::MaybeUninit<[snd_kcontrol_new; 9]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 9]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"WSA RX0 Mux\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_enum_double);
(*__p)[0].get = Some(lpass_cdc_wsa_macro_rx_mux_get);
(*__p)[0].put = Some(lpass_cdc_wsa_macro_rx_mux_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"WSA RX1 Mux\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_enum_double);
(*__p)[1].get = Some(lpass_cdc_wsa_macro_rx_mux_get);
(*__p)[1].put = Some(lpass_cdc_wsa_macro_rx_mux_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"WSA RX_MIX0 Mux\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_enum_double);
(*__p)[2].get = Some(lpass_cdc_wsa_macro_rx_mux_get);
(*__p)[2].put = Some(lpass_cdc_wsa_macro_rx_mux_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"WSA RX_MIX1 Mux\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_enum_double);
(*__p)[3].get = Some(lpass_cdc_wsa_macro_rx_mux_get);
(*__p)[3].put = Some(lpass_cdc_wsa_macro_rx_mux_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"WSA RX4 Mux\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_enum_double);
(*__p)[4].get = Some(lpass_cdc_wsa_macro_rx_mux_get);
(*__p)[4].put = Some(lpass_cdc_wsa_macro_rx_mux_put);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"WSA RX5 Mux\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_enum_double);
(*__p)[5].get = Some(lpass_cdc_wsa_macro_rx_mux_get);
(*__p)[5].put = Some(lpass_cdc_wsa_macro_rx_mux_put);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_17: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_18: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static aif_vi_mixer: core::mem::MaybeUninit<[snd_kcontrol_new; 2]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 2]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"WSA_SPKR_VI_1\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(lpass_cdc_wsa_macro_vi_feed_mixer_get);
(*__p)[0].put = Some(lpass_cdc_wsa_macro_vi_feed_mixer_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_17))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"WSA_SPKR_VI_2\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(lpass_cdc_wsa_macro_vi_feed_mixer_get);
(*__p)[1].put = Some(lpass_cdc_wsa_macro_vi_feed_mixer_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_18))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_19: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_20: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static aif_cps_mixer: core::mem::MaybeUninit<[snd_kcontrol_new; 2]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 2]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"WSA_SPKR_CPS_1\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(lpass_cdc_wsa_macro_cps_feed_mixer_get);
(*__p)[0].put = Some(lpass_cdc_wsa_macro_cps_feed_mixer_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_19))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"WSA_SPKR_CPS_2\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(lpass_cdc_wsa_macro_cps_feed_mixer_get);
(*__p)[1].put = Some(lpass_cdc_wsa_macro_cps_feed_mixer_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_20))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_wsa_macro_dapm_widgets: [snd_soc_dapm_widget; 50] = unsafe { { let mut __init: [snd_soc_dapm_widget; 50] = core::mem::zeroed();
__init[0].id = (((24 as i32)) as u32);
__init[0].name = ((b"WSA AIF1 PB\0".as_ptr()) as *const u8);
__init[0].sname = ((b"WSA_AIF1 Playback\0".as_ptr()) as *const u8);
__init[0].channel = (0 as i32);
__init[0].reg = ((1 as i32)).wrapping_neg();
__init[0].mask = (((1 as i32)) as u32);
__init[0].shift = (0 as u8);
__init[0].on_val = (((1 as i32)) as u32);
__init[0].off_val = (0 as u32);
__init[1].id = (((24 as i32)) as u32);
__init[1].name = ((b"WSA AIF_MIX1 PB\0".as_ptr()) as *const u8);
__init[1].sname = ((b"WSA_AIF_MIX1 Playback\0".as_ptr()) as *const u8);
__init[1].channel = (0 as i32);
__init[1].reg = ((1 as i32)).wrapping_neg();
__init[1].mask = (((1 as i32)) as u32);
__init[1].shift = (0 as u8);
__init[1].on_val = (((1 as i32)) as u32);
__init[1].off_val = (0 as u32);
__init[2].id = (((25 as i32)) as u32);
__init[2].name = ((b"WSA AIF_VI\0".as_ptr()) as *const u8);
__init[2].sname = ((b"WSA_AIF_VI Capture\0".as_ptr()) as *const u8);
__init[2].channel = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init[2].mask = (((1 as i32)) as u32);
__init[2].shift = (((3 as i32)) as u8);
__init[2].on_val = (((1 as i32)) as u32);
__init[2].off_val = (0 as u32);
__init[2].event = Some(lpass_cdc_wsa_macro_disable_vi_feedback);
__init[2].event_flags = (((8 as i32)) as u16);
__init[3].id = (((25 as i32)) as u32);
__init[3].name = ((b"WSA AIF_ECHO\0".as_ptr()) as *const u8);
__init[3].sname = ((b"WSA_AIF_ECHO Capture\0".as_ptr()) as *const u8);
__init[3].channel = (0 as i32);
__init[3].reg = ((1 as i32)).wrapping_neg();
__init[3].mask = (((1 as i32)) as u32);
__init[3].shift = (0 as u8);
__init[3].on_val = (((1 as i32)) as u32);
__init[3].off_val = (0 as u32);
__init[4].id = (((25 as i32)) as u32);
__init[4].name = ((b"WSA AIF_CPS\0".as_ptr()) as *const u8);
__init[4].sname = ((b"WSA_AIF_CPS Capture\0".as_ptr()) as *const u8);
__init[4].channel = (0 as i32);
__init[4].reg = ((1 as i32)).wrapping_neg();
__init[4].mask = (((1 as i32)) as u32);
__init[4].shift = (0 as u8);
__init[4].on_val = (((1 as i32)) as u32);
__init[4].off_val = (0 as u32);
__init[5].id = (((24 as i32)) as u32);
__init[5].name = ((b"WSA AIF4 PB\0".as_ptr()) as *const u8);
__init[5].sname = ((b"WSA AIF4 Playback\0".as_ptr()) as *const u8);
__init[5].channel = (0 as i32);
__init[5].reg = ((1 as i32)).wrapping_neg();
__init[5].mask = (((1 as i32)) as u32);
__init[5].shift = (0 as u8);
__init[5].on_val = (((1 as i32)) as u32);
__init[5].off_val = (0 as u32);
__init[6].id = (((5 as i32)) as u32);
__init[6].name = ((b"WSA_AIF_VI Mixer\0".as_ptr()) as *const u8);
__init[6].reg = ((1 as i32)).wrapping_neg();
__init[6].mask = (((1 as i32)) as u32);
__init[6].shift = (((3 as i32)) as u8);
__init[6].on_val = (((1 as i32)) as u32);
__init[6].off_val = (0 as u32);
__init[6].kcontrol_news = (((((&raw const (aif_vi_mixer))) as *const [snd_kcontrol_new; 2])) as *const snd_kcontrol_new);
__init[6].num_kcontrols = (((2 as u64)) as i32);
__init[7].id = (((5 as i32)) as u32);
__init[7].name = ((b"WSA_AIF_CPS Mixer\0".as_ptr()) as *const u8);
__init[7].reg = ((1 as i32)).wrapping_neg();
__init[7].mask = (((1 as i32)) as u32);
__init[7].shift = (((5 as i32)) as u8);
__init[7].on_val = (((1 as i32)) as u32);
__init[7].off_val = (0 as u32);
__init[7].kcontrol_news = (((((&raw const (aif_cps_mixer))) as *const [snd_kcontrol_new; 2])) as *const snd_kcontrol_new);
__init[7].num_kcontrols = (((2 as u64)) as i32);
__init[8].id = (((2 as i32)) as u32);
__init[8].name = ((b"WSA RX_MIX EC0_MUX\0".as_ptr()) as *const u8);
__init[8].reg = ((1 as i32)).wrapping_neg();
__init[8].mask = (((1 as i32)) as u32);
__init[8].shift = (0 as u8);
__init[8].on_val = (((1 as i32)) as u32);
__init[8].off_val = (0 as u32);
__init[8].kcontrol_news = (((((&raw const (rx_mix_ec0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[8].num_kcontrols = (1 as i32);
__init[8].event = Some(lpass_cdc_wsa_macro_enable_echo);
__init[8].event_flags = (((9 as i32)) as u16);
__init[9].id = (((2 as i32)) as u32);
__init[9].name = ((b"WSA RX_MIX EC1_MUX\0".as_ptr()) as *const u8);
__init[9].reg = ((1 as i32)).wrapping_neg();
__init[9].mask = (((1 as i32)) as u32);
__init[9].shift = (((1 as i32)) as u8);
__init[9].on_val = (((1 as i32)) as u32);
__init[9].off_val = (0 as u32);
__init[9].kcontrol_news = (((((&raw const (rx_mix_ec1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[9].num_kcontrols = (1 as i32);
__init[9].event = Some(lpass_cdc_wsa_macro_enable_echo);
__init[9].event_flags = (((9 as i32)) as u16);
__init[10].id = (((2 as i32)) as u32);
__init[10].name = ((b"WSA RX0 MUX\0".as_ptr()) as *const u8);
__init[10].reg = ((1 as i32)).wrapping_neg();
__init[10].mask = (((1 as i32)) as u32);
__init[10].shift = (0 as u8);
__init[10].on_val = (((1 as i32)) as u32);
__init[10].off_val = (0 as u32);
__init[10].kcontrol_news = (((((((((&raw const (rx_mux))) as *const [snd_kcontrol_new; 9])) as *const snd_kcontrol_new)).wrapping_offset(((0 as i32)) as isize))) as *const snd_kcontrol_new);
__init[10].num_kcontrols = (1 as i32);
__init[11].id = (((2 as i32)) as u32);
__init[11].name = ((b"WSA RX1 MUX\0".as_ptr()) as *const u8);
__init[11].reg = ((1 as i32)).wrapping_neg();
__init[11].mask = (((1 as i32)) as u32);
__init[11].shift = (((1 as i32)) as u8);
__init[11].on_val = (((1 as i32)) as u32);
__init[11].off_val = (0 as u32);
__init[11].kcontrol_news = (((((((((&raw const (rx_mux))) as *const [snd_kcontrol_new; 9])) as *const snd_kcontrol_new)).wrapping_offset(((1 as i32)) as isize))) as *const snd_kcontrol_new);
__init[11].num_kcontrols = (1 as i32);
__init[12].id = (((2 as i32)) as u32);
__init[12].name = ((b"WSA RX_MIX0 MUX\0".as_ptr()) as *const u8);
__init[12].reg = ((1 as i32)).wrapping_neg();
__init[12].mask = (((1 as i32)) as u32);
__init[12].shift = (((2 as i32)) as u8);
__init[12].on_val = (((1 as i32)) as u32);
__init[12].off_val = (0 as u32);
__init[12].kcontrol_news = (((((((((&raw const (rx_mux))) as *const [snd_kcontrol_new; 9])) as *const snd_kcontrol_new)).wrapping_offset(((2 as i32)) as isize))) as *const snd_kcontrol_new);
__init[12].num_kcontrols = (1 as i32);
__init[13].id = (((2 as i32)) as u32);
__init[13].name = ((b"WSA RX_MIX1 MUX\0".as_ptr()) as *const u8);
__init[13].reg = ((1 as i32)).wrapping_neg();
__init[13].mask = (((1 as i32)) as u32);
__init[13].shift = (((3 as i32)) as u8);
__init[13].on_val = (((1 as i32)) as u32);
__init[13].off_val = (0 as u32);
__init[13].kcontrol_news = (((((((((&raw const (rx_mux))) as *const [snd_kcontrol_new; 9])) as *const snd_kcontrol_new)).wrapping_offset(((3 as i32)) as isize))) as *const snd_kcontrol_new);
__init[13].num_kcontrols = (1 as i32);
__init[14].id = (((2 as i32)) as u32);
__init[14].name = ((b"WSA RX4 MUX\0".as_ptr()) as *const u8);
__init[14].reg = ((1 as i32)).wrapping_neg();
__init[14].mask = (((1 as i32)) as u32);
__init[14].shift = (((4 as i32)) as u8);
__init[14].on_val = (((1 as i32)) as u32);
__init[14].off_val = (0 as u32);
__init[14].kcontrol_news = (((((((((&raw const (rx_mux))) as *const [snd_kcontrol_new; 9])) as *const snd_kcontrol_new)).wrapping_offset(((4 as i32)) as isize))) as *const snd_kcontrol_new);
__init[14].num_kcontrols = (1 as i32);
__init[15].id = (((2 as i32)) as u32);
__init[15].name = ((b"WSA RX5 MUX\0".as_ptr()) as *const u8);
__init[15].reg = ((1 as i32)).wrapping_neg();
__init[15].mask = (((1 as i32)) as u32);
__init[15].shift = (((5 as i32)) as u8);
__init[15].on_val = (((1 as i32)) as u32);
__init[15].off_val = (0 as u32);
__init[15].kcontrol_news = (((((((((&raw const (rx_mux))) as *const [snd_kcontrol_new; 9])) as *const snd_kcontrol_new)).wrapping_offset(((5 as i32)) as isize))) as *const snd_kcontrol_new);
__init[15].num_kcontrols = (1 as i32);
__init[16].id = (((5 as i32)) as u32);
__init[16].name = ((b"WSA RX0\0".as_ptr()) as *const u8);
__init[16].reg = ((1 as i32)).wrapping_neg();
__init[16].mask = (((1 as i32)) as u32);
__init[16].shift = (0 as u8);
__init[16].on_val = (((1 as i32)) as u32);
__init[16].off_val = (0 as u32);
__init[16].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[16].num_kcontrols = (0 as i32);
__init[17].id = (((5 as i32)) as u32);
__init[17].name = ((b"WSA RX1\0".as_ptr()) as *const u8);
__init[17].reg = ((1 as i32)).wrapping_neg();
__init[17].mask = (((1 as i32)) as u32);
__init[17].shift = (0 as u8);
__init[17].on_val = (((1 as i32)) as u32);
__init[17].off_val = (0 as u32);
__init[17].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[17].num_kcontrols = (0 as i32);
__init[18].id = (((5 as i32)) as u32);
__init[18].name = ((b"WSA RX_MIX0\0".as_ptr()) as *const u8);
__init[18].reg = ((1 as i32)).wrapping_neg();
__init[18].mask = (((1 as i32)) as u32);
__init[18].shift = (0 as u8);
__init[18].on_val = (((1 as i32)) as u32);
__init[18].off_val = (0 as u32);
__init[18].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[18].num_kcontrols = (0 as i32);
__init[19].id = (((5 as i32)) as u32);
__init[19].name = ((b"WSA RX_MIX1\0".as_ptr()) as *const u8);
__init[19].reg = ((1 as i32)).wrapping_neg();
__init[19].mask = (((1 as i32)) as u32);
__init[19].shift = (0 as u8);
__init[19].on_val = (((1 as i32)) as u32);
__init[19].off_val = (0 as u32);
__init[19].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[19].num_kcontrols = (0 as i32);
__init[20].id = (((5 as i32)) as u32);
__init[20].name = ((b"WSA RX4\0".as_ptr()) as *const u8);
__init[20].reg = ((1 as i32)).wrapping_neg();
__init[20].mask = (((1 as i32)) as u32);
__init[20].shift = (0 as u8);
__init[20].on_val = (((1 as i32)) as u32);
__init[20].off_val = (0 as u32);
__init[20].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[20].num_kcontrols = (0 as i32);
__init[21].id = (((5 as i32)) as u32);
__init[21].name = ((b"WSA RX5\0".as_ptr()) as *const u8);
__init[21].reg = ((1 as i32)).wrapping_neg();
__init[21].mask = (((1 as i32)) as u32);
__init[21].shift = (0 as u8);
__init[21].on_val = (((1 as i32)) as u32);
__init[21].off_val = (0 as u32);
__init[21].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[21].num_kcontrols = (0 as i32);
__init[22].id = (((2 as i32)) as u32);
__init[22].name = ((b"WSA_RX0 INP0\0".as_ptr()) as *const u8);
__init[22].reg = ((1 as i32)).wrapping_neg();
__init[22].mask = (((1 as i32)) as u32);
__init[22].shift = (0 as u8);
__init[22].on_val = (((1 as i32)) as u32);
__init[22].off_val = (0 as u32);
__init[22].kcontrol_news = (((((&raw const (rx0_prim_inp0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[22].num_kcontrols = (1 as i32);
__init[22].event = Some(lpass_cdc_wsa_macro_enable_swr);
__init[22].event_flags = (((9 as i32)) as u16);
__init[23].id = (((2 as i32)) as u32);
__init[23].name = ((b"WSA_RX0 INP1\0".as_ptr()) as *const u8);
__init[23].reg = ((1 as i32)).wrapping_neg();
__init[23].mask = (((1 as i32)) as u32);
__init[23].shift = (0 as u8);
__init[23].on_val = (((1 as i32)) as u32);
__init[23].off_val = (0 as u32);
__init[23].kcontrol_news = (((((&raw const (rx0_prim_inp1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[23].num_kcontrols = (1 as i32);
__init[23].event = Some(lpass_cdc_wsa_macro_enable_swr);
__init[23].event_flags = (((9 as i32)) as u16);
__init[24].id = (((2 as i32)) as u32);
__init[24].name = ((b"WSA_RX0 INP2\0".as_ptr()) as *const u8);
__init[24].reg = ((1 as i32)).wrapping_neg();
__init[24].mask = (((1 as i32)) as u32);
__init[24].shift = (0 as u8);
__init[24].on_val = (((1 as i32)) as u32);
__init[24].off_val = (0 as u32);
__init[24].kcontrol_news = (((((&raw const (rx0_prim_inp2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[24].num_kcontrols = (1 as i32);
__init[24].event = Some(lpass_cdc_wsa_macro_enable_swr);
__init[24].event_flags = (((9 as i32)) as u16);
__init[25].id = (((2 as i32)) as u32);
__init[25].name = ((b"WSA_RX0 MIX INP\0".as_ptr()) as *const u8);
__init[25].reg = ((1 as i32)).wrapping_neg();
__init[25].mask = (((1 as i32)) as u32);
__init[25].shift = (0 as u8);
__init[25].on_val = (((1 as i32)) as u32);
__init[25].off_val = (0 as u32);
__init[25].kcontrol_news = (((((&raw const (rx0_mix_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[25].num_kcontrols = (1 as i32);
__init[25].event = Some(lpass_cdc_wsa_macro_enable_mix_path);
__init[25].event_flags = (((9 as i32)) as u16);
__init[26].id = (((2 as i32)) as u32);
__init[26].name = ((b"WSA_RX1 INP0\0".as_ptr()) as *const u8);
__init[26].reg = ((1 as i32)).wrapping_neg();
__init[26].mask = (((1 as i32)) as u32);
__init[26].shift = (0 as u8);
__init[26].on_val = (((1 as i32)) as u32);
__init[26].off_val = (0 as u32);
__init[26].kcontrol_news = (((((&raw const (rx1_prim_inp0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[26].num_kcontrols = (1 as i32);
__init[26].event = Some(lpass_cdc_wsa_macro_enable_swr);
__init[26].event_flags = (((9 as i32)) as u16);
__init[27].id = (((2 as i32)) as u32);
__init[27].name = ((b"WSA_RX1 INP1\0".as_ptr()) as *const u8);
__init[27].reg = ((1 as i32)).wrapping_neg();
__init[27].mask = (((1 as i32)) as u32);
__init[27].shift = (0 as u8);
__init[27].on_val = (((1 as i32)) as u32);
__init[27].off_val = (0 as u32);
__init[27].kcontrol_news = (((((&raw const (rx1_prim_inp1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[27].num_kcontrols = (1 as i32);
__init[27].event = Some(lpass_cdc_wsa_macro_enable_swr);
__init[27].event_flags = (((9 as i32)) as u16);
__init[28].id = (((2 as i32)) as u32);
__init[28].name = ((b"WSA_RX1 INP2\0".as_ptr()) as *const u8);
__init[28].reg = ((1 as i32)).wrapping_neg();
__init[28].mask = (((1 as i32)) as u32);
__init[28].shift = (0 as u8);
__init[28].on_val = (((1 as i32)) as u32);
__init[28].off_val = (0 as u32);
__init[28].kcontrol_news = (((((&raw const (rx1_prim_inp2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[28].num_kcontrols = (1 as i32);
__init[28].event = Some(lpass_cdc_wsa_macro_enable_swr);
__init[28].event_flags = (((9 as i32)) as u16);
__init[29].id = (((2 as i32)) as u32);
__init[29].name = ((b"WSA_RX1 MIX INP\0".as_ptr()) as *const u8);
__init[29].reg = ((1 as i32)).wrapping_neg();
__init[29].mask = (((1 as i32)) as u32);
__init[29].shift = (0 as u8);
__init[29].on_val = (((1 as i32)) as u32);
__init[29].off_val = (0 as u32);
__init[29].kcontrol_news = (((((&raw const (rx1_mix_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[29].num_kcontrols = (1 as i32);
__init[29].event = Some(lpass_cdc_wsa_macro_enable_mix_path);
__init[29].event_flags = (((9 as i32)) as u16);
__init[30].id = (((7 as i32)) as u32);
__init[30].name = ((b"WSA_RX INT0 MIX\0".as_ptr()) as *const u8);
__init[30].reg = ((1 as i32)).wrapping_neg();
__init[30].mask = (((1 as i32)) as u32);
__init[30].shift = (0 as u8);
__init[30].on_val = (((1 as i32)) as u32);
__init[30].off_val = (0 as u32);
__init[30].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[30].num_kcontrols = (0 as i32);
__init[30].event = Some(lpass_cdc_wsa_macro_enable_main_path);
__init[30].event_flags = (((1 as i32)) as u16);
__init[31].id = (((7 as i32)) as u32);
__init[31].name = ((b"WSA_RX INT1 MIX\0".as_ptr()) as *const u8);
__init[31].reg = ((1 as i32)).wrapping_neg();
__init[31].mask = (((1 as i32)) as u32);
__init[31].shift = (((1 as i32)) as u8);
__init[31].on_val = (((1 as i32)) as u32);
__init[31].off_val = (0 as u32);
__init[31].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[31].num_kcontrols = (0 as i32);
__init[31].event = Some(lpass_cdc_wsa_macro_enable_main_path);
__init[31].event_flags = (((1 as i32)) as u16);
__init[32].id = (((5 as i32)) as u32);
__init[32].name = ((b"WSA_RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[32].reg = ((1 as i32)).wrapping_neg();
__init[32].mask = (((1 as i32)) as u32);
__init[32].shift = (0 as u8);
__init[32].on_val = (((1 as i32)) as u32);
__init[32].off_val = (0 as u32);
__init[32].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[32].num_kcontrols = (0 as i32);
__init[33].id = (((5 as i32)) as u32);
__init[33].name = ((b"WSA_RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[33].reg = ((1 as i32)).wrapping_neg();
__init[33].mask = (((1 as i32)) as u32);
__init[33].shift = (0 as u8);
__init[33].on_val = (((1 as i32)) as u32);
__init[33].off_val = (0 as u32);
__init[33].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[33].num_kcontrols = (0 as i32);
__init[34].id = (((2 as i32)) as u32);
__init[34].name = ((b"WSA_RX0 INT0 SIDETONE MIX\0".as_ptr()) as *const u8);
__init[34].reg = (9224 as i32);
__init[34].mask = (((1 as i32)) as u32);
__init[34].shift = (((4 as i32)) as u8);
__init[34].on_val = (((1 as i32)) as u32);
__init[34].off_val = (0 as u32);
__init[34].kcontrol_news = (((((&raw const (rx0_sidetone_mix_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[34].num_kcontrols = (1 as i32);
__init[34].event = Some(lpass_cdc_wsa_macro_enable_swr);
__init[34].event_flags = (((9 as i32)) as u16);
__init[35].id = (0 as u32);
__init[35].name = ((b"WSA SRC0_INP\0".as_ptr()) as *const u8);
__init[35].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[35].num_kcontrols = (0 as i32);
__init[35].reg = ((1 as i32)).wrapping_neg();
__init[36].id = (0 as u32);
__init[36].name = ((b"WSA_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[36].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[36].num_kcontrols = (0 as i32);
__init[36].reg = ((1 as i32)).wrapping_neg();
__init[37].id = (0 as u32);
__init[37].name = ((b"WSA_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[37].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[37].num_kcontrols = (0 as i32);
__init[37].reg = ((1 as i32)).wrapping_neg();
__init[38].id = (((5 as i32)) as u32);
__init[38].name = ((b"WSA_RX INT0 INTERP\0".as_ptr()) as *const u8);
__init[38].reg = ((1 as i32)).wrapping_neg();
__init[38].mask = (((1 as i32)) as u32);
__init[38].shift = (0 as u8);
__init[38].on_val = (((1 as i32)) as u32);
__init[38].off_val = (0 as u32);
__init[38].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[38].num_kcontrols = (0 as i32);
__init[38].event = Some(lpass_cdc_wsa_macro_enable_interpolator);
__init[38].event_flags = (((11 as i32)) as u16);
__init[39].id = (((5 as i32)) as u32);
__init[39].name = ((b"WSA_RX INT1 INTERP\0".as_ptr()) as *const u8);
__init[39].reg = ((1 as i32)).wrapping_neg();
__init[39].mask = (((1 as i32)) as u32);
__init[39].shift = (((1 as i32)) as u8);
__init[39].on_val = (((1 as i32)) as u32);
__init[39].off_val = (0 as u32);
__init[39].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[39].num_kcontrols = (0 as i32);
__init[39].event = Some(lpass_cdc_wsa_macro_enable_interpolator);
__init[39].event_flags = (((11 as i32)) as u16);
__init[40].id = (((5 as i32)) as u32);
__init[40].name = ((b"WSA_RX INT0 CHAIN\0".as_ptr()) as *const u8);
__init[40].reg = ((1 as i32)).wrapping_neg();
__init[40].mask = (((1 as i32)) as u32);
__init[40].shift = (0 as u8);
__init[40].on_val = (((1 as i32)) as u32);
__init[40].off_val = (0 as u32);
__init[40].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[40].num_kcontrols = (0 as i32);
__init[40].event = Some(lpass_cdc_wsa_macro_spk_boost_event);
__init[40].event_flags = (((11 as i32)) as u16);
__init[41].id = (((5 as i32)) as u32);
__init[41].name = ((b"WSA_RX INT1 CHAIN\0".as_ptr()) as *const u8);
__init[41].reg = ((1 as i32)).wrapping_neg();
__init[41].mask = (((1 as i32)) as u32);
__init[41].shift = (0 as u8);
__init[41].on_val = (((1 as i32)) as u32);
__init[41].off_val = (0 as u32);
__init[41].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[41].num_kcontrols = (0 as i32);
__init[41].event = Some(lpass_cdc_wsa_macro_spk_boost_event);
__init[41].event_flags = (((11 as i32)) as u16);
__init[42].id = (((5 as i32)) as u32);
__init[42].name = ((b"WSA_RX INT0 VBAT\0".as_ptr()) as *const u8);
__init[42].reg = ((1 as i32)).wrapping_neg();
__init[42].mask = (((1 as i32)) as u32);
__init[42].shift = (0 as u8);
__init[42].on_val = (((1 as i32)) as u32);
__init[42].off_val = (0 as u32);
__init[42].kcontrol_news = (((((&raw const (wsa_int0_vbat_mix_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[42].num_kcontrols = (((1 as u64)) as i32);
__init[42].event = Some(lpass_cdc_wsa_macro_enable_vbat);
__init[42].event_flags = (((9 as i32)) as u16);
__init[43].id = (((5 as i32)) as u32);
__init[43].name = ((b"WSA_RX INT1 VBAT\0".as_ptr()) as *const u8);
__init[43].reg = ((1 as i32)).wrapping_neg();
__init[43].mask = (((1 as i32)) as u32);
__init[43].shift = (0 as u8);
__init[43].on_val = (((1 as i32)) as u32);
__init[43].off_val = (0 as u32);
__init[43].kcontrol_news = (((((&raw const (wsa_int1_vbat_mix_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[43].num_kcontrols = (((1 as u64)) as i32);
__init[43].event = Some(lpass_cdc_wsa_macro_enable_vbat);
__init[43].event_flags = (((9 as i32)) as u16);
__init[44].id = (0 as u32);
__init[44].name = ((b"VIINPUT_WSA\0".as_ptr()) as *const u8);
__init[44].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[44].num_kcontrols = (0 as i32);
__init[44].reg = ((1 as i32)).wrapping_neg();
__init[45].id = (0 as u32);
__init[45].name = ((b"CPSINPUT_WSA\0".as_ptr()) as *const u8);
__init[45].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[45].num_kcontrols = (0 as i32);
__init[45].reg = ((1 as i32)).wrapping_neg();
__init[46].id = (((1 as i32)) as u32);
__init[46].name = ((b"WSA_SPK1 OUT\0".as_ptr()) as *const u8);
__init[46].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[46].num_kcontrols = (0 as i32);
__init[46].reg = ((1 as i32)).wrapping_neg();
__init[47].id = (((1 as i32)) as u32);
__init[47].name = ((b"WSA_SPK2 OUT\0".as_ptr()) as *const u8);
__init[47].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[47].num_kcontrols = (0 as i32);
__init[47].reg = ((1 as i32)).wrapping_neg();
__init[48].id = (((1 as i32)) as u32);
__init[48].name = ((b"WSA_HAPT OUT\0".as_ptr()) as *const u8);
__init[48].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[48].num_kcontrols = (0 as i32);
__init[48].reg = ((1 as i32)).wrapping_neg();
__init[49].id = (((20 as i32)) as u32);
__init[49].name = ((b"WSA_MCLK\0".as_ptr()) as *const u8);
__init[49].reg = ((1 as i32)).wrapping_neg();
__init[49].mask = (((1 as i32)) as u32);
__init[49].shift = (0 as u8);
__init[49].on_val = (((1 as i32)) as u32);
__init[49].off_val = (0 as u32);
__init[49].event = Some(lpass_cdc_wsa_macro_mclk_event);
__init[49].event_flags = (((9 as i32)) as u16);
__init[49].subseq = (0 as i32);
__init } };
    pub static wsa_audio_map: [snd_soc_dapm_route; 121] = unsafe { { let mut __init: [snd_soc_dapm_route; 121] = core::mem::zeroed();
__init[0].sink = ((b"WSA_AIF_VI Mixer\0".as_ptr()) as *const u8);
__init[0].control = ((b"WSA_SPKR_VI_1\0".as_ptr()) as *const u8);
__init[0].source = ((b"VIINPUT_WSA\0".as_ptr()) as *const u8);
__init[1].sink = ((b"WSA_AIF_VI Mixer\0".as_ptr()) as *const u8);
__init[1].control = ((b"WSA_SPKR_VI_2\0".as_ptr()) as *const u8);
__init[1].source = ((b"VIINPUT_WSA\0".as_ptr()) as *const u8);
__init[2].sink = ((b"WSA AIF_VI\0".as_ptr()) as *const u8);
__init[2].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[2].source = ((b"WSA_AIF_VI Mixer\0".as_ptr()) as *const u8);
__init[3].sink = ((b"WSA AIF_VI\0".as_ptr()) as *const u8);
__init[3].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[3].source = ((b"WSA_MCLK\0".as_ptr()) as *const u8);
__init[4].sink = ((b"WSA_AIF_CPS Mixer\0".as_ptr()) as *const u8);
__init[4].control = ((b"WSA_SPKR_CPS_1\0".as_ptr()) as *const u8);
__init[4].source = ((b"CPSINPUT_WSA\0".as_ptr()) as *const u8);
__init[5].sink = ((b"WSA_AIF_CPS Mixer\0".as_ptr()) as *const u8);
__init[5].control = ((b"WSA_SPKR_CPS_2\0".as_ptr()) as *const u8);
__init[5].source = ((b"CPSINPUT_WSA\0".as_ptr()) as *const u8);
__init[6].sink = ((b"WSA AIF_CPS\0".as_ptr()) as *const u8);
__init[6].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[6].source = ((b"WSA_AIF_CPS Mixer\0".as_ptr()) as *const u8);
__init[7].sink = ((b"WSA AIF_CPS\0".as_ptr()) as *const u8);
__init[7].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[7].source = ((b"WSA_MCLK\0".as_ptr()) as *const u8);
__init[8].sink = ((b"WSA AIF4 PB\0".as_ptr()) as *const u8);
__init[8].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[8].source = ((b"WSA_MCLK\0".as_ptr()) as *const u8);
__init[9].sink = ((b"WSA_HAPT OUT\0".as_ptr()) as *const u8);
__init[9].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[9].source = ((b"WSA AIF4 PB\0".as_ptr()) as *const u8);
__init[10].sink = ((b"WSA RX_MIX EC0_MUX\0".as_ptr()) as *const u8);
__init[10].control = ((b"RX_MIX_TX0\0".as_ptr()) as *const u8);
__init[10].source = ((b"WSA_RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[11].sink = ((b"WSA RX_MIX EC1_MUX\0".as_ptr()) as *const u8);
__init[11].control = ((b"RX_MIX_TX0\0".as_ptr()) as *const u8);
__init[11].source = ((b"WSA_RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[12].sink = ((b"WSA RX_MIX EC0_MUX\0".as_ptr()) as *const u8);
__init[12].control = ((b"RX_MIX_TX1\0".as_ptr()) as *const u8);
__init[12].source = ((b"WSA_RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[13].sink = ((b"WSA RX_MIX EC1_MUX\0".as_ptr()) as *const u8);
__init[13].control = ((b"RX_MIX_TX1\0".as_ptr()) as *const u8);
__init[13].source = ((b"WSA_RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[14].sink = ((b"WSA AIF_ECHO\0".as_ptr()) as *const u8);
__init[14].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[14].source = ((b"WSA RX_MIX EC0_MUX\0".as_ptr()) as *const u8);
__init[15].sink = ((b"WSA AIF_ECHO\0".as_ptr()) as *const u8);
__init[15].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[15].source = ((b"WSA RX_MIX EC1_MUX\0".as_ptr()) as *const u8);
__init[16].sink = ((b"WSA AIF_ECHO\0".as_ptr()) as *const u8);
__init[16].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[16].source = ((b"WSA_MCLK\0".as_ptr()) as *const u8);
__init[17].sink = ((b"WSA AIF1 PB\0".as_ptr()) as *const u8);
__init[17].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[17].source = ((b"WSA_MCLK\0".as_ptr()) as *const u8);
__init[18].sink = ((b"WSA AIF_MIX1 PB\0".as_ptr()) as *const u8);
__init[18].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[18].source = ((b"WSA_MCLK\0".as_ptr()) as *const u8);
__init[19].sink = ((b"WSA RX0 MUX\0".as_ptr()) as *const u8);
__init[19].control = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[19].source = ((b"WSA AIF1 PB\0".as_ptr()) as *const u8);
__init[20].sink = ((b"WSA RX1 MUX\0".as_ptr()) as *const u8);
__init[20].control = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[20].source = ((b"WSA AIF1 PB\0".as_ptr()) as *const u8);
__init[21].sink = ((b"WSA RX_MIX0 MUX\0".as_ptr()) as *const u8);
__init[21].control = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[21].source = ((b"WSA AIF1 PB\0".as_ptr()) as *const u8);
__init[22].sink = ((b"WSA RX_MIX1 MUX\0".as_ptr()) as *const u8);
__init[22].control = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[22].source = ((b"WSA AIF1 PB\0".as_ptr()) as *const u8);
__init[23].sink = ((b"WSA RX4 MUX\0".as_ptr()) as *const u8);
__init[23].control = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[23].source = ((b"WSA AIF1 PB\0".as_ptr()) as *const u8);
__init[24].sink = ((b"WSA RX5 MUX\0".as_ptr()) as *const u8);
__init[24].control = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[24].source = ((b"WSA AIF1 PB\0".as_ptr()) as *const u8);
__init[25].sink = ((b"WSA RX0 MUX\0".as_ptr()) as *const u8);
__init[25].control = ((b"AIF_MIX1_PB\0".as_ptr()) as *const u8);
__init[25].source = ((b"WSA AIF_MIX1 PB\0".as_ptr()) as *const u8);
__init[26].sink = ((b"WSA RX1 MUX\0".as_ptr()) as *const u8);
__init[26].control = ((b"AIF_MIX1_PB\0".as_ptr()) as *const u8);
__init[26].source = ((b"WSA AIF_MIX1 PB\0".as_ptr()) as *const u8);
__init[27].sink = ((b"WSA RX_MIX0 MUX\0".as_ptr()) as *const u8);
__init[27].control = ((b"AIF_MIX1_PB\0".as_ptr()) as *const u8);
__init[27].source = ((b"WSA AIF_MIX1 PB\0".as_ptr()) as *const u8);
__init[28].sink = ((b"WSA RX_MIX1 MUX\0".as_ptr()) as *const u8);
__init[28].control = ((b"AIF_MIX1_PB\0".as_ptr()) as *const u8);
__init[28].source = ((b"WSA AIF_MIX1 PB\0".as_ptr()) as *const u8);
__init[29].sink = ((b"WSA RX4 MUX\0".as_ptr()) as *const u8);
__init[29].control = ((b"AIF_MIX1_PB\0".as_ptr()) as *const u8);
__init[29].source = ((b"WSA AIF_MIX1 PB\0".as_ptr()) as *const u8);
__init[30].sink = ((b"WSA RX5 MUX\0".as_ptr()) as *const u8);
__init[30].control = ((b"AIF_MIX1_PB\0".as_ptr()) as *const u8);
__init[30].source = ((b"WSA AIF_MIX1 PB\0".as_ptr()) as *const u8);
__init[31].sink = ((b"WSA RX0\0".as_ptr()) as *const u8);
__init[31].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[31].source = ((b"WSA RX0 MUX\0".as_ptr()) as *const u8);
__init[32].sink = ((b"WSA RX1\0".as_ptr()) as *const u8);
__init[32].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[32].source = ((b"WSA RX1 MUX\0".as_ptr()) as *const u8);
__init[33].sink = ((b"WSA RX_MIX0\0".as_ptr()) as *const u8);
__init[33].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[33].source = ((b"WSA RX_MIX0 MUX\0".as_ptr()) as *const u8);
__init[34].sink = ((b"WSA RX_MIX1\0".as_ptr()) as *const u8);
__init[34].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[34].source = ((b"WSA RX_MIX1 MUX\0".as_ptr()) as *const u8);
__init[35].sink = ((b"WSA RX4\0".as_ptr()) as *const u8);
__init[35].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[35].source = ((b"WSA RX4 MUX\0".as_ptr()) as *const u8);
__init[36].sink = ((b"WSA RX5\0".as_ptr()) as *const u8);
__init[36].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[36].source = ((b"WSA RX5 MUX\0".as_ptr()) as *const u8);
__init[37].sink = ((b"WSA_RX0 INP0\0".as_ptr()) as *const u8);
__init[37].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[37].source = ((b"WSA RX0\0".as_ptr()) as *const u8);
__init[38].sink = ((b"WSA_RX0 INP0\0".as_ptr()) as *const u8);
__init[38].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[38].source = ((b"WSA RX1\0".as_ptr()) as *const u8);
__init[39].sink = ((b"WSA_RX0 INP0\0".as_ptr()) as *const u8);
__init[39].control = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[39].source = ((b"WSA RX_MIX0\0".as_ptr()) as *const u8);
__init[40].sink = ((b"WSA_RX0 INP0\0".as_ptr()) as *const u8);
__init[40].control = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[40].source = ((b"WSA RX_MIX1\0".as_ptr()) as *const u8);
__init[41].sink = ((b"WSA_RX0 INP0\0".as_ptr()) as *const u8);
__init[41].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[41].source = ((b"WSA RX4\0".as_ptr()) as *const u8);
__init[42].sink = ((b"WSA_RX0 INP0\0".as_ptr()) as *const u8);
__init[42].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[42].source = ((b"WSA RX5\0".as_ptr()) as *const u8);
__init[43].sink = ((b"WSA_RX0 INP0\0".as_ptr()) as *const u8);
__init[43].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[43].source = ((b"WSA_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[44].sink = ((b"WSA_RX0 INP0\0".as_ptr()) as *const u8);
__init[44].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[44].source = ((b"WSA_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[45].sink = ((b"WSA_RX INT0 MIX\0".as_ptr()) as *const u8);
__init[45].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[45].source = ((b"WSA_RX0 INP0\0".as_ptr()) as *const u8);
__init[46].sink = ((b"WSA_RX0 INP1\0".as_ptr()) as *const u8);
__init[46].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[46].source = ((b"WSA RX0\0".as_ptr()) as *const u8);
__init[47].sink = ((b"WSA_RX0 INP1\0".as_ptr()) as *const u8);
__init[47].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[47].source = ((b"WSA RX1\0".as_ptr()) as *const u8);
__init[48].sink = ((b"WSA_RX0 INP1\0".as_ptr()) as *const u8);
__init[48].control = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[48].source = ((b"WSA RX_MIX0\0".as_ptr()) as *const u8);
__init[49].sink = ((b"WSA_RX0 INP1\0".as_ptr()) as *const u8);
__init[49].control = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[49].source = ((b"WSA RX_MIX1\0".as_ptr()) as *const u8);
__init[50].sink = ((b"WSA_RX0 INP1\0".as_ptr()) as *const u8);
__init[50].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[50].source = ((b"WSA RX4\0".as_ptr()) as *const u8);
__init[51].sink = ((b"WSA_RX0 INP1\0".as_ptr()) as *const u8);
__init[51].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[51].source = ((b"WSA RX5\0".as_ptr()) as *const u8);
__init[52].sink = ((b"WSA_RX0 INP1\0".as_ptr()) as *const u8);
__init[52].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[52].source = ((b"WSA_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[53].sink = ((b"WSA_RX0 INP1\0".as_ptr()) as *const u8);
__init[53].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[53].source = ((b"WSA_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[54].sink = ((b"WSA_RX INT0 MIX\0".as_ptr()) as *const u8);
__init[54].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[54].source = ((b"WSA_RX0 INP1\0".as_ptr()) as *const u8);
__init[55].sink = ((b"WSA_RX0 INP2\0".as_ptr()) as *const u8);
__init[55].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[55].source = ((b"WSA RX0\0".as_ptr()) as *const u8);
__init[56].sink = ((b"WSA_RX0 INP2\0".as_ptr()) as *const u8);
__init[56].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[56].source = ((b"WSA RX1\0".as_ptr()) as *const u8);
__init[57].sink = ((b"WSA_RX0 INP2\0".as_ptr()) as *const u8);
__init[57].control = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[57].source = ((b"WSA RX_MIX0\0".as_ptr()) as *const u8);
__init[58].sink = ((b"WSA_RX0 INP2\0".as_ptr()) as *const u8);
__init[58].control = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[58].source = ((b"WSA RX_MIX1\0".as_ptr()) as *const u8);
__init[59].sink = ((b"WSA_RX0 INP2\0".as_ptr()) as *const u8);
__init[59].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[59].source = ((b"WSA RX4\0".as_ptr()) as *const u8);
__init[60].sink = ((b"WSA_RX0 INP2\0".as_ptr()) as *const u8);
__init[60].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[60].source = ((b"WSA RX5\0".as_ptr()) as *const u8);
__init[61].sink = ((b"WSA_RX0 INP2\0".as_ptr()) as *const u8);
__init[61].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[61].source = ((b"WSA_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[62].sink = ((b"WSA_RX0 INP2\0".as_ptr()) as *const u8);
__init[62].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[62].source = ((b"WSA_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[63].sink = ((b"WSA_RX INT0 MIX\0".as_ptr()) as *const u8);
__init[63].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[63].source = ((b"WSA_RX0 INP2\0".as_ptr()) as *const u8);
__init[64].sink = ((b"WSA_RX0 MIX INP\0".as_ptr()) as *const u8);
__init[64].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[64].source = ((b"WSA RX0\0".as_ptr()) as *const u8);
__init[65].sink = ((b"WSA_RX0 MIX INP\0".as_ptr()) as *const u8);
__init[65].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[65].source = ((b"WSA RX1\0".as_ptr()) as *const u8);
__init[66].sink = ((b"WSA_RX0 MIX INP\0".as_ptr()) as *const u8);
__init[66].control = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[66].source = ((b"WSA RX_MIX0\0".as_ptr()) as *const u8);
__init[67].sink = ((b"WSA_RX0 MIX INP\0".as_ptr()) as *const u8);
__init[67].control = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[67].source = ((b"WSA RX_MIX1\0".as_ptr()) as *const u8);
__init[68].sink = ((b"WSA_RX0 MIX INP\0".as_ptr()) as *const u8);
__init[68].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[68].source = ((b"WSA RX4\0".as_ptr()) as *const u8);
__init[69].sink = ((b"WSA_RX0 MIX INP\0".as_ptr()) as *const u8);
__init[69].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[69].source = ((b"WSA RX5\0".as_ptr()) as *const u8);
__init[70].sink = ((b"WSA_RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[70].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[70].source = ((b"WSA_RX0 MIX INP\0".as_ptr()) as *const u8);
__init[71].sink = ((b"WSA_RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[71].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[71].source = ((b"WSA_RX INT0 MIX\0".as_ptr()) as *const u8);
__init[72].sink = ((b"WSA_RX INT0 INTERP\0".as_ptr()) as *const u8);
__init[72].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[72].source = ((b"WSA_RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[73].sink = ((b"WSA_RX0 INT0 SIDETONE MIX\0".as_ptr()) as *const u8);
__init[73].control = ((b"SRC0\0".as_ptr()) as *const u8);
__init[73].source = ((b"WSA SRC0_INP\0".as_ptr()) as *const u8);
__init[74].sink = ((b"WSA_RX INT0 INTERP\0".as_ptr()) as *const u8);
__init[74].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[74].source = ((b"WSA_RX0 INT0 SIDETONE MIX\0".as_ptr()) as *const u8);
__init[75].sink = ((b"WSA_RX INT0 CHAIN\0".as_ptr()) as *const u8);
__init[75].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[75].source = ((b"WSA_RX INT0 INTERP\0".as_ptr()) as *const u8);
__init[76].sink = ((b"WSA_RX INT0 VBAT\0".as_ptr()) as *const u8);
__init[76].control = ((b"WSA RX0 VBAT Enable\0".as_ptr()) as *const u8);
__init[76].source = ((b"WSA_RX INT0 INTERP\0".as_ptr()) as *const u8);
__init[77].sink = ((b"WSA_RX INT0 CHAIN\0".as_ptr()) as *const u8);
__init[77].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[77].source = ((b"WSA_RX INT0 VBAT\0".as_ptr()) as *const u8);
__init[78].sink = ((b"WSA_SPK1 OUT\0".as_ptr()) as *const u8);
__init[78].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[78].source = ((b"WSA_RX INT0 CHAIN\0".as_ptr()) as *const u8);
__init[79].sink = ((b"WSA_SPK1 OUT\0".as_ptr()) as *const u8);
__init[79].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[79].source = ((b"WSA_MCLK\0".as_ptr()) as *const u8);
__init[80].sink = ((b"WSA_RX1 INP0\0".as_ptr()) as *const u8);
__init[80].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[80].source = ((b"WSA RX0\0".as_ptr()) as *const u8);
__init[81].sink = ((b"WSA_RX1 INP0\0".as_ptr()) as *const u8);
__init[81].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[81].source = ((b"WSA RX1\0".as_ptr()) as *const u8);
__init[82].sink = ((b"WSA_RX1 INP0\0".as_ptr()) as *const u8);
__init[82].control = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[82].source = ((b"WSA RX_MIX0\0".as_ptr()) as *const u8);
__init[83].sink = ((b"WSA_RX1 INP0\0".as_ptr()) as *const u8);
__init[83].control = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[83].source = ((b"WSA RX_MIX1\0".as_ptr()) as *const u8);
__init[84].sink = ((b"WSA_RX1 INP0\0".as_ptr()) as *const u8);
__init[84].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[84].source = ((b"WSA RX4\0".as_ptr()) as *const u8);
__init[85].sink = ((b"WSA_RX1 INP0\0".as_ptr()) as *const u8);
__init[85].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[85].source = ((b"WSA RX5\0".as_ptr()) as *const u8);
__init[86].sink = ((b"WSA_RX1 INP0\0".as_ptr()) as *const u8);
__init[86].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[86].source = ((b"WSA_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[87].sink = ((b"WSA_RX1 INP0\0".as_ptr()) as *const u8);
__init[87].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[87].source = ((b"WSA_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[88].sink = ((b"WSA_RX INT1 MIX\0".as_ptr()) as *const u8);
__init[88].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[88].source = ((b"WSA_RX1 INP0\0".as_ptr()) as *const u8);
__init[89].sink = ((b"WSA_RX1 INP1\0".as_ptr()) as *const u8);
__init[89].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[89].source = ((b"WSA RX0\0".as_ptr()) as *const u8);
__init[90].sink = ((b"WSA_RX1 INP1\0".as_ptr()) as *const u8);
__init[90].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[90].source = ((b"WSA RX1\0".as_ptr()) as *const u8);
__init[91].sink = ((b"WSA_RX1 INP1\0".as_ptr()) as *const u8);
__init[91].control = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[91].source = ((b"WSA RX_MIX0\0".as_ptr()) as *const u8);
__init[92].sink = ((b"WSA_RX1 INP1\0".as_ptr()) as *const u8);
__init[92].control = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[92].source = ((b"WSA RX_MIX1\0".as_ptr()) as *const u8);
__init[93].sink = ((b"WSA_RX1 INP1\0".as_ptr()) as *const u8);
__init[93].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[93].source = ((b"WSA RX4\0".as_ptr()) as *const u8);
__init[94].sink = ((b"WSA_RX1 INP1\0".as_ptr()) as *const u8);
__init[94].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[94].source = ((b"WSA RX5\0".as_ptr()) as *const u8);
__init[95].sink = ((b"WSA_RX1 INP1\0".as_ptr()) as *const u8);
__init[95].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[95].source = ((b"WSA_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[96].sink = ((b"WSA_RX1 INP1\0".as_ptr()) as *const u8);
__init[96].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[96].source = ((b"WSA_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[97].sink = ((b"WSA_RX INT1 MIX\0".as_ptr()) as *const u8);
__init[97].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[97].source = ((b"WSA_RX1 INP1\0".as_ptr()) as *const u8);
__init[98].sink = ((b"WSA_RX1 INP2\0".as_ptr()) as *const u8);
__init[98].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[98].source = ((b"WSA RX0\0".as_ptr()) as *const u8);
__init[99].sink = ((b"WSA_RX1 INP2\0".as_ptr()) as *const u8);
__init[99].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[99].source = ((b"WSA RX1\0".as_ptr()) as *const u8);
__init[100].sink = ((b"WSA_RX1 INP2\0".as_ptr()) as *const u8);
__init[100].control = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[100].source = ((b"WSA RX_MIX0\0".as_ptr()) as *const u8);
__init[101].sink = ((b"WSA_RX1 INP2\0".as_ptr()) as *const u8);
__init[101].control = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[101].source = ((b"WSA RX_MIX1\0".as_ptr()) as *const u8);
__init[102].sink = ((b"WSA_RX1 INP2\0".as_ptr()) as *const u8);
__init[102].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[102].source = ((b"WSA RX4\0".as_ptr()) as *const u8);
__init[103].sink = ((b"WSA_RX1 INP2\0".as_ptr()) as *const u8);
__init[103].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[103].source = ((b"WSA RX5\0".as_ptr()) as *const u8);
__init[104].sink = ((b"WSA_RX1 INP2\0".as_ptr()) as *const u8);
__init[104].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[104].source = ((b"WSA_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[105].sink = ((b"WSA_RX1 INP2\0".as_ptr()) as *const u8);
__init[105].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[105].source = ((b"WSA_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[106].sink = ((b"WSA_RX INT1 MIX\0".as_ptr()) as *const u8);
__init[106].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[106].source = ((b"WSA_RX1 INP2\0".as_ptr()) as *const u8);
__init[107].sink = ((b"WSA_RX1 MIX INP\0".as_ptr()) as *const u8);
__init[107].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[107].source = ((b"WSA RX0\0".as_ptr()) as *const u8);
__init[108].sink = ((b"WSA_RX1 MIX INP\0".as_ptr()) as *const u8);
__init[108].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[108].source = ((b"WSA RX1\0".as_ptr()) as *const u8);
__init[109].sink = ((b"WSA_RX1 MIX INP\0".as_ptr()) as *const u8);
__init[109].control = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[109].source = ((b"WSA RX_MIX0\0".as_ptr()) as *const u8);
__init[110].sink = ((b"WSA_RX1 MIX INP\0".as_ptr()) as *const u8);
__init[110].control = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[110].source = ((b"WSA RX_MIX1\0".as_ptr()) as *const u8);
__init[111].sink = ((b"WSA_RX1 MIX INP\0".as_ptr()) as *const u8);
__init[111].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[111].source = ((b"WSA RX4\0".as_ptr()) as *const u8);
__init[112].sink = ((b"WSA_RX1 MIX INP\0".as_ptr()) as *const u8);
__init[112].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[112].source = ((b"WSA RX5\0".as_ptr()) as *const u8);
__init[113].sink = ((b"WSA_RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[113].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[113].source = ((b"WSA_RX1 MIX INP\0".as_ptr()) as *const u8);
__init[114].sink = ((b"WSA_RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[114].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[114].source = ((b"WSA_RX INT1 MIX\0".as_ptr()) as *const u8);
__init[115].sink = ((b"WSA_RX INT1 INTERP\0".as_ptr()) as *const u8);
__init[115].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[115].source = ((b"WSA_RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[116].sink = ((b"WSA_RX INT1 VBAT\0".as_ptr()) as *const u8);
__init[116].control = ((b"WSA RX1 VBAT Enable\0".as_ptr()) as *const u8);
__init[116].source = ((b"WSA_RX INT1 INTERP\0".as_ptr()) as *const u8);
__init[117].sink = ((b"WSA_RX INT1 CHAIN\0".as_ptr()) as *const u8);
__init[117].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[117].source = ((b"WSA_RX INT1 VBAT\0".as_ptr()) as *const u8);
__init[118].sink = ((b"WSA_RX INT1 CHAIN\0".as_ptr()) as *const u8);
__init[118].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[118].source = ((b"WSA_RX INT1 INTERP\0".as_ptr()) as *const u8);
__init[119].sink = ((b"WSA_SPK2 OUT\0".as_ptr()) as *const u8);
__init[119].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[119].source = ((b"WSA_RX INT1 CHAIN\0".as_ptr()) as *const u8);
__init[120].sink = ((b"WSA_SPK2 OUT\0".as_ptr()) as *const u8);
__init[120].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[120].source = ((b"WSA_MCLK\0".as_ptr()) as *const u8);
__init } };
    pub static pbr_vth1_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (81 as i32);
__init[0][1][1] = (92 as i32);
__init[0][1][2] = (106 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (121 as i32);
__init[0][2][1] = (148 as i32);
__init[0][2][2] = (144 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (158 as i32);
__init[0][3][1] = (193 as i32);
__init[0][3][2] = (192 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (96 as i32);
__init[1][1][1] = (109 as i32);
__init[1][1][2] = (126 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (143 as i32);
__init[1][2][1] = (148 as i32);
__init[1][2][2] = (203 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (188 as i32);
__init[1][3][1] = (198 as i32);
__init[1][3][2] = (255 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (106 as i32);
__init[2][1][1] = (130 as i32);
__init[2][1][2] = (150 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (144 as i32);
__init[2][2][1] = (209 as i32);
__init[2][2][2] = (241 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (192 as i32);
__init[2][3][1] = (255 as i32);
__init[2][3][2] = (255 as i32);
__init[2][3][3] = (0 as i32);
__init[3][0][0] = (0 as i32);
__init[3][0][1] = (0 as i32);
__init[3][0][2] = (0 as i32);
__init[3][0][3] = (0 as i32);
__init[3][1][0] = (135 as i32);
__init[3][1][1] = (154 as i32);
__init[3][1][2] = (178 as i32);
__init[3][1][3] = (0 as i32);
__init[3][2][0] = (202 as i32);
__init[3][2][1] = (248 as i32);
__init[3][2][2] = (255 as i32);
__init[3][2][3] = (0 as i32);
__init[3][3][0] = (255 as i32);
__init[3][3][1] = (255 as i32);
__init[3][3][2] = (255 as i32);
__init[3][3][3] = (0 as i32);
__init[4][0][0] = (0 as i32);
__init[4][0][1] = (0 as i32);
__init[4][0][2] = (0 as i32);
__init[4][0][3] = (0 as i32);
__init[4][1][0] = (160 as i32);
__init[4][1][1] = (183 as i32);
__init[4][1][2] = (211 as i32);
__init[4][1][3] = (0 as i32);
__init[4][2][0] = (240 as i32);
__init[4][2][1] = (255 as i32);
__init[4][2][2] = (255 as i32);
__init[4][2][3] = (0 as i32);
__init[4][3][0] = (255 as i32);
__init[4][3][1] = (255 as i32);
__init[4][3][2] = (255 as i32);
__init[4][3][3] = (0 as i32);
__init[5][0][0] = (0 as i32);
__init[5][0][1] = (0 as i32);
__init[5][0][2] = (0 as i32);
__init[5][0][3] = (0 as i32);
__init[5][1][0] = (190 as i32);
__init[5][1][1] = (217 as i32);
__init[5][1][2] = (251 as i32);
__init[5][1][3] = (0 as i32);
__init[5][2][0] = (255 as i32);
__init[5][2][1] = (255 as i32);
__init[5][2][2] = (255 as i32);
__init[5][2][3] = (0 as i32);
__init[5][3][0] = (255 as i32);
__init[5][3][1] = (255 as i32);
__init[5][3][2] = (255 as i32);
__init[5][3][3] = (0 as i32);
__init[6][0][0] = (0 as i32);
__init[6][0][1] = (0 as i32);
__init[6][0][2] = (0 as i32);
__init[6][0][3] = (0 as i32);
__init[6][1][0] = (226 as i32);
__init[6][1][1] = (255 as i32);
__init[6][1][2] = (255 as i32);
__init[6][1][3] = (0 as i32);
__init[6][2][0] = (225 as i32);
__init[6][2][1] = (255 as i32);
__init[6][2][2] = (255 as i32);
__init[6][2][3] = (0 as i32);
__init[6][3][0] = (255 as i32);
__init[6][3][1] = (255 as i32);
__init[6][3][2] = (255 as i32);
__init[6][3][3] = (0 as i32);
__init } };
    pub static pbr_vth2_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (112 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (151 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (196 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (115 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (155 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (201 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (112 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (150 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (195 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth3_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (118 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (157 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (199 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (122 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (162 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (205 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (118 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (157 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (199 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth4_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (125 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (163 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (202 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (129 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (168 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (208 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (125 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (163 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (202 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth5_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (131 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (170 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (205 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (135 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (175 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (211 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (131 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (170 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (205 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth6_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (138 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (176 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (208 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (142 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (182 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (215 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (138 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (176 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (208 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth7_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (144 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (183 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (212 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (148 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (188 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (218 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (0 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (144 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (0 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (183 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (0 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (212 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth8_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (151 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (189 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (215 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (155 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (195 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (221 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (150 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (189 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (215 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth9_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (157 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (196 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (218 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (162 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (201 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (225 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (157 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (195 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (218 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth10_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (163 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (202 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (221 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (168 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (208 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (228 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (163 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (202 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (221 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth11_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (170 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (208 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (225 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (175 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (215 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (231 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (170 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (208 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (224 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth12_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (176 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (215 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (228 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (182 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (221 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (234 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (176 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (215 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (228 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth13_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (183 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (221 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (231 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (188 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (228 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (238 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (183 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (221 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (231 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth14_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (189 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (228 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (234 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (195 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (234 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (241 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (189 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (228 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (234 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static pbr_vth15_data: [[[i32; 4]; 7]; 19] = unsafe { { let mut __init: [[[i32; 4]; 7]; 19] = core::mem::zeroed();
__init[0][0][0] = (0 as i32);
__init[0][0][1] = (0 as i32);
__init[0][0][2] = (0 as i32);
__init[0][0][3] = (0 as i32);
__init[0][1][0] = (0 as i32);
__init[0][1][1] = (0 as i32);
__init[0][1][2] = (196 as i32);
__init[0][1][3] = (0 as i32);
__init[0][2][0] = (0 as i32);
__init[0][2][1] = (0 as i32);
__init[0][2][2] = (234 as i32);
__init[0][2][3] = (0 as i32);
__init[0][3][0] = (0 as i32);
__init[0][3][1] = (0 as i32);
__init[0][3][2] = (237 as i32);
__init[0][3][3] = (0 as i32);
__init[1][0][0] = (0 as i32);
__init[1][0][1] = (0 as i32);
__init[1][0][2] = (0 as i32);
__init[1][0][3] = (0 as i32);
__init[1][1][0] = (0 as i32);
__init[1][1][1] = (201 as i32);
__init[1][1][2] = (0 as i32);
__init[1][1][3] = (0 as i32);
__init[1][2][0] = (0 as i32);
__init[1][2][1] = (241 as i32);
__init[1][2][2] = (0 as i32);
__init[1][2][3] = (0 as i32);
__init[1][3][0] = (0 as i32);
__init[1][3][1] = (244 as i32);
__init[1][3][2] = (0 as i32);
__init[1][3][3] = (0 as i32);
__init[2][0][0] = (0 as i32);
__init[2][0][1] = (0 as i32);
__init[2][0][2] = (0 as i32);
__init[2][0][3] = (0 as i32);
__init[2][1][0] = (195 as i32);
__init[2][1][1] = (0 as i32);
__init[2][1][2] = (0 as i32);
__init[2][1][3] = (0 as i32);
__init[2][2][0] = (234 as i32);
__init[2][2][1] = (0 as i32);
__init[2][2][2] = (0 as i32);
__init[2][2][3] = (0 as i32);
__init[2][3][0] = (237 as i32);
__init[2][3][1] = (0 as i32);
__init[2][3][2] = (0 as i32);
__init[2][3][3] = (0 as i32);
__init } };
    pub static lpass_cdc_wsa_macro_reg_init: [lpass_cdc_wsa_macro_reg_mask_val; 38] = unsafe { { let mut __init: [lpass_cdc_wsa_macro_reg_mask_val; 38] = core::mem::zeroed();
__init[0].reg = (((9480 as i32)) as u16);
__init[0].mask = (((63 as i32)) as u8);
__init[0].val = (((18 as i32)) as u8);
__init[1].reg = (((9484 as i32)) as u16);
__init[1].mask = (((28 as i32)) as u8);
__init[1].val = (((8 as i32)) as u8);
__init[2].reg = (((9628 as i32)) as u16);
__init[2].mask = (((62 as i32)) as u8);
__init[2].val = (((46 as i32)) as u8);
__init[3].reg = (((9544 as i32)) as u16);
__init[3].mask = (((63 as i32)) as u8);
__init[3].val = (((18 as i32)) as u8);
__init[4].reg = (((9548 as i32)) as u16);
__init[4].mask = (((28 as i32)) as u8);
__init[4].val = (((8 as i32)) as u8);
__init[5].reg = (((9724 as i32)) as u16);
__init[5].mask = (((62 as i32)) as u8);
__init[5].val = (((46 as i32)) as u8);
__init[6].reg = (((9476 as i32)) as u16);
__init[6].mask = (((112 as i32)) as u8);
__init[6].val = (((88 as i32)) as u8);
__init[7].reg = (((9540 as i32)) as u16);
__init[7].mask = (((112 as i32)) as u8);
__init[7].val = (((88 as i32)) as u8);
__init[8].reg = (((9224 as i32)) as u16);
__init[8].mask = (((8 as i32)) as u8);
__init[8].val = (((8 as i32)) as u8);
__init[9].reg = (((9352 as i32)) as u16);
__init[9].mask = (((8 as i32)) as u8);
__init[9].val = (((8 as i32)) as u8);
__init[10].reg = (((8324 as i32)) as u16);
__init[10].mask = (((2 as i32)) as u8);
__init[10].val = (((2 as i32)) as u8);
__init[11].reg = (((8324 as i32)) as u16);
__init[11].mask = (((1 as i32)) as u8);
__init[11].val = (((1 as i32)) as u8);
__init[12].reg = (((8776 as i32)) as u16);
__init[12].mask = (((1 as i32)) as u8);
__init[12].val = (((1 as i32)) as u8);
__init[13].reg = (((8808 as i32)) as u16);
__init[13].mask = (((1 as i32)) as u8);
__init[13].val = (((1 as i32)) as u8);
__init[14].reg = (((8840 as i32)) as u16);
__init[14].mask = (((1 as i32)) as u8);
__init[14].val = (((1 as i32)) as u8);
__init[15].reg = (((8872 as i32)) as u16);
__init[15].mask = (((1 as i32)) as u8);
__init[15].val = (((1 as i32)) as u8);
__init[16].reg = (((9220 as i32)) as u16);
__init[16].mask = (((1 as i32)) as u8);
__init[16].val = (((1 as i32)) as u8);
__init[17].reg = (((9348 as i32)) as u16);
__init[17].mask = (((1 as i32)) as u8);
__init[17].val = (((1 as i32)) as u8);
__init[18].reg = (((9244 as i32)) as u16);
__init[18].mask = (((1 as i32)) as u8);
__init[18].val = (((1 as i32)) as u8);
__init[19].reg = (((9372 as i32)) as u16);
__init[19].mask = (((1 as i32)) as u8);
__init[19].val = (((1 as i32)) as u8);
__init[20].reg = (((11012 as i32)) as u16);
__init[20].mask = (((63 as i32)) as u8);
__init[20].val = (((15 as i32)) as u8);
__init[21].reg = (((11076 as i32)) as u16);
__init[21].mask = (((255 as i32)) as u8);
__init[21].val = (((66 as i32)) as u8);
__init[22].reg = (((11220 as i32)) as u16);
__init[22].mask = (((255 as i32)) as u8);
__init[22].val = (((252 as i32)) as u8);
__init[23].reg = (((11224 as i32)) as u16);
__init[23].mask = (((240 as i32)) as u8);
__init[23].val = (((96 as i32)) as u8);
__init[24].reg = (((11088 as i32)) as u16);
__init[24].mask = (((112 as i32)) as u8);
__init[24].val = (((64 as i32)) as u8);
__init[25].reg = (((11084 as i32)) as u16);
__init[25].mask = (((3 as i32)) as u8);
__init[25].val = (((1 as i32)) as u8);
__init[26].reg = (((11096 as i32)) as u16);
__init[26].mask = (((31 as i32)) as u8);
__init[26].val = (((21 as i32)) as u8);
__init[27].reg = (((11120 as i32)) as u16);
__init[27].mask = (((63 as i32)) as u8);
__init[27].val = (((15 as i32)) as u8);
__init[28].reg = (((11184 as i32)) as u16);
__init[28].mask = (((255 as i32)) as u8);
__init[28].val = (((66 as i32)) as u8);
__init[29].reg = (((11228 as i32)) as u16);
__init[29].mask = (((255 as i32)) as u8);
__init[29].val = (((252 as i32)) as u8);
__init[30].reg = (((11232 as i32)) as u16);
__init[30].mask = (((240 as i32)) as u8);
__init[30].val = (((96 as i32)) as u8);
__init[31].reg = (((11192 as i32)) as u16);
__init[31].mask = (((112 as i32)) as u8);
__init[31].val = (((64 as i32)) as u8);
__init[32].reg = (((11188 as i32)) as u16);
__init[32].mask = (((3 as i32)) as u8);
__init[32].val = (((1 as i32)) as u8);
__init[33].reg = (((11100 as i32)) as u16);
__init[33].mask = (((31 as i32)) as u8);
__init[33].val = (((21 as i32)) as u8);
__init[34].reg = (((11196 as i32)) as u16);
__init[34].mask = (((255 as i32)) as u8);
__init[34].val = (((42 as i32)) as u8);
__init[35].reg = (((11092 as i32)) as u16);
__init[35].mask = (((63 as i32)) as u8);
__init[35].val = (((27 as i32)) as u8);
__init[36].reg = (((11204 as i32)) as u16);
__init[36].mask = (((15 as i32)) as u8);
__init[36].val = (((5 as i32)) as u8);
__init[37].reg = (((10120 as i32)) as u16);
__init[37].mask = (((255 as i32)) as u8);
__init[37].val = (((29 as i32)) as u8);
__init } };
    pub static mut wsa_cooling_ops: thermal_cooling_device_ops = unsafe { { let mut __init: thermal_cooling_device_ops = core::mem::zeroed();
__init.get_max_state = Some(lpass_cdc_wsa_macro_get_max_state);
__init.get_cur_state = Some(lpass_cdc_wsa_macro_get_cur_state);
__init.set_cur_state = Some(lpass_cdc_wsa_macro_set_cur_state);
__init } };
    pub static lpass_cdc_wsa_macro_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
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
__init[0].compatible[15] = 119u8;
__init[0].compatible[16] = 115u8;
__init[0].compatible[17] = 97u8;
__init[0].compatible[18] = 45u8;
__init[0].compatible[19] = 109u8;
__init[0].compatible[20] = 97u8;
__init[0].compatible[21] = 99u8;
__init[0].compatible[22] = 114u8;
__init[0].compatible[23] = 111u8;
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
    pub static mut lpass_cdc_wsa_macro_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"lpass_cdc_wsa_macro\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.pm = (((&raw const (lpass_cdc_dev_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (lpass_cdc_wsa_macro_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(lpass_cdc_wsa_macro_probe);
__init.remove = Some(lpass_cdc_wsa_macro_remove);
__init } };
}
use __globals::comp_setting_table;
use __globals::int_prim_sample_rate_val;
use __globals::int_mix_sample_rate_val;
use __globals::lpass_cdc_wsa_macro_dai;
use __globals::digital_gain;
use __globals::rx_text;
use __globals::rx_mix_text;
use __globals::rx_mix_ec_text;
use __globals::rx_mux_text;
use __globals::rx_sidetone_mix_text;
use __globals::lpass_cdc_wsa_macro_vbat_bcl_gsm_mode_text;
use __globals::lpass_cdc_wsa_macro_comp_mode_text;
use __globals::__kforge_cl_0;
use __globals::wsa_int0_vbat_mix_switch;
use __globals::__kforge_cl_1;
use __globals::wsa_int1_vbat_mix_switch;
use __globals::lpass_cdc_wsa_macro_vbat_bcl_gsm_mode_enum;
use __globals::lpass_cdc_wsa_macro_comp_mode_enum;
use __globals::rx0_prim_inp0_chain_enum;
use __globals::rx0_prim_inp1_chain_enum;
use __globals::rx0_prim_inp2_chain_enum;
use __globals::rx0_mix_chain_enum;
use __globals::rx0_sidetone_mix_enum;
use __globals::rx0_prim_inp0_mux;
use __globals::rx0_prim_inp1_mux;
use __globals::rx0_prim_inp2_mux;
use __globals::rx0_mix_mux;
use __globals::rx0_sidetone_mix_mux;
use __globals::rx1_prim_inp0_chain_enum;
use __globals::rx1_prim_inp1_chain_enum;
use __globals::rx1_prim_inp2_chain_enum;
use __globals::rx1_mix_chain_enum;
use __globals::rx1_prim_inp0_mux;
use __globals::rx1_prim_inp1_mux;
use __globals::rx1_prim_inp2_mux;
use __globals::rx1_mix_mux;
use __globals::rx_mix_ec0_enum;
use __globals::rx_mix_ec1_enum;
use __globals::rx_mix_ec0_mux;
use __globals::rx_mix_ec1_mux;
use __globals::lpass_cdc_wsa_macro_dai_ops;
use __globals::__kforge_cl_2;
use __globals::__kforge_cl_3;
use __globals::__kforge_cl_4;
use __globals::__kforge_cl_5;
use __globals::__kforge_cl_6;
use __globals::__kforge_cl_7;
use __globals::__kforge_cl_8;
use __globals::__kforge_cl_9;
use __globals::__kforge_cl_10;
use __globals::__kforge_cl_11;
use __globals::__kforge_cl_12;
use __globals::__kforge_cl_13;
use __globals::__kforge_cl_14;
use __globals::__kforge_cl_15;
use __globals::__kforge_cl_16;
use __globals::lpass_cdc_wsa_macro_snd_controls;
use __globals::rx_mux_enum;
use __globals::rx_mux;
use __globals::__kforge_cl_17;
use __globals::__kforge_cl_18;
use __globals::aif_vi_mixer;
use __globals::__kforge_cl_19;
use __globals::__kforge_cl_20;
use __globals::aif_cps_mixer;
use __globals::lpass_cdc_wsa_macro_dapm_widgets;
use __globals::wsa_audio_map;
use __globals::pbr_vth1_data;
use __globals::pbr_vth2_data;
use __globals::pbr_vth3_data;
use __globals::pbr_vth4_data;
use __globals::pbr_vth5_data;
use __globals::pbr_vth6_data;
use __globals::pbr_vth7_data;
use __globals::pbr_vth8_data;
use __globals::pbr_vth9_data;
use __globals::pbr_vth10_data;
use __globals::pbr_vth11_data;
use __globals::pbr_vth12_data;
use __globals::pbr_vth13_data;
use __globals::pbr_vth14_data;
use __globals::pbr_vth15_data;
use __globals::lpass_cdc_wsa_macro_reg_init;
use __globals::wsa_cooling_ops;
use __globals::lpass_cdc_wsa_macro_dt_match;
use __globals::lpass_cdc_dev_pm_ops;
use __globals::lpass_cdc_wsa_macro_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, lpass_cdc_wsa_macro_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, lpass_cdc_wsa_macro_driver_exit");

// source line 552
unsafe extern "C" fn lpass_cdc_wsa_macro_get_data(mut component: *mut snd_soc_component, mut wsa_dev: *mut *mut device, mut wsa_priv: *mut *mut lpass_cdc_wsa_macro_priv, mut func_name: *const u8) -> bool {
    (*(wsa_dev)) = lpass_cdc_get_device_ptr((*(component)).dev, (((2 as i32)) as u16));
    if (!(!((*(wsa_dev))).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_get_data\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: null device for macro!\n\0".as_ptr()) as *const u8), func_name);
 };
            }
        }
        return ((0 as i32)) != 0;
    }
    (*(wsa_priv)) = ((dev_get_drvdata((((*(wsa_dev))) as *const device))) as *mut lpass_cdc_wsa_macro_priv);
    if (((!(!((*(wsa_priv))).is_null()))) || ((!(!((*((*(wsa_priv)))).component).is_null())))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_get_data\0".as_ptr()) as *const u8))) != 0 {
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

// source line 573
unsafe extern "C" fn lpass_cdc_wsa_macro_set_port_map(mut component: *mut snd_soc_component, mut usecase: u32, mut size: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut port_cfg: swrm_port_config = core::mem::zeroed::<swrm_port_config>();
    let mut ret: i32 = (0 as i32);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_set_port_map\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (port_cfg))) as *mut swrm_port_config)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (port_cfg).uc = usecase;
    (port_cfg).size = size;
    (port_cfg).params = data;
    if !((*(wsa_priv)).swr_ctrl_data).is_null() {
        ret = swrm_wcd_notify(((*((*(wsa_priv)).swr_ctrl_data).wrapping_offset(((0 as i32)) as isize))).wsa_swr_pdev, (((9 as i32)) as u32), (((((&raw mut (port_cfg))) as *mut swrm_port_config)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 597
unsafe extern "C" fn lpass_cdc_wsa_macro_set_prim_interpolator_rate(mut dai: *mut snd_soc_dai, mut int_prim_fs_rate_reg_val: u8, mut sample_rate: u32) -> i32 {
    let mut int_1_mix1_inp: u8 = 0 as u8;
    let mut j: u32 = 0 as u32;
    let mut port: u32 = 0 as u32;
    let mut int_mux_cfg0: u16 = 0 as u16;
    let mut int_mux_cfg1: u16 = 0 as u16;
    let mut int_fs_reg: u16 = 0 as u16;
    let mut int_mux_cfg0_val: u8 = 0 as u8;
    let mut int_mux_cfg1_val: u8 = 0 as u8;
    let mut inp0_sel: u8 = 0 as u8;
    let mut inp1_sel: u8 = 0 as u8;
    let mut inp2_sel: u8 = 0 as u8;
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_set_prim_interpolator_rate\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        port = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = port; let __nv = (__old).wrapping_add(1); port = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64), (((9 as i32)) as u64), ((port) as u64))) as u32); port = __v; __v }; ((port) < ((((9 as i32)) as u32))) }) { break '__kf_loop_1; }
            int_1_mix1_inp = ((port) as u8);
            if ((((((int_1_mix1_inp) as i32)) < ((0 as i32)))) || (((((int_1_mix1_inp) as i32)) > ((9 as i32))))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_set_prim_interpolator_rate\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((wsa_dev) as *const device), ((b"%s: Invalid RX port, Dai ID is %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_set_prim_interpolator_rate\0".as_ptr()) as *const u8), (*(dai)).id);
 };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            int_mux_cfg0 = (((8448 as i32)) as u16);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                    int_mux_cfg1 = ((((((int_mux_cfg0) as i32)).wrapping_add((4 as i32)))) as u16);
                    int_mux_cfg0_val = ((snd_soc_component_read(component, ((int_mux_cfg0) as u32))) as u8);
                    int_mux_cfg1_val = ((snd_soc_component_read(component, ((int_mux_cfg1) as u32))) as u8);
                    inp0_sel = ((((((int_mux_cfg0_val) as i32)) & ((7 as i32)))) as u8);
                    inp1_sel = ((((((((int_mux_cfg0_val) as i32)) >> (((3 as i32)) as u32))) & ((7 as i32)))) as u8);
                    inp2_sel = ((((((((int_mux_cfg1_val) as i32)) >> (((3 as i32)) as u32))) & ((7 as i32)))) as u8);
                    if ((((((((inp0_sel) as i32)) == (((((int_1_mix1_inp) as i32)).wrapping_add((1 as i32)))))) || (((((inp1_sel) as i32)) == (((((int_1_mix1_inp) as i32)).wrapping_add((1 as i32)))))))) || (((((inp2_sel) as i32)) == (((((int_1_mix1_inp) as i32)).wrapping_add((1 as i32))))))) {
                        int_fs_reg = (((((((9216 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(j))))) as u16);
                        {  };
                        {  };
                        snd_soc_component_update_bits(component, ((int_fs_reg) as u32), (((15 as i32)) as u32), ((int_prim_fs_rate_reg_val) as u32));
                    }
                    { let __old = int_mux_cfg0; let __nv = __old.wrapping_add((((8 as i32)) as u16)); int_mux_cfg0 = __nv; __nv };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 670
unsafe extern "C" fn lpass_cdc_wsa_macro_set_mix_interpolator_rate(mut dai: *mut snd_soc_dai, mut int_mix_fs_rate_reg_val: u8, mut sample_rate: u32) -> i32 {
    let mut int_2_inp: u8 = 0 as u8;
    let mut j: u32 = 0 as u32;
    let mut port: u32 = 0 as u32;
    let mut int_mux_cfg1: u16 = 0 as u16;
    let mut int_fs_reg: u16 = 0 as u16;
    let mut int_mux_cfg1_val: u8 = 0 as u8;
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_set_mix_interpolator_rate\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        port = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = port; let __nv = (__old).wrapping_add(1); port = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64), (((9 as i32)) as u64), ((port) as u64))) as u32); port = __v; __v }; ((port) < ((((9 as i32)) as u32))) }) { break '__kf_loop_1; }
            int_2_inp = ((port) as u8);
            if ((((((int_2_inp) as i32)) < ((0 as i32)))) || (((((int_2_inp) as i32)) > ((3 as i32))))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_set_mix_interpolator_rate\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((wsa_dev) as *const device), ((b"%s: Invalid RX port, Dai ID is %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_set_mix_interpolator_rate\0".as_ptr()) as *const u8), (*(dai)).id);
 };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            int_mux_cfg1 = (((8452 as i32)) as u16);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                    int_mux_cfg1_val = ((((snd_soc_component_read(component, ((int_mux_cfg1) as u32))) & ((((7 as i32)) as u32)))) as u8);
                    if ((((int_mux_cfg1_val) as i32)) == (((((int_2_inp) as i32)).wrapping_add((1 as i32))))) {
                        int_fs_reg = (((((((9240 as i32)) as u32)).wrapping_add((((((128 as i32)) as u32)).wrapping_mul(j))))) as u16);
                        {  };
                        {  };
                        snd_soc_component_update_bits(component, ((int_fs_reg) as u32), (((15 as i32)) as u32), ((int_mix_fs_rate_reg_val) as u32));
                    }
                    { let __old = int_mux_cfg1; let __nv = __old.wrapping_add((((8 as i32)) as u16)); int_mux_cfg1 = __nv; __nv };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 725
unsafe extern "C" fn lpass_cdc_wsa_macro_set_interpolator_rate(mut dai: *mut snd_soc_dai, mut sample_rate: u32) -> i32 {
    let mut rate_val: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_prim_rate: {
        rate_val = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_1; }
                if ((sample_rate) == (((((*((((&raw mut (int_mix_sample_rate_val))) as *mut interp_sample_rate)).wrapping_offset((i) as isize))).sample_rate) as u32))) {
                    rate_val = ((*((((&raw mut (int_mix_sample_rate_val))) as *mut interp_sample_rate)).wrapping_offset((i) as isize))).rate_val;
                    break '__kf_loop_1;
                }
            }
        }
        if ((((((i) as u64)) == ((3 as u64)))) || (((rate_val) < ((0 as i32))))) {
            break '__lbl_prim_rate;
        }
        ret = lpass_cdc_wsa_macro_set_mix_interpolator_rate(dai, ((rate_val) as u8), sample_rate);
    } // label: prim_rate
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((9 as u64)))) { break '__kf_loop_2; }
            if ((sample_rate) == (((((*((((&raw mut (int_prim_sample_rate_val))) as *mut interp_sample_rate)).wrapping_offset((i) as isize))).sample_rate) as u32))) {
                rate_val = ((*((((&raw mut (int_prim_sample_rate_val))) as *mut interp_sample_rate)).wrapping_offset((i) as isize))).rate_val;
                break '__kf_loop_2;
            }
        }
    }
    if ((((((i) as u64)) == ((9 as u64)))) || (((rate_val) < ((0 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = lpass_cdc_wsa_macro_set_prim_interpolator_rate(dai, ((rate_val) as u8), sample_rate);
    return ret;
    0 as i32
}

// source line 763
unsafe extern "C" fn lpass_cdc_wsa_macro_hw_params(mut substream: *mut snd_pcm_substream, mut params: *mut snd_pcm_hw_params, mut dai: *mut snd_soc_dai) -> i32 {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut ret: i32 = 0 as i32;
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_hw_params\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    wsa_priv = ((dev_get_drvdata(((wsa_dev) as *const device))) as *mut lpass_cdc_wsa_macro_priv);
    if (!(!(wsa_priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    match (((*(substream)).stream) as i128) {
        0 => '__kf_sw_1: {
            ret = lpass_cdc_wsa_macro_set_interpolator_rate(dai, params_rate(((params) as *const snd_pcm_hw_params)));
            if (ret) != 0 {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_hw_params\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: cannot set sample rate: %u\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_hw_params\0".as_ptr()) as *const u8), params_rate(((params) as *const snd_pcm_hw_params)));
 };
                    }
                }
                return ret;
            }
            match ((params_width(((params) as *const snd_pcm_hw_params))) as i128) {
                16 => '__kf_sw_2: {
                    (*((((&raw mut (*(wsa_priv)).bit_width)) as *mut u16)).wrapping_offset(((*(dai)).id) as isize)) = (((16 as i32)) as u16);
                    break '__kf_sw_2;
                },
                24 => '__kf_sw_2: {
                    (*((((&raw mut (*(wsa_priv)).bit_width)) as *mut u16)).wrapping_offset(((*(dai)).id) as isize)) = (((24 as i32)) as u16);
                    break '__kf_sw_2;
                },
                32 => '__kf_sw_2: {
                    (*((((&raw mut (*(wsa_priv)).bit_width)) as *mut u16)).wrapping_offset(((*(dai)).id) as isize)) = (((32 as i32)) as u16);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    {
                        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_hw_params\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid format 0x%x\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_hw_params\0".as_ptr()) as *const u8), params_width(((params) as *const snd_pcm_hw_params)));
 };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                },
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (((*(dai)).id) == ((3 as i32))) {
                (*(wsa_priv)).pcm_rate_vi = params_rate(((params) as *const snd_pcm_hw_params));
            }
            match ((params_width(((params) as *const snd_pcm_hw_params))) as i128) {
                16 => '__kf_sw_3: {
                    (*((((&raw mut (*(wsa_priv)).bit_width)) as *mut u16)).wrapping_offset(((*(dai)).id) as isize)) = (((16 as i32)) as u16);
                    break '__kf_sw_3;
                },
                24 => '__kf_sw_3: {
                    (*((((&raw mut (*(wsa_priv)).bit_width)) as *mut u16)).wrapping_offset(((*(dai)).id) as isize)) = (((24 as i32)) as u16);
                    break '__kf_sw_3;
                },
                32 => '__kf_sw_3: {
                    (*((((&raw mut (*(wsa_priv)).bit_width)) as *mut u16)).wrapping_offset(((*(dai)).id) as isize)) = (((32 as i32)) as u16);
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    {
                        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_hw_params\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid format 0x%x\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_hw_params\0".as_ptr()) as *const u8), params_width(((params) as *const snd_pcm_hw_params)));
 };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 834
unsafe extern "C" fn lpass_cdc_wsa_macro_get_channel_map(mut dai: *const snd_soc_dai, mut tx_num: *mut u32, mut tx_slot: *mut u32, mut rx_num: *mut u32, mut rx_slot: *mut u32) -> i32 {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut val: u16 = (0 as u16);
    let mut mask: u16 = (0 as u16);
    let mut cnt: u16 = (0 as u16);
    let mut temp: u16 = (0 as u16);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_get_channel_map\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    wsa_priv = ((dev_get_drvdata(((wsa_dev) as *const device))) as *mut lpass_cdc_wsa_macro_priv);
    if (!(!(wsa_priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(dai)).id) as i128) {
        3 => '__kf_sw_1: {
            {
                temp = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = temp; let __nv = (__old).wrapping_add(1); temp = __nv; __old }; }
                    if !({ { let __v: u16 = ((find_next_bit((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64), (((2 as i32)) as u64), ((temp) as u64))) as u16); temp = __v; __v }; ((((temp) as i32)) < ((2 as i32))) }) { break '__kf_loop_2; }
                    { let __old = mask; let __nv = (__old | ((((((1 as i32)) << ((((temp) as i32)) as u32))) as u16))); mask = __nv; __nv };
                    if (((({ let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }) as i32)) == ((2 as i32))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if (((((mask) as i32)) & ((12 as i32)))) != 0 {
                mask = ((((((mask) as i32)) >> (((2 as i32)) as u32))) as u16);
            }
            (*(tx_slot)) = ((mask) as u32);
            (*(tx_num)) = ((cnt) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(tx_slot)) = (((*((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as u32);
            (*(tx_num)) = (((*((((&raw mut (*(wsa_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(rx_slot)) = (((1 as i32)) as u32);
            (*(rx_num)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 | 2 => '__kf_sw_1: {
            {
                temp = (0 as u16);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = temp; let __nv = (__old).wrapping_add(1); temp = __nv; __old }; }
                    if !({ { let __v: u16 = ((find_next_bit((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64), (((9 as i32)) as u64), ((temp) as u64))) as u16); temp = __v; __v }; ((((temp) as i32)) < ((9 as i32))) }) { break '__kf_loop_3; }
                    { let __old = mask; let __nv = (__old | ((((((1 as i32)) << ((((temp) as i32)) as u32))) as u16))); mask = __nv; __nv };
                    if (((({ let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }) as i32)) == ((2 as i32))) {
                        break '__kf_loop_3;
                    }
                }
            }
            if (((((mask) as i32)) & ((12 as i32)))) != 0 {
                mask = ((((((mask) as i32)) >> (((2 as i32)) as u32))) as u16);
            }
            (*(rx_slot)) = ((mask) as u32);
            (*(rx_num)) = ((cnt) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            val = ((snd_soc_component_read(component, (((8464 as i32)) as u32))) as u16);
            if (((((val) as i32)) & ((24 as i32)))) != 0 {
                { let __old = mask; let __nv = (__old | ((((2 as i32)) as u16))); mask = __nv; __nv };
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            }
            if (((((val) as i32)) & ((3 as i32)))) != 0 {
                { let __old = mask; let __nv = (__old | ((((1 as i32)) as u16))); mask = __nv; __nv };
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            }
            (*(tx_slot)) = ((mask) as u32);
            (*(tx_num)) = ((cnt) as u32);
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_get_channel_map\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((wsa_dev) as *const device), ((b"%s: Invalid AIF\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_get_channel_map\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
    }
    {  };
    return (0 as i32);
}

// source line 909
unsafe extern "C" fn lpass_cdc_wsa_unmute_interpolator(mut dai: *mut snd_soc_dai) {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut j: u16 = (0 as u16);
    let mut reg: u16 = (0 as u16);
    let mut mix_reg: u16 = (0 as u16);
    match (((*(dai)).id) as i128) {
        1 | 2 => '__kf_sw_1: {
            {
                j = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __nv }; }
                    if !(((((j) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                    reg = (((((9216 as i32)).wrapping_add(((((j) as i32)).wrapping_mul((128 as i32)))))) as u16);
                    mix_reg = (((((9240 as i32)).wrapping_add(((((j) as i32)).wrapping_mul((128 as i32)))))) as u16);
                    snd_soc_component_update_bits(component, ((reg) as u32), (((16 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, ((mix_reg) as u32), (((16 as i32)) as u32), (0 as u32));
                }
            }
        },
        _ => {}
    }
}

// source line 929
unsafe extern "C" fn lpass_cdc_wsa_macro_mute_stream(mut dai: *mut snd_soc_dai, mut mute: i32, mut stream: i32) -> i32 {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut adie_lb: bool = ((0 as i32)) != 0;
    let mut temp: u32 = 0 as u32;
    if (mute) != 0 {
        return (0 as i32);
    }
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_mute_stream\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(dai)).id) as i128) {
        1 | 2 => '__kf_sw_1: {
            lpass_cdc_wsa_pa_on(wsa_dev, adie_lb);
            lpass_cdc_wsa_unmute_interpolator(dai);
            queue_delayed_work(system_freezable_wq, (((&raw mut ((*(wsa_priv)).wsa_vi_dec_enable_work).dwork)) as *mut delayed_work), msecs_to_jiffies((((5 as i32)) as u32)));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0))) && (!((*(wsa_priv)).wsa_fs_reg_base).is_null())) {
        temp = ioread32((((*(wsa_priv)).wsa_fs_reg_base) as *const core::ffi::c_void));
        if ((temp) != ((0 as u32))) {
            temp = (0 as u32);
            iowrite32(temp, (((*(wsa_priv)).wsa_fs_reg_base) as *mut core::ffi::c_void));
        }
        {  };
    }
    return (0 as i32);
}

// source line 970
unsafe extern "C" fn lpass_cdc_wsa_macro_mclk_enable(mut wsa_priv: *mut lpass_cdc_wsa_macro_priv, mut mclk_enable: bool, mut dapm: bool) -> i32 {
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
        regmap = dev_get_regmap((*((*(wsa_priv)).dev)).parent, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
        ret = (0 as i32);
        if ((regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: regmap is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {  };
        mutex_lock((((&raw mut (*(wsa_priv)).mclk_lock)) as *mut mutex));
        if mclk_enable {
            if (((((*(wsa_priv)).wsa_mclk_users) as i32)) == ((0 as i32))) {
                ret = lpass_cdc_clk_rsc_request_clock((*(wsa_priv)).dev, (((*(wsa_priv)).default_clk_id) as i32), (((*(wsa_priv)).default_clk_id) as i32), ((1 as i32)) != 0);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: wsa request clock enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__lbl_exit;
                }
                lpass_cdc_clk_rsc_fs_gen_request((*(wsa_priv)).dev, ((1 as i32)) != 0);
                regcache_mark_dirty(regmap);
                regcache_sync_region(regmap, (((8192 as i32)) as u32), (((11236 as i32)) as u32));
                regmap_update_bits(regmap, (((8328 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                regmap_update_bits(regmap, (((8192 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                regmap_update_bits(regmap, (((8196 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                regmap_update_bits(regmap, (((8196 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                regmap_update_bits(regmap, (((8196 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            }
            { let __lp = ((&raw mut (*(wsa_priv)).wsa_mclk_users)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if (((((*(wsa_priv)).wsa_mclk_users) as i32)) <= ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: clock already disabled\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                    }
                }
                (*(wsa_priv)).wsa_mclk_users = (0 as u16);
                break '__lbl_exit;
            }
            { let __lp = ((&raw mut (*(wsa_priv)).wsa_mclk_users)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((((*(wsa_priv)).wsa_mclk_users) as i32)) == ((0 as i32))) {
                regmap_update_bits(regmap, (((8196 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                regmap_update_bits(regmap, (((8192 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                lpass_cdc_clk_rsc_fs_gen_request((*(wsa_priv)).dev, ((0 as i32)) != 0);
                lpass_cdc_clk_rsc_request_clock((*(wsa_priv)).dev, (((*(wsa_priv)).default_clk_id) as i32), (((*(wsa_priv)).default_clk_id) as i32), ((0 as i32)) != 0);
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(wsa_priv)).mclk_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1051
unsafe extern "C" fn lpass_cdc_wsa_macro_mclk_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut ret: i32 = (0 as i32);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_mclk_event\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            ret = lpass_cdc_wsa_macro_mclk_enable(wsa_priv, ((1 as i32)) != 0, ((1 as i32)) != 0);
            if (ret) != 0 {
                (*(wsa_priv)).dapm_mclk_enable = ((0 as i32)) != 0;
            } else {
                (*(wsa_priv)).dapm_mclk_enable = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (*(wsa_priv)).dapm_mclk_enable {
                lpass_cdc_wsa_macro_mclk_enable(wsa_priv, ((0 as i32)) != 0, ((1 as i32)) != 0);
                (*(wsa_priv)).dapm_mclk_enable = ((0 as i32)) != 0;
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_mclk_event\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: invalid DAPM event %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_mclk_event\0".as_ptr()) as *const u8), event);
 };
                }
            }
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 1086
unsafe extern "C" fn lpass_cdc_wsa_macro_event_handler(mut component: *mut snd_soc_component, mut event: u16, mut data: u32) -> i32 {
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut ret: i32 = (0 as i32);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_event_handler\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((((event) as i32)) as i128) {
        4 => '__kf_sw_1: {
            (*(wsa_priv)).pre_dev_up = ((0 as i32)) != 0;
            if !((*(wsa_priv)).swr_ctrl_data).is_null() {
                swrm_wcd_notify(((*((*(wsa_priv)).swr_ctrl_data).wrapping_offset(((0 as i32)) as isize))).wsa_swr_pdev, (((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            if (((!(pm_runtime_enabled(wsa_dev)))) || ((!(pm_runtime_suspended(wsa_dev))))) {
                ret = lpass_cdc_runtime_suspend(wsa_dev);
                if (!((ret) != 0)) {
                    pm_runtime_disable(wsa_dev);
                    pm_runtime_set_suspended(wsa_dev);
                    pm_runtime_enable(wsa_dev);
                }
            }
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(wsa_priv)).pre_dev_up = ((1 as i32)) != 0;
            (*(wsa_priv)).reset_swr = ((1 as i32)) != 0;
            if !((*(wsa_priv)).swr_ctrl_data).is_null() {
                swrm_wcd_notify(((*((*(wsa_priv)).swr_ctrl_data).wrapping_offset(((0 as i32)) as isize))).wsa_swr_pdev, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            lpass_cdc_rsc_clk_reset(wsa_dev, (2 as i32));
            lpass_cdc_rsc_clk_reset(wsa_dev, (6 as i32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1133
unsafe extern "C" fn lpass_cdc_wsa_macro_enable_vi_decimator(mut work: *mut work_struct) {
    let mut unmute_delayed_work: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut wsa_vi_dec_enable_work: *mut wsa_vi_dec_enable_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wsa_vi_dec_enable_work);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut val: u8 = (0 as u8);
    unmute_delayed_work = to_delayed_work(work);
    wsa_vi_dec_enable_work = { {
}
(((((((unmute_delayed_work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wsa_vi_dec_enable_work) };
    wsa_priv = (*(wsa_vi_dec_enable_work)).wsa_priv;
    component = (*(wsa_priv)).component;
    lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_enable_vi_decimator\0".as_ptr()) as *const u8));
    usleep_range((((5000 as i32)) as u64), (((5500 as i32)) as u64));
    {  };
    match (((*(wsa_priv)).pcm_rate_vi) as i128) {
        96000 => '__kf_sw_1: {
            val = (((5 as i32)) as u8);
            break '__kf_sw_1;
        },
        48000 => '__kf_sw_1: {
            val = (((4 as i32)) as u8);
            break '__kf_sw_1;
        },
        32000 => '__kf_sw_1: {
            val = (((3 as i32)) as u8);
            break '__kf_sw_1;
        },
        16000 => '__kf_sw_1: {
            val = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            val = (0 as u8);
            break '__kf_sw_1;
        },
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        {  };
        snd_soc_component_update_bits(component, (((8772 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
        snd_soc_component_update_bits(component, (((8804 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
        usleep_range((((1000 as i32)) as u64), (((1500 as i32)) as u64));
        snd_soc_component_update_bits(component, (((8772 as i32)) as u32), (((15 as i32)) as u32), ((val) as u32));
        snd_soc_component_update_bits(component, (((8804 as i32)) as u32), (((15 as i32)) as u32), ((val) as u32));
        snd_soc_component_update_bits(component, (((8772 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
        snd_soc_component_update_bits(component, (((8804 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
        usleep_range((((1000 as i32)) as u64), (((1500 as i32)) as u64));
        snd_soc_component_update_bits(component, (((8772 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((8804 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        {  };
        snd_soc_component_update_bits(component, (((8836 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
        snd_soc_component_update_bits(component, (((8868 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
        usleep_range((((1000 as i32)) as u64), (((1500 as i32)) as u64));
        snd_soc_component_update_bits(component, (((8836 as i32)) as u32), (((15 as i32)) as u32), ((val) as u32));
        snd_soc_component_update_bits(component, (((8868 as i32)) as u32), (((15 as i32)) as u32), ((val) as u32));
        snd_soc_component_update_bits(component, (((8836 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
        snd_soc_component_update_bits(component, (((8868 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
        usleep_range((((1000 as i32)) as u64), (((1500 as i32)) as u64));
        snd_soc_component_update_bits(component, (((8836 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((8868 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
    }
}

// source line 1235
unsafe extern "C" fn lpass_cdc_wsa_macro_disable_vi_feedback(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_disable_vi_feedback\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((event) as i128) {
        8 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                snd_soc_component_update_bits(component, (((8772 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
                snd_soc_component_update_bits(component, (((8804 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
                {  };
                snd_soc_component_update_bits(component, (((8772 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
                snd_soc_component_update_bits(component, (((8804 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
                snd_soc_component_update_bits(component, (((8772 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
                snd_soc_component_update_bits(component, (((8804 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                {  };
                snd_soc_component_update_bits(component, (((8836 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
                snd_soc_component_update_bits(component, (((8868 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
                snd_soc_component_update_bits(component, (((8836 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
                snd_soc_component_update_bits(component, (((8868 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
                snd_soc_component_update_bits(component, (((8836 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
                snd_soc_component_update_bits(component, (((8868 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1301
unsafe extern "C" fn lpass_cdc_wsa_macro_hd2_control(mut component: *mut snd_soc_component, mut reg: u16, mut event: i32) {
    let mut hd2_scale_reg: u16 = 0 as u16;
    let mut hd2_enable_reg: u16 = (0 as u16);
    if ((((reg) as i32)) == ((9216 as i32))) {
        hd2_scale_reg = (((9264 as i32)) as u16);
        hd2_enable_reg = (((9220 as i32)) as u16);
    }
    if ((((reg) as i32)) == ((9344 as i32))) {
        hd2_scale_reg = (((9392 as i32)) as u16);
        hd2_enable_reg = (((9348 as i32)) as u16);
    }
    if (((((hd2_enable_reg) as i32)) != 0) && ((((event) & ((3 as i32)))) != 0)) {
        snd_soc_component_update_bits(component, ((hd2_scale_reg) as u32), (((60 as i32)) as u32), (((16 as i32)) as u32));
        snd_soc_component_update_bits(component, ((hd2_scale_reg) as u32), (((3 as i32)) as u32), (((1 as i32)) as u32));
        snd_soc_component_update_bits(component, ((hd2_enable_reg) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
    }
    if (((((hd2_enable_reg) as i32)) != 0) && ((((event) & ((12 as i32)))) != 0)) {
        snd_soc_component_update_bits(component, ((hd2_enable_reg) as u32), (((4 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((hd2_scale_reg) as u32), (((3 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((hd2_scale_reg) as u32), (((60 as i32)) as u32), (0 as u32));
    }
}

// source line 1335
unsafe extern "C" fn lpass_cdc_wsa_macro_enable_swr(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut ch_cnt: i32 = 0 as i32;
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_enable_swr\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if (((!(!(strnstr((*(w)).name, ((b"RX0\0".as_ptr()) as *const u8), (8u64))).is_null()))) && ((!(((*(wsa_priv)).rx_0_count) != 0)))) {
                { let __lp = ((&raw mut (*(wsa_priv)).rx_0_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            if (((!(!(strnstr((*(w)).name, ((b"RX1\0".as_ptr()) as *const u8), (8u64))).is_null()))) && ((!(((*(wsa_priv)).rx_1_count) != 0)))) {
                { let __lp = ((&raw mut (*(wsa_priv)).rx_1_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            ch_cnt = (((*(wsa_priv)).rx_0_count).wrapping_add((*(wsa_priv)).rx_1_count));
            if !((*(wsa_priv)).swr_ctrl_data).is_null() {
                swrm_wcd_notify(((*((*(wsa_priv)).swr_ctrl_data).wrapping_offset(((0 as i32)) as isize))).wsa_swr_pdev, (((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (((!(!(strnstr((*(w)).name, ((b"RX0\0".as_ptr()) as *const u8), (8u64))).is_null()))) && (((*(wsa_priv)).rx_0_count) != 0)) {
                { let __lp = ((&raw mut (*(wsa_priv)).rx_0_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            if (((!(!(strnstr((*(w)).name, ((b"RX1\0".as_ptr()) as *const u8), (8u64))).is_null()))) && (((*(wsa_priv)).rx_1_count) != 0)) {
                { let __lp = ((&raw mut (*(wsa_priv)).rx_1_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            ch_cnt = (((*(wsa_priv)).rx_0_count).wrapping_add((*(wsa_priv)).rx_1_count));
            break '__kf_sw_1;
        },
        _ => {}
    }
    {  };
    return (0 as i32);
}

// source line 1380
unsafe extern "C" fn lpass_cdc_wsa_macro_enable_mix_path(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut gain_reg: u16 = 0 as u16;
    let mut offset_val: i32 = (0 as i32);
    let mut val: i32 = (0 as i32);
    let mut mix_reg: u16 = (0 as u16);
    let mut reg: u16 = (0 as u16);
    {  };
    if (!((strcmp((*(w)).name, ((b"WSA_RX0 MIX INP\0".as_ptr()) as *const u8))) != 0)) {
        gain_reg = (((9248 as i32)) as u16);
        reg = (((((9216 as i32)).wrapping_add((((128 as i32)).wrapping_mul((((*(w)).shift) as i32)))))) as u16);
        mix_reg = (((((9240 as i32)).wrapping_add((((128 as i32)).wrapping_mul((((*(w)).shift) as i32)))))) as u16);
    } else {
        if (!((strcmp((*(w)).name, ((b"WSA_RX1 MIX INP\0".as_ptr()) as *const u8))) != 0)) {
            gain_reg = (((9376 as i32)) as u16);
            reg = (((((9344 as i32)).wrapping_add((((128 as i32)).wrapping_mul((((*(w)).shift) as i32)))))) as u16);
            mix_reg = (((((9368 as i32)).wrapping_add((((128 as i32)).wrapping_mul((((*(w)).shift) as i32)))))) as u16);
        } else {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_enable_mix_path\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: No gain register avail for %s\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_enable_mix_path\0".as_ptr()) as *const u8), (*(w)).name);
 };
                }
            }
            return (0 as i32);
        }
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, ((mix_reg) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
            usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
            snd_soc_component_update_bits(component, ((mix_reg) as u32), (((64 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((reg) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            snd_soc_component_update_bits(component, ((mix_reg) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            lpass_cdc_wsa_macro_enable_swr(w, kcontrol, event);
            val = ((snd_soc_component_read(component, ((gain_reg) as u32))) as i32);
            { let __old = val; let __nv = __old.wrapping_add(offset_val); val = __nv; __nv };
            snd_soc_component_write(component, ((gain_reg) as u32), ((val) as u32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((*(w)).reg) as u32), (((32 as i32)) as u32), (0 as u32));
            lpass_cdc_wsa_macro_enable_swr(w, kcontrol, event);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1435
unsafe extern "C" fn lpass_cdc_wsa_macro_config_compander(mut component: *mut snd_soc_component, mut comp: i32, mut event: i32) -> i32 {
    let mut comp_ctl0_reg: u16 = 0 as u16;
    let mut comp_ctl8_reg: u16 = 0 as u16;
    let mut rx_path_cfg0_reg: u16 = 0 as u16;
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut comp_settings: *mut lpass_cdc_comp_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_comp_setting);
    let mut mode: u16 = (0 as u16);
    let mut index: u16 = (0 as u16);
    let mut sys_gain: i32 = 0 as i32;
    let mut bat_cfg: i32 = 0 as i32;
    let mut sys_gain_int: i32 = 0 as i32;
    let mut upper_gain: i32 = 0 as i32;
    let mut lower_gain: i32 = 0 as i32;
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_config_compander\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((comp) >= ((2 as i32)))) || (((comp) < ((0 as i32))))) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid compander value: %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_config_compander\0".as_ptr()) as *const u8), comp);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    if (!(((*((((&raw mut (*(wsa_priv)).comp_enabled)) as *mut i32)).wrapping_offset((comp) as isize))) != 0)) {
        return (0 as i32);
    }
    mode = (((*((((&raw mut (*(wsa_priv)).comp_mode)) as *mut i32)).wrapping_offset((comp) as isize))) as u16);
    if ((((((mode) as i32)) >= ((19 as i32)))) || (((((mode) as i32)) < ((0 as i32))))) {
        mode = (0 as u16);
    }
    comp_ctl0_reg = (((((9600 as i32)).wrapping_add(((comp).wrapping_mul((96 as i32)))))) as u16);
    comp_ctl8_reg = (((((9632 as i32)).wrapping_add(((comp).wrapping_mul((96 as i32)))))) as u16);
    rx_path_cfg0_reg = (((((9220 as i32)).wrapping_add(((comp).wrapping_mul((128 as i32)))))) as u16);
    comp_settings = (((((((&raw mut (comp_setting_table))) as *mut lpass_cdc_comp_setting)).wrapping_offset((mode) as isize))) as *mut lpass_cdc_comp_setting);
    if ((*((((&raw mut (*(wsa_priv)).wsa_bat_cfg)) as *mut u32)).wrapping_offset((comp) as isize))) != 0 {
        index = ((((((comp).wrapping_mul((2 as i32)))).wrapping_add((*(wsa_priv)).wsa_spkrrecv))) as u16);
        if ((((index) as i32)) >= ((4 as i32))) {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid index: %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_config_compander\0".as_ptr()) as *const u8), ((index) as i32));
 };
            return ((22 as i32)).wrapping_neg();
        }
        sys_gain = (((*((((&raw mut (*(wsa_priv)).wsa_sys_gain)) as *mut u32)).wrapping_offset((index) as isize))) as i32);
        bat_cfg = (((*((((&raw mut (*(wsa_priv)).wsa_bat_cfg)) as *mut u32)).wrapping_offset((comp) as isize))) as i32);
        sys_gain_int = ((((((15 as i32)).wrapping_neg()).wrapping_mul(sys_gain))).wrapping_add((210 as i32)));
        match ((bat_cfg) as i128) {
            1 | 4 => '__kf_sw_1: {
                if ((sys_gain) > ((5 as i32))) {
                    upper_gain = ((sys_gain_int).wrapping_add((60 as i32)));
                    lower_gain = (0 as i32);
                } else {
                    upper_gain = (210 as i32);
                    lower_gain = (0 as i32);
                }
                break '__kf_sw_1;
            },
            3 | 6 => '__kf_sw_1: {
                upper_gain = sys_gain_int;
                lower_gain = (75 as i32);
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                upper_gain = sys_gain_int;
                lower_gain = (120 as i32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                upper_gain = sys_gain_int;
                lower_gain = (0 as i32);
                break '__kf_sw_1;
            },
        }
        (*(comp_settings)).lower_gain_int = { let __a: i32 = ((lower_gain).wrapping_mul((2 as i32))); let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        (*(comp_settings)).upper_gain_int = { let __a: i32 = ((upper_gain).wrapping_mul((2 as i32))); let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    }
    if (((event) & ((3 as i32)))) != 0 {
        lpass_cdc_update_compander_setting(component, comp_ctl8_reg, comp_settings);
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((2 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((rx_path_cfg0_reg) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
    }
    if (((event) & ((12 as i32)))) != 0 {
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
        snd_soc_component_update_bits(component, ((rx_path_cfg0_reg) as u32), (((2 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((2 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((1 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((4 as i32)) as u32), (0 as u32));
    }
    return (0 as i32);
}

// source line 1549
unsafe extern "C" fn lpass_cdc_wsa_macro_enable_softclip_clk(mut component: *mut snd_soc_component, mut wsa_priv: *mut lpass_cdc_wsa_macro_priv, mut path: i32, mut enable: bool) {
    let mut softclip_clk_reg: u16 = (((((9792 as i32)).wrapping_add(((path).wrapping_mul((32 as i32)))))) as u16);
    let mut softclip_mux_mask: u8 = (((((1 as i32)) << ((path) as u32))) as u8);
    let mut softclip_mux_value: u8 = (((((1 as i32)) << ((path) as u32))) as u8);
    {  };
    if enable {
        if (((*((((&raw mut (*(wsa_priv)).softclip_clk_users)) as *mut i32)).wrapping_offset((path) as isize))) == ((0 as i32))) {
            snd_soc_component_update_bits(component, ((softclip_clk_reg) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            snd_soc_component_update_bits(component, (((8472 as i32)) as u32), ((softclip_mux_mask) as u32), ((softclip_mux_value) as u32));
        }
        { let __lp = ((((((&raw mut (*(wsa_priv)).softclip_clk_users)) as *mut i32)).wrapping_offset((path) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((((((&raw mut (*(wsa_priv)).softclip_clk_users)) as *mut i32)).wrapping_offset((path) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (((*((((&raw mut (*(wsa_priv)).softclip_clk_users)) as *mut i32)).wrapping_offset((path) as isize))) == ((0 as i32))) {
            snd_soc_component_update_bits(component, ((softclip_clk_reg) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8472 as i32)) as u32), ((softclip_mux_mask) as u32), (0 as u32));
        }
    }
}

// source line 1582
unsafe extern "C" fn lpass_cdc_wsa_macro_config_softclip(mut component: *mut snd_soc_component, mut path: i32, mut event: i32) -> i32 {
    let mut softclip_ctrl_reg: u16 = (0 as u16);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut softclip_path: i32 = (0 as i32);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_config_softclip\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((path) == ((0 as i32))) {
        softclip_path = (0 as i32);
    } else {
        if ((path) == ((1 as i32))) {
            softclip_path = (1 as i32);
        }
    }
    {  };
    if (!(((*((((&raw mut (*(wsa_priv)).is_softclip_on)) as *mut i32)).wrapping_offset((softclip_path) as isize))) != 0)) {
        return (0 as i32);
    }
    softclip_ctrl_reg = (((((9796 as i32)).wrapping_add(((softclip_path).wrapping_mul((32 as i32)))))) as u16);
    if (((event) & ((3 as i32)))) != 0 {
        lpass_cdc_wsa_macro_enable_softclip_clk(component, wsa_priv, softclip_path, ((1 as i32)) != 0);
        snd_soc_component_update_bits(component, ((softclip_ctrl_reg) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    }
    if (((event) & ((12 as i32)))) != 0 {
        snd_soc_component_update_bits(component, ((softclip_ctrl_reg) as u32), (((1 as i32)) as u32), (0 as u32));
        lpass_cdc_wsa_macro_enable_softclip_clk(component, wsa_priv, softclip_path, ((0 as i32)) != 0);
    }
    return (0 as i32);
}

// source line 1627
unsafe extern "C" fn lpass_cdc_was_macro_config_pbr(mut component: *mut snd_soc_component, mut path: i32, mut event: i32) -> i32 {
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut reg1: u16 = (0 as u16);
    let mut reg2: u16 = (0 as u16);
    let mut reg3: u16 = (0 as u16);
    let mut softclip_path: i32 = (0 as i32);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_was_macro_config_pbr\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((path) == ((0 as i32))) {
        reg1 = (((9600 as i32)) as u16);
        reg2 = (((9232 as i32)) as u16);
        reg3 = (((9224 as i32)) as u16);
        softclip_path = (0 as i32);
    } else {
        if ((path) == ((1 as i32))) {
            reg1 = (((9696 as i32)) as u16);
            reg2 = (((9360 as i32)) as u16);
            reg3 = (((9352 as i32)) as u16);
            softclip_path = (1 as i32);
        }
    }
    if (((((((((((((!((*(wsa_priv)).pbr_enable))) || ((((*((((&raw mut (*(wsa_priv)).wsa_bat_cfg)) as *mut u32)).wrapping_offset((path) as isize))) >= ((((4 as i32)) as u32)))))) || ((((*((((&raw mut (*(wsa_priv)).wsa_sys_gain)) as *mut u32)).wrapping_offset((((path).wrapping_mul((2 as i32)))) as isize))) > ((((6 as i32)) as u32)))))) || (((*(wsa_priv)).wsa_spkrrecv) != 0))) || ((!((reg1) != 0))))) || ((!((reg2) != 0))))) || ((!((reg3) != 0)))) {
        return (0 as i32);
    }
    if (((event) & ((3 as i32)))) != 0 {
        snd_soc_component_update_bits(component, ((reg1) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
        snd_soc_component_update_bits(component, ((reg2) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
        snd_soc_component_update_bits(component, ((reg3) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
        lpass_cdc_wsa_macro_enable_softclip_clk(component, wsa_priv, softclip_path, ((1 as i32)) != 0);
        if (((*(wsa_priv)).pbr_clk_users) == ((0 as i32))) {
            snd_soc_component_update_bits(component, (((11008 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
        }
        { let __lp = ((&raw mut (*(wsa_priv)).pbr_clk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    }
    if (((event) & ((12 as i32)))) != 0 {
        if (((*(wsa_priv)).pbr_clk_users) == ((1 as i32))) {
            snd_soc_component_update_bits(component, (((11008 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        }
        lpass_cdc_wsa_macro_enable_softclip_clk(component, wsa_priv, softclip_path, ((0 as i32)) != 0);
        snd_soc_component_update_bits(component, ((reg1) as u32), (((8 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((reg2) as u32), (((64 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((reg3) as u32), (((128 as i32)) as u32), (0 as u32));
        { let __lp = ((&raw mut (*(wsa_priv)).pbr_clk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
        if (((*(wsa_priv)).pbr_clk_users) < ((0 as i32))) {
            (*(wsa_priv)).pbr_clk_users = (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 1690
unsafe extern "C" fn lpass_cdc_wsa_macro_adie_lb(mut component: *mut snd_soc_component, mut interp_idx: i32) -> bool {
    let mut int_mux_cfg0: u16 = (0 as u16);
    let mut int_mux_cfg1: u16 = (0 as u16);
    let mut int_mux_cfg0_val: u8 = (0 as u8);
    let mut int_mux_cfg1_val: u8 = (0 as u8);
    let mut int_n_inp0: u8 = (0 as u8);
    let mut int_n_inp1: u8 = (0 as u8);
    let mut int_n_inp2: u8 = (0 as u8);
    int_mux_cfg0 = (((((8448 as i32)).wrapping_add(((interp_idx).wrapping_mul((8 as i32)))))) as u16);
    int_mux_cfg1 = ((((((int_mux_cfg0) as i32)).wrapping_add((4 as i32)))) as u16);
    int_mux_cfg0_val = ((snd_soc_component_read(component, ((int_mux_cfg0) as u32))) as u8);
    int_mux_cfg1_val = ((snd_soc_component_read(component, ((int_mux_cfg1) as u32))) as u8);
    int_n_inp0 = ((((((int_mux_cfg0_val) as i32)) & ((15 as i32)))) as u8);
    if ((((((int_n_inp0) as i32)) == ((10 as i32)))) || (((((int_n_inp0) as i32)) == ((11 as i32))))) {
        return ((1 as i32)) != 0;
    }
    int_n_inp1 = ((((((int_mux_cfg0_val) as i32)) >> (((4 as i32)) as u32))) as u8);
    if ((((((int_n_inp1) as i32)) == ((10 as i32)))) || (((((int_n_inp1) as i32)) == ((11 as i32))))) {
        return ((1 as i32)) != 0;
    }
    int_n_inp2 = ((((((int_mux_cfg1_val) as i32)) >> (((4 as i32)) as u32))) as u8);
    if ((((((int_n_inp2) as i32)) == ((10 as i32)))) || (((((int_n_inp2) as i32)) == ((11 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1720
unsafe extern "C" fn lpass_cdc_wsa_macro_enable_main_path(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut reg: u16 = (0 as u16);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut adie_lb: bool = ((0 as i32)) != 0;
    {  };
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_enable_main_path\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    reg = (((((9216 as i32)).wrapping_add((((128 as i32)).wrapping_mul((((*(w)).shift) as i32)))))) as u16);
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, ((reg) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
            usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
            snd_soc_component_update_bits(component, ((reg) as u32), (((64 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((reg) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            if lpass_cdc_wsa_macro_adie_lb(component, (((*(w)).shift) as i32)) {
                adie_lb = ((1 as i32)) != 0;
                lpass_cdc_wsa_pa_on(wsa_dev, adie_lb);
                snd_soc_component_update_bits(component, ((reg) as u32), (((16 as i32)) as u32), (0 as u32));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1759
unsafe extern "C" fn lpass_cdc_wsa_macro_interp_get_primary_reg(mut reg: u16, mut ind: *mut u16) -> i32 {
    let mut prim_int_reg: u16 = (0 as u16);
    match ((((reg) as i32)) as i128) {
        9216 | 9240 => '__kf_sw_1: {
            prim_int_reg = (((9216 as i32)) as u16);
            (*(ind)) = (0 as u16);
            break '__kf_sw_1;
        },
        9344 | 9368 => '__kf_sw_1: {
            prim_int_reg = (((9344 as i32)) as u16);
            (*(ind)) = (((1 as i32)) as u16);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ((prim_int_reg) as i32);
}

// source line 1779
unsafe extern "C" fn lpass_cdc_wsa_macro_enable_prim_interpolator(mut component: *mut snd_soc_component, mut reg: u16, mut event: i32) -> i32 {
    let mut prim_int_reg: u16 = 0 as u16;
    let mut ind: u16 = (0 as u16);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_enable_prim_interpolator\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    prim_int_reg = ((lpass_cdc_wsa_macro_interp_get_primary_reg(reg, (((&raw mut (ind))) as *mut u16))) as u16);
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            { let __lp = ((((((&raw mut (*(wsa_priv)).prim_int_users)) as *mut u16)).wrapping_offset((ind) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((((*((((&raw mut (*(wsa_priv)).prim_int_users)) as *mut u16)).wrapping_offset((ind) as isize))) as i32)) == ((1 as i32))) {
                snd_soc_component_update_bits(component, ((((((prim_int_reg) as i32)).wrapping_add((16 as i32)))) as u32), (((3 as i32)) as u32), (((3 as i32)) as u32));
                snd_soc_component_update_bits(component, ((prim_int_reg) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
                lpass_cdc_wsa_macro_hd2_control(component, prim_int_reg, event);
                snd_soc_component_update_bits(component, ((((((prim_int_reg) as i32)).wrapping_add((76 as i32)))) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            }
            if ((((((reg) as i32)) != (((prim_int_reg) as i32)))) && ((((snd_soc_component_read(component, ((prim_int_reg) as u32))) & ((((16 as i32)) as u32)))) != 0)) {
                snd_soc_component_update_bits(component, ((reg) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            { let __lp = ((((((&raw mut (*(wsa_priv)).prim_int_users)) as *mut u16)).wrapping_offset((ind) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((((*((((&raw mut (*(wsa_priv)).prim_int_users)) as *mut u16)).wrapping_offset((ind) as isize))) as i32)) == ((0 as i32))) {
                snd_soc_component_update_bits(component, ((prim_int_reg) as u32), (((32 as i32)) as u32), (0 as u32));
                snd_soc_component_update_bits(component, ((((((prim_int_reg) as i32)).wrapping_add((76 as i32)))) as u32), (((1 as i32)) as u32), (0 as u32));
                snd_soc_component_update_bits(component, ((prim_int_reg) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
                snd_soc_component_update_bits(component, ((prim_int_reg) as u32), (((64 as i32)) as u32), (0 as u32));
                lpass_cdc_wsa_macro_hd2_control(component, prim_int_reg, event);
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    {  };
    return (0 as i32);
}

// source line 1835
unsafe extern "C" fn lpass_cdc_macro_idle_detect_control(mut component: *mut snd_soc_component, mut wsa_priv: *mut lpass_cdc_wsa_macro_priv, mut interp: i32, mut event: i32) {
    let mut reg: i32 = (0 as i32);
    let mut mask: i32 = (0 as i32);
    let mut val: i32 = (0 as i32);
    let mut source_reg: i32 = (0 as i32);
    let mut mode: u16 = (0 as u16);
    {  };
    if (!(((*(wsa_priv)).idle_detect_en) != 0)) {
        return;
    }
    if ((interp) == ((0 as i32))) {
        source_reg = (9232 as i32);
        reg = (10112 as i32);
        mask = (1 as i32);
        val = (1 as i32);
    }
    if ((interp) == ((1 as i32))) {
        source_reg = (9360 as i32);
        reg = (10112 as i32);
        mask = (2 as i32);
        val = (2 as i32);
    }
    mode = (((*((((&raw mut (*(wsa_priv)).comp_mode)) as *mut i32)).wrapping_offset((interp) as isize))) as u16);
    if (((((((((((*(wsa_priv)).noise_gate_mode) == ((2 as i32)))) && (((((mode) as i32)) >= ((5 as i32)))))) || ((((*(wsa_priv)).noise_gate_mode) == ((0 as i32)))))) || ((!((*(wsa_priv)).pbr_enable))))) || (((*(wsa_priv)).wsa_spkrrecv) != 0)) {
        snd_soc_component_update_bits(component, ((source_reg) as u32), (((128 as i32)) as u32), (0 as u32));
        {  };
    } else {
        snd_soc_component_update_bits(component, ((source_reg) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
        {  };
    }
    if (((reg) != 0) && ((((event) & ((3 as i32)))) != 0)) {
        snd_soc_component_update_bits(component, ((reg) as u32), ((mask) as u32), ((val) as u32));
        {  };
    }
    if (((reg) != 0) && ((((event) & ((12 as i32)))) != 0)) {
        snd_soc_component_update_bits(component, ((reg) as u32), ((mask) as u32), (0 as u32));
        snd_soc_component_write(component, (((10128 as i32)) as u32), (0 as u32));
        {  };
    }
}

// source line 1886
unsafe extern "C" fn lpass_cdc_wsa_macro_enable_interpolator(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut gain: u8 = (0 as u8);
    let mut reg: u16 = (0 as u16);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_enable_interpolator\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_enable_interpolator\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    if (!((strcmp((*(w)).name, ((b"WSA_RX INT0 INTERP\0".as_ptr()) as *const u8))) != 0)) {
        reg = (((9216 as i32)) as u16);
    } else {
        if (!((strcmp((*(w)).name, ((b"WSA_RX INT1 INTERP\0".as_ptr()) as *const u8))) != 0)) {
            reg = (((9344 as i32)) as u16);
        } else {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_enable_interpolator\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Interpolator reg not found\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_enable_interpolator\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            lpass_cdc_wsa_macro_enable_prim_interpolator(component, reg, event);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (!((strcmp((*(w)).name, ((b"WSA_RX INT0 INTERP\0".as_ptr()) as *const u8))) != 0)) {
                gain = (((((((*(wsa_priv)).rx0_origin_gain) as u32)).wrapping_sub((*(wsa_priv)).thermal_cur_state))) as u8);
                if ((snd_soc_component_read((*(wsa_priv)).component, (((9236 as i32)) as u32))) != (((gain) as u32))) {
                    snd_soc_component_update_bits((*(wsa_priv)).component, (((9236 as i32)) as u32), (((255 as i32)) as u32), ((gain) as u32));
                    {  };
                }
            }
            if (!((strcmp((*(w)).name, ((b"WSA_RX INT1 INTERP\0".as_ptr()) as *const u8))) != 0)) {
                gain = (((((((*(wsa_priv)).rx1_origin_gain) as u32)).wrapping_sub((*(wsa_priv)).thermal_cur_state))) as u8);
                if ((snd_soc_component_read((*(wsa_priv)).component, (((9364 as i32)) as u32))) != (((gain) as u32))) {
                    snd_soc_component_update_bits((*(wsa_priv)).component, (((9364 as i32)) as u32), (((255 as i32)) as u32), ((gain) as u32));
                    {  };
                }
            }
            lpass_cdc_wsa_macro_config_compander(component, (((*(w)).shift) as i32), event);
            lpass_cdc_macro_idle_detect_control(component, wsa_priv, (((*(w)).shift) as i32), event);
            lpass_cdc_wsa_macro_config_softclip(component, (((*(w)).shift) as i32), event);
            lpass_cdc_was_macro_config_pbr(component, (((*(w)).shift) as i32), event);
            if ((*(wsa_priv)).wsa_spkrrecv) != 0 {
                snd_soc_component_update_bits(component, (((9224 as i32)) as u32), (((8 as i32)) as u32), (0 as u32));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((9224 as i32)) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
            lpass_cdc_wsa_macro_config_compander(component, (((*(w)).shift) as i32), event);
            lpass_cdc_macro_idle_detect_control(component, wsa_priv, (((*(w)).shift) as i32), event);
            lpass_cdc_wsa_macro_config_softclip(component, (((*(w)).shift) as i32), event);
            lpass_cdc_was_macro_config_pbr(component, (((*(w)).shift) as i32), event);
            lpass_cdc_wsa_macro_enable_prim_interpolator(component, reg, event);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1974
unsafe extern "C" fn lpass_cdc_wsa_macro_spk_boost_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut boost_path_ctl: u16 = 0 as u16;
    let mut boost_path_cfg1: u16 = 0 as u16;
    {  };
    if (!((strcmp((*(w)).name, ((b"WSA_RX INT0 CHAIN\0".as_ptr()) as *const u8))) != 0)) {
        boost_path_ctl = (((9472 as i32)) as u16);
        boost_path_cfg1 = (((9224 as i32)) as u16);
    } else {
        if (!((strcmp((*(w)).name, ((b"WSA_RX INT1 CHAIN\0".as_ptr()) as *const u8))) != 0)) {
            boost_path_ctl = (((9536 as i32)) as u16);
            boost_path_cfg1 = (((9352 as i32)) as u16);
        } else {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_spk_boost_event\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: unknown widget: %s\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_spk_boost_event\0".as_ptr()) as *const u8), (*(w)).name);
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, ((boost_path_cfg1) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            snd_soc_component_update_bits(component, ((boost_path_ctl) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, ((boost_path_ctl) as u32), (((16 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((boost_path_cfg1) as u32), (((1 as i32)) as u32), (0 as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 2017
unsafe extern "C" fn lpass_cdc_wsa_macro_enable_vbat(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut vbat_path_cfg: u16 = (0 as u16);
    let mut softclip_path: i32 = (0 as i32);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_enable_vbat\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    if (!((strcmp((*(w)).name, ((b"WSA_RX INT0 VBAT\0".as_ptr()) as *const u8))) != 0)) {
        vbat_path_cfg = (((9224 as i32)) as u16);
        softclip_path = (0 as i32);
    } else {
        if (!((strcmp((*(w)).name, ((b"WSA_RX INT1 VBAT\0".as_ptr()) as *const u8))) != 0)) {
            vbat_path_cfg = (((9352 as i32)) as u16);
            softclip_path = (1 as i32);
        }
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((8576 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            snd_soc_component_update_bits(component, (((8580 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            snd_soc_component_update_bits(component, ((vbat_path_cfg) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
            snd_soc_component_update_bits(component, (((8580 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
            lpass_cdc_wsa_macro_enable_softclip_clk(component, wsa_priv, softclip_path, ((1 as i32)) != 0);
            snd_soc_component_update_bits(component, ((vbat_path_cfg) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            snd_soc_component_update_bits(component, (((8668 as i32)) as u32), (((255 as i32)) as u32), (((255 as i32)) as u32));
            snd_soc_component_update_bits(component, (((8672 as i32)) as u32), (((255 as i32)) as u32), (((3 as i32)) as u32));
            snd_soc_component_update_bits(component, (((8676 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8680 as i32)) as u32), (((255 as i32)) as u32), (((255 as i32)) as u32));
            snd_soc_component_update_bits(component, (((8684 as i32)) as u32), (((255 as i32)) as u32), (((3 as i32)) as u32));
            snd_soc_component_update_bits(component, (((8688 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8692 as i32)) as u32), (((255 as i32)) as u32), (((255 as i32)) as u32));
            snd_soc_component_update_bits(component, (((8696 as i32)) as u32), (((255 as i32)) as u32), (((3 as i32)) as u32));
            snd_soc_component_update_bits(component, (((8700 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((10496 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            snd_soc_component_update_bits(component, (((10500 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            snd_soc_component_update_bits(component, (((10504 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((10504 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((10500 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((10496 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((vbat_path_cfg) as u32), (((128 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8580 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            snd_soc_component_update_bits(component, ((vbat_path_cfg) as u32), (((2 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8668 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8672 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8676 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8680 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8684 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8688 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8692 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8696 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8700 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            lpass_cdc_wsa_macro_enable_softclip_clk(component, wsa_priv, softclip_path, ((0 as i32)) != 0);
            snd_soc_component_update_bits(component, (((8580 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((8576 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_enable_vbat\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((wsa_dev) as *const device), ((b"%s: Invalid event %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_enable_vbat\0".as_ptr()) as *const u8), event);
 };
                }
            }
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 2158
unsafe extern "C" fn lpass_cdc_wsa_macro_enable_echo(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut val: u16 = 0 as u16;
    let mut ec_tx: u16 = (0 as u16);
    let mut ec_hq_reg: u16 = 0 as u16;
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_enable_echo\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    val = ((snd_soc_component_read(component, (((8464 as i32)) as u32))) as u16);
    if (!((strcmp((*(w)).name, ((b"WSA RX_MIX EC0_MUX\0".as_ptr()) as *const u8))) != 0)) {
        ec_tx = ((((((((val) as i32)) & ((7 as i32)))).wrapping_sub((1 as i32)))) as u16);
    } else {
        ec_tx = ((((((((((val) as i32)) & ((56 as i32)))) >> (((3 as i32)) as u32))).wrapping_sub((1 as i32)))) as u16);
    }
    if ((((((ec_tx) as i32)) < ((0 as i32)))) || (((((ec_tx) as i32)) >= ((2 as i32))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_enable_echo\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((wsa_dev) as *const device), ((b"%s: EC mix control not set correctly\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_enable_echo\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((*((((&raw mut (*(wsa_priv)).ec_hq)) as *mut i32)).wrapping_offset((ec_tx) as isize))) != 0 {
        snd_soc_component_update_bits(component, (((8464 as i32)) as u32), (((((1 as i32)) << ((((ec_tx) as i32)) as u32))) as u32), (((((1 as i32)) << ((((ec_tx) as i32)) as u32))) as u32));
        ec_hq_reg = (((((9856 as i32)).wrapping_add((((64 as i32)).wrapping_mul(((ec_tx) as i32)))))) as u16);
        snd_soc_component_update_bits(component, ((ec_hq_reg) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
        ec_hq_reg = (((((9860 as i32)).wrapping_add((((64 as i32)).wrapping_mul(((ec_tx) as i32)))))) as u16);
        snd_soc_component_update_bits(component, ((ec_hq_reg) as u32), (((30 as i32)) as u32), (((8 as i32)) as u32));
    }
    return (0 as i32);
}

// source line 2201
unsafe extern "C" fn lpass_cdc_wsa_macro_get_ec_hq(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut ec_tx: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_get_ec_hq\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(wsa_priv)).ec_hq)) as *mut i32)).wrapping_offset((ec_tx) as isize))) as i64);
    return (0 as i32);
}

// source line 2219
unsafe extern "C" fn lpass_cdc_wsa_macro_set_ec_hq(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut ec_tx: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_set_ec_hq\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    (*((((&raw mut (*(wsa_priv)).ec_hq)) as *mut i32)).wrapping_offset((ec_tx) as isize)) = value;
    return (0 as i32);
}

// source line 2240
unsafe extern "C" fn lpass_cdc_wsa_macro_get_rx_mute_status(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut wsa_rx_shift: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_get_rx_mute_status\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(wsa_priv)).wsa_digital_mute_status)) as *mut i32)).wrapping_offset((wsa_rx_shift) as isize))) as i64);
    return (0 as i32);
}

// source line 2259
unsafe extern "C" fn lpass_cdc_wsa_macro_set_rx_mute_status(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    let mut wsa_rx_shift: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    let mut ret: i32 = (0 as i32);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_set_rx_mute_status\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    pm_runtime_get_sync((*(wsa_priv)).dev);
    match ((wsa_rx_shift) as i128) {
        0 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((9216 as i32)) as u32), (((16 as i32)) as u32), ((((value) << (((4 as i32)) as u32))) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((9344 as i32)) as u32), (((16 as i32)) as u32), ((((value) << (((4 as i32)) as u32))) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((9240 as i32)) as u32), (((16 as i32)) as u32), ((((value) << (((4 as i32)) as u32))) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((9368 as i32)) as u32), (((16 as i32)) as u32), ((((value) << (((4 as i32)) as u32))) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_set_rx_mute_status\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: invalid argument rx_shift = %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_set_rx_mute_status\0".as_ptr()) as *const u8), wsa_rx_shift) };
}
 };
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    pm_runtime_mark_last_busy((*(wsa_priv)).dev);
    pm_runtime_put_autosuspend((*(wsa_priv)).dev);
    {  };
    (*((((&raw mut (*(wsa_priv)).wsa_digital_mute_status)) as *mut i32)).wrapping_offset((wsa_rx_shift) as isize)) = value;
    return ret;
}

// source line 2311
unsafe extern "C" fn lpass_cdc_wsa_macro_set_digital_volume(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut mc: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    let mut gain: u8 = (0 as u8);
    let mut ret: i32 = (0 as i32);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_set_digital_volume\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(wsa_priv).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_set_digital_volume\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: priv is null for macro!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_set_digital_volume\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    ret = snd_soc_put_volsw(kcontrol, ucontrol);
    if (((*(mc)).reg) == ((9236 as i32))) {
        (*(wsa_priv)).rx0_origin_gain = ((snd_soc_component_read((*(wsa_priv)).component, (((*(mc)).reg) as u32))) as u8);
        gain = (((((((*(wsa_priv)).rx0_origin_gain) as u32)).wrapping_sub((*(wsa_priv)).thermal_cur_state))) as u8);
    } else {
        if (((*(mc)).reg) == ((9364 as i32))) {
            (*(wsa_priv)).rx1_origin_gain = ((snd_soc_component_read((*(wsa_priv)).component, (((*(mc)).reg) as u32))) as u8);
            gain = (((((((*(wsa_priv)).rx1_origin_gain) as u32)).wrapping_sub((*(wsa_priv)).thermal_cur_state))) as u8);
        } else {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_set_digital_volume\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: Incorrect RX Path selected\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_set_digital_volume\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    if ((((((*(wsa_priv)).dapm_mclk_enable) as i32)) != 0) && ((((*(wsa_priv)).thermal_cur_state) > ((0 as u32))))) {
        snd_soc_component_update_bits((*(wsa_priv)).component, (((*(mc)).reg) as u32), (((255 as i32)) as u32), ((gain) as u32));
        {  };
    }
    return ret;
}

// source line 2365
unsafe extern "C" fn lpass_cdc_wsa_macro_get_compander(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut comp: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_get_compander\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(wsa_priv)).comp_enabled)) as *mut i32)).wrapping_offset((comp) as isize))) as i64);
    return (0 as i32);
}

// source line 2383
unsafe extern "C" fn lpass_cdc_wsa_macro_set_compander(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut comp: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_set_compander\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    (*((((&raw mut (*(wsa_priv)).comp_enabled)) as *mut i32)).wrapping_offset((comp) as isize)) = value;
    return (0 as i32);
}

// source line 2404
unsafe extern "C" fn lpass_cdc_wsa_macro_ear_spkrrecv_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_ear_spkrrecv_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa_priv)).wsa_spkrrecv) as i64);
    {  };
    return (0 as i32);
}

// source line 2423
unsafe extern "C" fn lpass_cdc_wsa_macro_ear_spkrrecv_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_ear_spkrrecv_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(wsa_priv)).wsa_spkrrecv = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    return (0 as i32);
}

// source line 2442
unsafe extern "C" fn lpass_cdc_wsa_macro_idle_detect_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_idle_detect_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa_priv)).idle_detect_en) as i64);
    return (0 as i32);
}

// source line 2458
unsafe extern "C" fn lpass_cdc_wsa_macro_idle_detect_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_idle_detect_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(wsa_priv)).idle_detect_en = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u8);
    return (0 as i32);
}

// source line 2474
unsafe extern "C" fn lpass_cdc_wsa_macro_comp_mode_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut idx: u16 = (0 as u16);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_comp_mode_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if !(strnstr((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), ((b"RX0\0".as_ptr()) as *const u8), (8u64))).is_null() {
        idx = (0 as u16);
    }
    if !(strnstr((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), ((b"RX1\0".as_ptr()) as *const u8), (8u64))).is_null() {
        idx = (((1 as i32)) as u16);
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(wsa_priv)).comp_mode)) as *mut i32)).wrapping_offset((idx) as isize))) as i64);
    {  };
    return (0 as i32);
}

// source line 2498
unsafe extern "C" fn lpass_cdc_wsa_macro_comp_mode_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut idx: u16 = (0 as u16);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_comp_mode_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if !(strnstr((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), ((b"RX0\0".as_ptr()) as *const u8), (8u64))).is_null() {
        idx = (0 as u16);
    }
    if !(strnstr((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), ((b"RX1\0".as_ptr()) as *const u8), (8u64))).is_null() {
        idx = (((1 as i32)) as u16);
    }
    if (((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) < ((((19 as i32)) as i64)))) && ((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) >= ((0 as i64))))) {
        (*((((&raw mut (*(wsa_priv)).comp_mode)) as *mut i32)).wrapping_offset((idx) as isize)) = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    } else {
        return (0 as i32);
    }
    {  };
    return (0 as i32);
}

// source line 2526
unsafe extern "C" fn lpass_cdc_wsa_macro_rx_mux_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_rx_mux_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(wsa_priv)).rx_port_value)) as *mut i32)).wrapping_offset(((*(widget)).shift) as isize))) as i64);
    return (0 as i32);
}

// source line 2544
unsafe extern "C" fn lpass_cdc_wsa_macro_rx_mux_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut e: *mut soc_enum = (((*(kcontrol)).private_value) as *mut soc_enum);
    let mut update: *mut snd_soc_dapm_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_update);
    let mut rx_port_value: u32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
    let mut bit_input: u32 = (0 as u32);
    let mut aif_rst: u32 = 0 as u32;
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_rx_mux_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    aif_rst = (((*((((&raw mut (*(wsa_priv)).rx_port_value)) as *mut i32)).wrapping_offset(((*(widget)).shift) as isize))) as u32);
    if (!((rx_port_value) != 0)) {
        if ((aif_rst) == ((0 as u32))) {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_rx_mux_put\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((wsa_dev) as *const device), ((b"%s: AIF reset already\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_rx_mux_put\0".as_ptr()) as *const u8));
 };
                }
            }
            return (0 as i32);
        }
        if ((aif_rst) >= ((((7 as i32)) as u32))) {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_rx_mux_put\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((wsa_dev) as *const device), ((b"%s: Invalid AIF reset\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_rx_mux_put\0".as_ptr()) as *const u8));
 };
                }
            }
            return (0 as i32);
        }
    }
    (*((((&raw mut (*(wsa_priv)).rx_port_value)) as *mut i32)).wrapping_offset(((*(widget)).shift) as isize)) = ((rx_port_value) as i32);
    bit_input = (((*(widget)).shift) as u32);
    {  };
    match ((rx_port_value) as i128) {
        0 => '__kf_sw_1: {
            if ((*((((&raw mut (*(wsa_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((aif_rst) as isize))) != 0 {
                clear_bit(((bit_input) as i64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((aif_rst) as isize))) as *mut u64)) as *mut u64));
                { let __lp = ((((((&raw mut (*(wsa_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((aif_rst) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            break '__kf_sw_1;
        },
        1 | 2 => '__kf_sw_1: {
            set_bit(((bit_input) as i64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((rx_port_value) as isize))) as *mut u64)) as *mut u64));
            { let __lp = ((((((&raw mut (*(wsa_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((rx_port_value) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_rx_mux_put\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((wsa_dev) as *const device), ((b"%s: Invalid AIF_ID for WSA RX MUX %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_rx_mux_put\0".as_ptr()) as *const u8), rx_port_value);
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    snd_soc_dapm_mux_update_power((*(widget)).dapm, kcontrol, ((rx_port_value) as i32), e, update);
    return (0 as i32);
}

// source line 2607
unsafe extern "C" fn lpass_cdc_wsa_macro_vbat_bcl_gsm_mode_func_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((if (((snd_soc_component_read(component, (((8580 as i32)) as u32))) & ((((4 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as i64);
    {  };
    return (0 as i32);
}

// source line 2624
unsafe extern "C" fn lpass_cdc_wsa_macro_vbat_bcl_gsm_mode_func_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    {  };
    if ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        snd_soc_component_update_bits(component, (((8580 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((8580 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
    }
    return (0 as i32);
}

// source line 2646
unsafe extern "C" fn lpass_cdc_wsa_macro_soft_clip_enable_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut path: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_soft_clip_enable_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(wsa_priv)).is_softclip_on)) as *mut i32)).wrapping_offset((path) as isize))) as i64);
    {  };
    return (0 as i32);
}

// source line 2667
unsafe extern "C" fn lpass_cdc_wsa_macro_soft_clip_enable_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut path: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_soft_clip_enable_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(wsa_priv)).is_softclip_on)) as *mut i32)).wrapping_offset((path) as isize)) = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    return (0 as i32);
}

// source line 2688
unsafe extern "C" fn lpass_cdc_wsa_macro_pbr_enable_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_pbr_enable_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wsa_priv)).pbr_enable) as i64);
    return (0 as i32);
}

// source line 2704
unsafe extern "C" fn lpass_cdc_wsa_macro_pbr_enable_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_pbr_enable_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(wsa_priv)).pbr_enable = ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0;
    return (0 as i32);
}

// source line 2795
unsafe extern "C" fn lpass_cdc_wsa_macro_vi_feed_mixer_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut mixer: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    let mut dai_id: u32 = (((*(widget)).shift) as u32);
    let mut spk_tx_id: u32 = (*(mixer)).shift;
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_vi_feed_mixer_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((generic_test_bit(((spk_tx_id) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32)) != 0 {
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as i64);
    } else {
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (0 as i64);
    }
    return (0 as i32);
}

// source line 2820
unsafe extern "C" fn lpass_cdc_wsa_macro_vi_feed_mixer_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut mixer: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    let mut spk_tx_id: u32 = (*(mixer)).shift;
    let mut enable: u32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_vi_feed_mixer_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(wsa_priv)).vi_feed_value = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
    if (enable) != 0 {
        if ((((spk_tx_id) == ((0 as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            set_bit((0 as i64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *mut u64));
            { let __lp = ((((((&raw mut (*(wsa_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        if ((((spk_tx_id) == ((((1 as i32)) as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            set_bit((((1 as i32)) as i64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *mut u64));
            { let __lp = ((((((&raw mut (*(wsa_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } else {
        if ((((spk_tx_id) == ((0 as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            clear_bit((0 as i64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *mut u64));
            { let __lp = ((((((&raw mut (*(wsa_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        if ((((spk_tx_id) == ((((1 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            clear_bit((((1 as i32)) as i64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64)) as *mut u64));
            { let __lp = ((((((&raw mut (*(wsa_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset(((3 as i32)) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
    snd_soc_dapm_mixer_update_power((*(widget)).dapm, kcontrol, ((enable) as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_update));
    return (0 as i32);
}

// source line 2884
unsafe extern "C" fn lpass_cdc_wsa_macro_cps_feed_mixer_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut mixer: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    let mut dai_id: u32 = (((*(widget)).shift) as u32);
    let mut spk_tx_id: u32 = (*(mixer)).shift;
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_cps_feed_mixer_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((generic_test_bit(((spk_tx_id) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32)) != 0 {
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as i64);
    } else {
        (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (0 as i64);
    }
    return (0 as i32);
}

// source line 2909
unsafe extern "C" fn lpass_cdc_wsa_macro_cps_feed_mixer_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut mixer: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    let mut dai_id: u32 = (((*(widget)).shift) as u32);
    let mut spk_tx_id: u32 = (*(mixer)).shift;
    let mut enable: u32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_cps_feed_mixer_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (enable) != 0 {
        if ((((spk_tx_id) == ((0 as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            set_bit((0 as i64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *mut u64));
            { let __lp = ((((((&raw mut (*(wsa_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        if ((((spk_tx_id) == ((((1 as i32)) as u32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            set_bit((((1 as i32)) as i64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *mut u64));
            { let __lp = ((((((&raw mut (*(wsa_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } else {
        if ((((spk_tx_id) == ((0 as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            clear_bit((0 as i64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *mut u64));
            { let __lp = ((((((&raw mut (*(wsa_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        if ((((spk_tx_id) == ((((1 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            clear_bit((((1 as i32)) as i64), (((((((((&raw mut (*(wsa_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64)) as *mut u64));
            { let __lp = ((((((&raw mut (*(wsa_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((dai_id) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
    snd_soc_dapm_mixer_update_power((*(widget)).dapm, kcontrol, ((enable) as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_update));
    return (0 as i32);
}

// source line 3257
unsafe extern "C" fn lpass_cdc_wsa_macro_init_pbr(mut component: *mut snd_soc_component) {
    let mut sys_gain: i32 = 0 as i32;
    let mut bat_cfg: i32 = 0 as i32;
    let mut rload: i32 = 0 as i32;
    let mut vth1: i32 = 0 as i32;
    let mut vth2: i32 = 0 as i32;
    let mut vth3: i32 = 0 as i32;
    let mut vth4: i32 = 0 as i32;
    let mut vth5: i32 = 0 as i32;
    let mut vth6: i32 = 0 as i32;
    let mut vth7: i32 = 0 as i32;
    let mut vth8: i32 = 0 as i32;
    let mut vth9: i32 = 0 as i32;
    let mut vth10: i32 = 0 as i32;
    let mut vth11: i32 = 0 as i32;
    let mut vth12: i32 = 0 as i32;
    let mut vth13: i32 = 0 as i32;
    let mut vth14: i32 = 0 as i32;
    let mut vth15: i32 = 0 as i32;
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_init_pbr\0".as_ptr()) as *const u8)))) {
        return;
    }
    sys_gain = (((*((((&raw mut (*(wsa_priv)).wsa_sys_gain)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    bat_cfg = (((*((((&raw mut (*(wsa_priv)).wsa_bat_cfg)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    rload = (((*((((&raw mut (*(wsa_priv)).wsa_rload)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    match ((rload) as i128) {
        0 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((11084 as i32)) as u32), (((224 as i32)) as u32), (((64 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((11084 as i32)) as u32), (((224 as i32)) as u32), (((128 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((11084 as i32)) as u32), (((224 as i32)) as u32), (((192 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((11084 as i32)) as u32), (((224 as i32)) as u32), (((224 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    snd_soc_component_update_bits(component, (((11088 as i32)) as u32), (((15 as i32)) as u32), ((sys_gain) as u32));
    snd_soc_component_update_bits(component, (((11204 as i32)) as u32), (((192 as i32)) as u32), ((((((bat_cfg).wrapping_sub((1 as i32)))) << (((6 as i32)) as u32))) as u32));
    vth1 = (if (((*((((((((((((&raw const (pbr_vth1_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth1_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth2 = (if (((*((((((((((((&raw const (pbr_vth2_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth2_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth3 = (if (((*((((((((((((&raw const (pbr_vth3_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth3_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth4 = (if (((*((((((((((((&raw const (pbr_vth4_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth4_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth5 = (if (((*((((((((((((&raw const (pbr_vth5_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth5_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth6 = (if (((*((((((((((((&raw const (pbr_vth6_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth6_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth7 = (if (((*((((((((((((&raw const (pbr_vth7_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth7_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth8 = (if (((*((((((((((((&raw const (pbr_vth8_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth8_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth9 = (if (((*((((((((((((&raw const (pbr_vth9_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth9_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth10 = (if (((*((((((((((((&raw const (pbr_vth10_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth10_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth11 = (if (((*((((((((((((&raw const (pbr_vth11_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth11_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth12 = (if (((*((((((((((((&raw const (pbr_vth12_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth12_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth13 = (if (((*((((((((((((&raw const (pbr_vth13_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth13_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth14 = (if (((*((((((((((((&raw const (pbr_vth14_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth14_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth15 = (if (((*((((((((((((&raw const (pbr_vth15_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth15_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    snd_soc_component_write(component, (((11016 as i32)) as u32), ((vth1) as u32));
    snd_soc_component_write(component, (((11020 as i32)) as u32), ((vth2) as u32));
    snd_soc_component_write(component, (((11024 as i32)) as u32), ((vth3) as u32));
    snd_soc_component_write(component, (((11028 as i32)) as u32), ((vth4) as u32));
    snd_soc_component_write(component, (((11032 as i32)) as u32), ((vth5) as u32));
    snd_soc_component_write(component, (((11036 as i32)) as u32), ((vth6) as u32));
    snd_soc_component_write(component, (((11040 as i32)) as u32), ((vth7) as u32));
    snd_soc_component_write(component, (((11044 as i32)) as u32), ((vth8) as u32));
    snd_soc_component_write(component, (((11048 as i32)) as u32), ((vth9) as u32));
    snd_soc_component_write(component, (((11052 as i32)) as u32), ((vth10) as u32));
    snd_soc_component_write(component, (((11056 as i32)) as u32), ((vth11) as u32));
    snd_soc_component_write(component, (((11060 as i32)) as u32), ((vth12) as u32));
    snd_soc_component_write(component, (((11064 as i32)) as u32), ((vth13) as u32));
    snd_soc_component_write(component, (((11068 as i32)) as u32), ((vth14) as u32));
    snd_soc_component_write(component, (((11072 as i32)) as u32), ((vth15) as u32));
    sys_gain = (((*((((&raw mut (*(wsa_priv)).wsa_sys_gain)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as i32);
    bat_cfg = (((*((((&raw mut (*(wsa_priv)).wsa_bat_cfg)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
    rload = (((*((((&raw mut (*(wsa_priv)).wsa_rload)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
    match ((rload) as i128) {
        0 => '__kf_sw_2: {
            snd_soc_component_update_bits(component, (((11188 as i32)) as u32), (((224 as i32)) as u32), (((64 as i32)) as u32));
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            snd_soc_component_update_bits(component, (((11188 as i32)) as u32), (((224 as i32)) as u32), (((128 as i32)) as u32));
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            snd_soc_component_update_bits(component, (((11188 as i32)) as u32), (((224 as i32)) as u32), (((192 as i32)) as u32));
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            snd_soc_component_update_bits(component, (((11188 as i32)) as u32), (((224 as i32)) as u32), (((224 as i32)) as u32));
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            break '__kf_sw_2;
        },
    }
    snd_soc_component_update_bits(component, (((11192 as i32)) as u32), (((15 as i32)) as u32), ((sys_gain) as u32));
    snd_soc_component_update_bits(component, (((11204 as i32)) as u32), (((48 as i32)) as u32), ((((((bat_cfg).wrapping_sub((1 as i32)))) << (((4 as i32)) as u32))) as u32));
    vth1 = (if (((*((((((((((((&raw const (pbr_vth1_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth1_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth2 = (if (((*((((((((((((&raw const (pbr_vth2_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth2_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth3 = (if (((*((((((((((((&raw const (pbr_vth3_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth3_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth4 = (if (((*((((((((((((&raw const (pbr_vth4_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth4_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth5 = (if (((*((((((((((((&raw const (pbr_vth5_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth5_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth6 = (if (((*((((((((((((&raw const (pbr_vth6_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth6_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth7 = (if (((*((((((((((((&raw const (pbr_vth7_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth7_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth8 = (if (((*((((((((((((&raw const (pbr_vth8_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth8_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth9 = (if (((*((((((((((((&raw const (pbr_vth9_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth9_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth10 = (if (((*((((((((((((&raw const (pbr_vth10_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth10_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth11 = (if (((*((((((((((((&raw const (pbr_vth11_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth11_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth12 = (if (((*((((((((((((&raw const (pbr_vth12_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth12_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth13 = (if (((*((((((((((((&raw const (pbr_vth13_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth13_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth14 = (if (((*((((((((((((&raw const (pbr_vth14_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth14_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    vth15 = (if (((*((((((((((((&raw const (pbr_vth15_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize))) == ((0 as i32))) { (255 as i32) } else { (*((((((((((((&raw const (pbr_vth15_data))) as *mut [[i32; 4]; 7])).wrapping_offset((sys_gain) as isize))) as *mut [i32; 4])).wrapping_offset((bat_cfg) as isize))) as *const i32)).wrapping_offset((rload) as isize)) });
    snd_soc_component_write(component, (((11124 as i32)) as u32), ((vth1) as u32));
    snd_soc_component_write(component, (((11128 as i32)) as u32), ((vth2) as u32));
    snd_soc_component_write(component, (((11132 as i32)) as u32), ((vth3) as u32));
    snd_soc_component_write(component, (((11136 as i32)) as u32), ((vth4) as u32));
    snd_soc_component_write(component, (((11140 as i32)) as u32), ((vth5) as u32));
    snd_soc_component_write(component, (((11144 as i32)) as u32), ((vth6) as u32));
    snd_soc_component_write(component, (((11148 as i32)) as u32), ((vth7) as u32));
    snd_soc_component_write(component, (((11152 as i32)) as u32), ((vth8) as u32));
    snd_soc_component_write(component, (((11156 as i32)) as u32), ((vth9) as u32));
    snd_soc_component_write(component, (((11160 as i32)) as u32), ((vth10) as u32));
    snd_soc_component_write(component, (((11164 as i32)) as u32), ((vth11) as u32));
    snd_soc_component_write(component, (((11168 as i32)) as u32), ((vth12) as u32));
    snd_soc_component_write(component, (((11172 as i32)) as u32), ((vth13) as u32));
    snd_soc_component_write(component, (((11176 as i32)) as u32), ((vth14) as u32));
    snd_soc_component_write(component, (((11180 as i32)) as u32), ((vth15) as u32));
}

// source line 3435
unsafe extern "C" fn lpass_cdc_wsa_macro_init_reg(mut component: *mut snd_soc_component) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((38 as u64)))) { break '__kf_loop_1; }
            snd_soc_component_update_bits(component, ((((*((((&raw const (lpass_cdc_wsa_macro_reg_init))) as *const lpass_cdc_wsa_macro_reg_mask_val)).wrapping_offset((i) as isize))).reg) as u32), ((((*((((&raw const (lpass_cdc_wsa_macro_reg_init))) as *const lpass_cdc_wsa_macro_reg_mask_val)).wrapping_offset((i) as isize))).mask) as u32), ((((*((((&raw const (lpass_cdc_wsa_macro_reg_init))) as *const lpass_cdc_wsa_macro_reg_mask_val)).wrapping_offset((i) as isize))).val) as u32));
        }
    }
    lpass_cdc_wsa_macro_init_pbr(component);
}

// source line 3447
unsafe extern "C" fn lpass_cdc_wsa_macro_core_vote(mut handle: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = ((handle) as *mut lpass_cdc_wsa_macro_priv);
    if ((wsa_priv) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_core_vote\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wsa priv data is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_core_vote\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((*(wsa_priv)).pre_dev_up))) && ((((enable) as i32)) != 0)) {
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    if enable {
        pm_runtime_get_sync((*(wsa_priv)).dev);
        if lpass_cdc_check_core_votes((*(wsa_priv)).dev) {
            rc = (0 as i32);
        } else {
            rc = ((522 as i32)).wrapping_neg();
        }
    } else {
        pm_runtime_put_autosuspend((*(wsa_priv)).dev);
        pm_runtime_mark_last_busy((*(wsa_priv)).dev);
    }
    return rc;
}

// source line 3475
unsafe extern "C" fn wsa_swrm_clock(mut handle: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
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
        wsa_priv = ((handle) as *mut lpass_cdc_wsa_macro_priv);
        regmap = dev_get_regmap((*((*(wsa_priv)).dev)).parent, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
        ret = (0 as i32);
        if ((regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wsa_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: regmap is NULL\n\0".as_ptr()) as *const u8), ((b"wsa_swrm_clock\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(wsa_priv)).swr_clk_lock)) as *mut mutex));
        {  };
        if enable {
            pm_runtime_get_sync((*(wsa_priv)).dev);
            if (((((*(wsa_priv)).swr_clk_users) as i32)) == ((0 as i32))) {
                ret = msm_cdc_pinctrl_select_active_state((*(wsa_priv)).wsa_swr_gpio_p);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"wsa_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: wsa swr pinctrl enable failed\n\0".as_ptr()) as *const u8), ((b"wsa_swrm_clock\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    pm_runtime_mark_last_busy((*(wsa_priv)).dev);
                    pm_runtime_put_autosuspend((*(wsa_priv)).dev);
                    break '__lbl_exit;
                }
                ret = lpass_cdc_wsa_macro_mclk_enable(wsa_priv, ((1 as i32)) != 0, ((1 as i32)) != 0);
                if ((ret) < ((0 as i32))) {
                    msm_cdc_pinctrl_select_sleep_state((*(wsa_priv)).wsa_swr_gpio_p);
                    {
                        if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"wsa_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: wsa request clock enable failed\n\0".as_ptr()) as *const u8), ((b"wsa_swrm_clock\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    pm_runtime_mark_last_busy((*(wsa_priv)).dev);
                    pm_runtime_put_autosuspend((*(wsa_priv)).dev);
                    break '__lbl_exit;
                }
                if (*(wsa_priv)).reset_swr {
                    regmap_update_bits(regmap, (((8200 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                }
                regmap_update_bits(regmap, (((8200 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                if (*(wsa_priv)).reset_swr {
                    regmap_update_bits(regmap, (((8200 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                }
                regmap_update_bits(regmap, (((8200 as i32)) as u32), (((28 as i32)) as u32), (((12 as i32)) as u32));
                (*(wsa_priv)).reset_swr = ((0 as i32)) != 0;
            }
            { let __lp = ((&raw mut (*(wsa_priv)).swr_clk_users)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            pm_runtime_mark_last_busy((*(wsa_priv)).dev);
            pm_runtime_put_autosuspend((*(wsa_priv)).dev);
        } else {
            if (((((*(wsa_priv)).swr_clk_users) as i32)) <= ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"wsa_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: clock already disabled\n\0".as_ptr()) as *const u8), ((b"wsa_swrm_clock\0".as_ptr()) as *const u8));
 };
                    }
                }
                (*(wsa_priv)).swr_clk_users = (0 as u16);
                break '__lbl_exit;
            }
            { let __lp = ((&raw mut (*(wsa_priv)).swr_clk_users)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((((*(wsa_priv)).swr_clk_users) as i32)) == ((0 as i32))) {
                regmap_update_bits(regmap, (((8200 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                lpass_cdc_wsa_macro_mclk_enable(wsa_priv, ((0 as i32)) != 0, ((1 as i32)) != 0);
                ret = msm_cdc_pinctrl_select_sleep_state((*(wsa_priv)).wsa_swr_gpio_p);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"wsa_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: wsa swr pinctrl disable failed\n\0".as_ptr()) as *const u8), ((b"wsa_swrm_clock\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__lbl_exit;
                }
            }
        }
        {  };
    } // label: exit
    mutex_unlock((((&raw mut (*(wsa_priv)).swr_clk_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 3564
unsafe extern "C" fn lpass_cdc_wsa_macro_get_max_state(mut cdev: *mut thermal_cooling_device, mut state: *mut u64) -> i32 {
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (((*(cdev)).devdata) as *mut lpass_cdc_wsa_macro_priv);
    if (!(!(wsa_priv).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_get_max_state\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: cdev->devdata is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_get_max_state\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(state)) = (((*(wsa_priv)).thermal_max_state) as u64);
    return (0 as i32);
}

// source line 3578
unsafe extern "C" fn lpass_cdc_wsa_macro_get_cur_state(mut cdev: *mut thermal_cooling_device, mut state: *mut u64) -> i32 {
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (((*(cdev)).devdata) as *mut lpass_cdc_wsa_macro_priv);
    if (!(!(wsa_priv).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_get_cur_state\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: cdev->devdata is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_get_cur_state\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(state)) = (((*(wsa_priv)).thermal_cur_state) as u64);
    (0 as i32);
    return (0 as i32);
}

// source line 3594
unsafe extern "C" fn lpass_cdc_wsa_macro_set_cur_state(mut cdev: *mut thermal_cooling_device, mut state: u64) -> i32 {
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (((*(cdev)).devdata) as *mut lpass_cdc_wsa_macro_priv);
    if (((!(!(wsa_priv).is_null()))) || ((!(!((*(wsa_priv)).dev).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_set_cur_state\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: cdev->devdata is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_set_cur_state\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((state) <= ((((*(wsa_priv)).thermal_max_state) as u64))) {
        (*(wsa_priv)).thermal_cur_state = ((state) as u32);
    } else {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_wsa_macro_set_cur_state\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: incorrect requested state:%lu\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_set_cur_state\0".as_ptr()) as *const u8), state);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    schedule_work((((&raw mut (*(wsa_priv)).lpass_cdc_wsa_macro_cooling_work)) as *mut work_struct));
    return (0 as i32);
}

// source line 3629
unsafe extern "C" fn lpass_cdc_wsa_macro_init(mut component: *mut snd_soc_component) -> i32 {
    let mut dapm: *mut snd_soc_dapm_context = snd_soc_component_to_dapm(component);
    let mut ret: i32 = 0 as i32;
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    wsa_dev = lpass_cdc_get_device_ptr((*(component)).dev, (((2 as i32)) as u16));
    if (!(!(wsa_dev).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: null device for macro!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_init\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    wsa_priv = ((dev_get_drvdata(((wsa_dev) as *const device))) as *mut lpass_cdc_wsa_macro_priv);
    if (!(!(wsa_priv).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: priv is null for macro!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_init\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ret = snd_soc_dapm_new_controls(dapm, (((&raw const (lpass_cdc_wsa_macro_dapm_widgets))) as *const snd_soc_dapm_widget), (((50 as u64)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((wsa_dev) as *const device), ((b"%s: Failed to add controls\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = snd_soc_dapm_add_routes(dapm, (((&raw const (wsa_audio_map))) as *const snd_soc_dapm_route), (((121 as u64)) as i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((wsa_dev) as *const device), ((b"%s: Failed to add routes\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = snd_soc_dapm_new_widgets(snd_soc_dapm_to_card(dapm));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((wsa_dev) as *const device), ((b"%s: Failed to add widgets\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = snd_soc_component_add_controls(component, (((((&raw const (lpass_cdc_wsa_macro_snd_controls))) as *const [snd_kcontrol_new; 18])) as *const snd_kcontrol_new), (((18 as u64)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((wsa_dev) as *const device), ((b"%s: Failed to add snd_ctls\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    snd_soc_dapm_ignore_suspend(dapm, ((b"WSA_AIF1 Playback\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"WSA AIF4 Playback\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"WSA_AIF_MIX1 Playback\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"WSA_AIF_VI Capture\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"WSA_AIF_ECHO Capture\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"WSA_AIF_CPS Capture\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"WSA_SPK1 OUT\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"WSA_SPK2 OUT\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"WSA_HAPT OUT\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"VIINPUT_WSA\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"CPSINPUT_WSA\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"WSA SRC0_INP\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"WSA_TX DEC0_INP\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"WSA_TX DEC1_INP\0".as_ptr()) as *const u8));
    snd_soc_dapm_sync(dapm);
    ((*(wsa_priv)).wsa_vi_dec_enable_work).wsa_priv = wsa_priv;
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            {
                __init_work((((&raw mut (*((((&raw mut ((*(wsa_priv)).wsa_vi_dec_enable_work).dwork)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*((((&raw mut ((*(wsa_priv)).wsa_vi_dec_enable_work).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut ((*(wsa_priv)).wsa_vi_dec_enable_work).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut ((*(wsa_priv)).wsa_vi_dec_enable_work).dwork)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(lpass_cdc_wsa_macro_enable_vi_decimator);
            }
        }
        timer_init_key((((&raw mut (*((((&raw mut ((*(wsa_priv)).wsa_vi_dec_enable_work).dwork)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    (*(wsa_priv)).component = component;
    (*(wsa_priv)).spkr_gain_offset = (1 as i32);
    lpass_cdc_wsa_macro_init_reg(component);
    return (0 as i32);
}

// source line 3702
unsafe extern "C" fn lpass_cdc_wsa_macro_deinit(mut component: *mut snd_soc_component) -> i32 {
    let mut wsa_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    if (!(lpass_cdc_wsa_macro_get_data(component, (((&raw mut (wsa_dev))) as *mut *mut device), (((&raw mut (wsa_priv))) as *mut *mut lpass_cdc_wsa_macro_priv), ((b"lpass_cdc_wsa_macro_deinit\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(wsa_priv)).component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    return (0 as i32);
}

// source line 3715
unsafe extern "C" fn lpass_cdc_wsa_macro_add_child_devices(mut work: *mut work_struct) {
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut swr_ctrl_data: *mut lpass_cdc_wsa_macro_swr_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_swr_ctrl_data);
    let mut temp: *mut lpass_cdc_wsa_macro_swr_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_swr_ctrl_data);
    let mut ret: i32 = 0 as i32;
    let mut count: u16 = 0 as u16;
    let mut ctrl_num: u16 = 0 as u16;
    let mut platdata: *mut lpass_cdc_wsa_macro_swr_ctrl_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_swr_ctrl_platform_data);
    let mut plat_dev_name: [u8; 80] = core::mem::zeroed::<[u8; 80]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        '__lbl_fail_pdev_add: {
            swr_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_swr_ctrl_data);
            count = (0 as u16);
            ctrl_num = (0 as u16);
            wsa_priv = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((256 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lpass_cdc_wsa_macro_priv) };
            if (!(!(wsa_priv).is_null())) {
                { {
}
_printk(((b"\x013%s: Memory for wsa_priv does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_add_child_devices\0".as_ptr()) as *const u8)) };
                return;
            }
            if (((!(!((*(wsa_priv)).dev).is_null()))) || ((!(!((*((*(wsa_priv)).dev)).of_node).is_null())))) {
                { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: DT node for wsa_priv does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_add_child_devices\0".as_ptr()) as *const u8));
 };
                return;
            }
            platdata = (((&raw mut (*(wsa_priv)).swr_plat_data)) as *mut lpass_cdc_wsa_macro_swr_ctrl_platform_data);
            (*(wsa_priv)).child_count = (0 as i32);
            {
                node = of_get_next_available_child((((*((*(wsa_priv)).dev)).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child((((*((*(wsa_priv)).dev)).of_node) as *const device_node), node); node = __v; __v }; }
                    if !(((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                    if ((strnstr((*(node)).name, ((b"wsa_swr_master\0".as_ptr()) as *const u8), strlen(((b"wsa_swr_master\0".as_ptr()) as *const u8)))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                        sized_strscpy((((&raw mut (plat_dev_name))) as *mut u8), ((b"wsa_swr_ctrl\0".as_ptr()) as *const u8), (((79 as i32)) as u64));
                    } else {
                        if ((strnstr((*(node)).name, ((b"msm_cdc_pinctrl\0".as_ptr()) as *const u8), strlen(((b"msm_cdc_pinctrl\0".as_ptr()) as *const u8)))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                            sized_strscpy((((&raw mut (plat_dev_name))) as *mut u8), (*(node)).name, (((79 as i32)) as u64));
                        } else {
                            continue '__kf_loop_1;
                        }
                    }
                    pdev = platform_device_alloc((((((&raw mut (plat_dev_name))) as *mut u8)) as *const u8), ((1 as i32)).wrapping_neg());
                    if (!(!(pdev).is_null())) {
                        { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: pdev memory alloc failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_add_child_devices\0".as_ptr()) as *const u8));
 };
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    ((*(pdev)).dev).parent = (*(wsa_priv)).dev;
                    ((*(pdev)).dev).of_node = node;
                    if ((strnstr((*(node)).name, ((b"wsa_swr_master\0".as_ptr()) as *const u8), strlen(((b"wsa_swr_master\0".as_ptr()) as *const u8)))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                        ret = platform_device_add_data(pdev, ((platdata) as *const core::ffi::c_void), (56u64));
                        if (ret) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: cannot add plat data ctrl:%d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_add_child_devices\0".as_ptr()) as *const u8), ((ctrl_num) as i32));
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
_res } }) as *mut lpass_cdc_wsa_macro_swr_ctrl_data);
                        if (!(!(temp).is_null())) {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"out of memory\n\0".as_ptr()) as *const u8));
 };
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_fail_pdev_add;
                        }
                        swr_ctrl_data = temp;
                        ((*(swr_ctrl_data).wrapping_offset((ctrl_num) as isize))).wsa_swr_pdev = pdev;
                        { let __old = ctrl_num; let __nv = (__old).wrapping_add(1); ctrl_num = __nv; __old };
                        {  };
                        (*(wsa_priv)).swr_ctrl_data = swr_ctrl_data;
                    }
                    ret = platform_device_add(pdev);
                    if (ret) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Cannot add platform device\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_add_child_devices\0".as_ptr()) as *const u8));
 };
                        break '__lbl_fail_pdev_add;
                    }
                    if (((*(wsa_priv)).child_count) < ((3 as i32))) {
                        (*((((&raw mut (*(wsa_priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset(({ let __lp = ((&raw mut (*(wsa_priv)).child_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = pdev;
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
                if !(((((count) as i32)) < ((*(wsa_priv)).child_count))) { break '__kf_loop_2; }
                platform_device_put((*((((&raw mut (*(wsa_priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset((count) as isize)));
            }
        }
    } // label: err
    return;
}

// source line 3816
unsafe extern "C" fn lpass_cdc_wsa_macro_cooling_adjust_gain(mut work: *mut work_struct) {
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut gain: u8 = (0 as u8);
    wsa_priv = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((616 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lpass_cdc_wsa_macro_priv) };
    if (!(!(wsa_priv).is_null())) {
        { {
}
_printk(((b"\x013%s: priv is null for macro!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_cooling_adjust_gain\0".as_ptr()) as *const u8)) };
        return;
    }
    if (((!(!((*(wsa_priv)).dev).is_null()))) || ((!(!((*((*(wsa_priv)).dev)).of_node).is_null())))) {
        { {
}
_dev_err((((*(wsa_priv)).dev) as *const device), ((b"%s: DT node for wsa_priv does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_cooling_adjust_gain\0".as_ptr()) as *const u8));
 };
        return;
    }
    if (*(wsa_priv)).dapm_mclk_enable {
        gain = (((((((*(wsa_priv)).rx0_origin_gain) as u32)).wrapping_sub((*(wsa_priv)).thermal_cur_state))) as u8);
        snd_soc_component_update_bits((*(wsa_priv)).component, (((9236 as i32)) as u32), (((255 as i32)) as u32), ((gain) as u32));
        {  };
        gain = (((((((*(wsa_priv)).rx1_origin_gain) as u32)).wrapping_sub((*(wsa_priv)).thermal_cur_state))) as u8);
        snd_soc_component_update_bits((*(wsa_priv)).component, (((9364 as i32)) as u32), (((255 as i32)) as u32), ((gain) as u32));
        {  };
    }
    return;
}

// source line 3858
unsafe extern "C" fn lpass_cdc_wsa_macro_read_array(mut pdev: *mut platform_device, mut name: *const u8, mut num_values: i32, mut output: *mut u32) -> i32 {
    let mut len: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    if (!(!(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), name, (((((&raw mut (size))) as *mut u32)) as *mut i32))).is_null())) {
        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: missing %s\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_read_array\0".as_ptr()) as *const u8), name);
 };
        return (0 as i32);
    }
    len = (({ let __a: u64 = ((size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    if ((len) != (((num_values) as u32))) {
        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: invalid number of %s\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_read_array\0".as_ptr()) as *const u8), name);
 };
        return ((22 as i32)).wrapping_neg();
    }
    ret = ((of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), name, output, ((len) as u64))) as u32);
    if (ret) != 0 {
        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Failed to read %s\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_read_array\0".as_ptr()) as *const u8), name);
 };
    }
    return (0 as i32);
}

// source line 3883
unsafe extern "C" fn lpass_cdc_wsa_macro_init_ops(mut ops: *mut macro_ops, mut wsa_io_base: *mut u8) {
    memset(((ops) as *mut core::ffi::c_void), (0 as i32), (112u64));
    (*(ops)).init = Some(lpass_cdc_wsa_macro_init);
    (*(ops)).exit = Some(lpass_cdc_wsa_macro_deinit);
    (*(ops)).io_base = wsa_io_base;
    (*(ops)).dai_ptr = (((&raw mut (lpass_cdc_wsa_macro_dai))) as *mut snd_soc_dai_driver);
    (*(ops)).num_dais = (((6 as u64)) as u16);
    (*(ops)).event_handler = Some(lpass_cdc_wsa_macro_event_handler);
    (*(ops)).set_port_map = Some(lpass_cdc_wsa_macro_set_port_map);
}

// source line 3896
unsafe extern "C" fn lpass_cdc_wsa_macro_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ops: macro_ops = core::mem::zeroed::<macro_ops>();
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut wsa_base_addr: u32 = 0 as u32;
    let mut default_clk_id: u32 = 0 as u32;
    let mut thermal_max_state: u32 = 0 as u32;
    let mut wsa_io_base: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut is_used_wsa_swr_gpio: u32 = 0 as u32;
    let mut noise_gate_mode: u32 = 0 as u32;
    let mut is_used_wsa_swr_gpio_dt: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_reg_macro_fail: {
        ret = (0 as i32);
        is_used_wsa_swr_gpio = (((1 as i32)) as u32);
        is_used_wsa_swr_gpio_dt = ((b"qcom,is-used-swr-gpio\0".as_ptr()) as *const u8);
        if (!(lpass_cdc_is_va_macro_registered((((&raw mut (*(pdev)).dev)) as *mut device)))) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: va-macro not registered yet, defer\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((517 as i32)).wrapping_neg();
        }
        wsa_priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (712u64), (3264 as u32))) as *mut lpass_cdc_wsa_macro_priv);
        if (!(!(wsa_priv).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(wsa_priv)).pre_dev_up = ((1 as i32)) != 0;
        (*(wsa_priv)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((&raw mut (wsa_base_addr))) as *mut u32));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_probe\0".as_ptr()) as *const u8), ((b"reg\0".as_ptr()) as *mut u8));
 };
            return ret;
        }
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"wsa_data_fs_ctl_reg\0".as_ptr()) as *const u8), (((&raw mut (*(wsa_priv)).wsa_fs_ctl_reg)) as *mut u32));
        if (ret) != 0 {
            {  };
        }
        if (((!(!((*(wsa_priv)).wsa_fs_reg_base).is_null()))) && (((*(wsa_priv)).wsa_fs_ctl_reg) != 0)) {
            (*(wsa_priv)).wsa_fs_reg_base = ((devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), (((*(wsa_priv)).wsa_fs_ctl_reg) as u64), (((4096 as i32)) as u64))) as *mut u8);
        }
        if !(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), is_used_wsa_swr_gpio_dt, (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), is_used_wsa_swr_gpio_dt, (((&raw mut (is_used_wsa_swr_gpio))) as *mut u32));
            if (ret) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: error reading %s in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_probe\0".as_ptr()) as *const u8), is_used_wsa_swr_gpio_dt);
 };
                is_used_wsa_swr_gpio = (((1 as i32)) as u32);
            }
        }
        (*(wsa_priv)).wsa_swr_gpio_p = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,wsa-swr-gpios\0".as_ptr()) as *const u8), (0 as i32));
        if (((!(!((*(wsa_priv)).wsa_swr_gpio_p).is_null()))) && ((is_used_wsa_swr_gpio) != 0)) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swr_gpios handle not provided!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((msm_cdc_pinctrl_get_state((*(wsa_priv)).wsa_swr_gpio_p)) < ((0 as i32)))) && ((is_used_wsa_swr_gpio) != 0)) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: failed to get swr pin state\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((517 as i32)).wrapping_neg();
        }
        msm_cdc_pinctrl_set_wakeup_capable((*(wsa_priv)).wsa_swr_gpio_p, ((0 as i32)) != 0);
        wsa_io_base = ((devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), ((wsa_base_addr) as u64), (((4096 as i32)) as u64))) as *mut u8);
        if (!(!(wsa_io_base).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: ioremap failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        lpass_cdc_wsa_macro_read_array(pdev, ((b"qcom,wsa-rloads\0".as_ptr()) as *const u8), (2 as i32), (((&raw mut (*(wsa_priv)).wsa_rload)) as *mut u32));
        lpass_cdc_wsa_macro_read_array(pdev, ((b"qcom,wsa-system-gains\0".as_ptr()) as *const u8), (4 as i32), (((&raw mut (*(wsa_priv)).wsa_sys_gain)) as *mut u32));
        lpass_cdc_wsa_macro_read_array(pdev, ((b"qcom,wsa-bat-cfgs\0".as_ptr()) as *const u8), (2 as i32), (((&raw mut (*(wsa_priv)).wsa_bat_cfg)) as *mut u32));
        (*(wsa_priv)).wsa_io_base = wsa_io_base;
        (*(wsa_priv)).reset_swr = ((1 as i32)) != 0;
        {
            {
                __init_work((((&raw mut (*(wsa_priv)).lpass_cdc_wsa_macro_add_child_devices_work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(wsa_priv)).lpass_cdc_wsa_macro_add_child_devices_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(wsa_priv)).lpass_cdc_wsa_macro_add_child_devices_work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(wsa_priv)).lpass_cdc_wsa_macro_add_child_devices_work)) as *mut work_struct))).func = Some(lpass_cdc_wsa_macro_add_child_devices);
            }
        }
        {
            {
                __init_work((((&raw mut (*(wsa_priv)).lpass_cdc_wsa_macro_cooling_work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(wsa_priv)).lpass_cdc_wsa_macro_cooling_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(wsa_priv)).lpass_cdc_wsa_macro_cooling_work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(wsa_priv)).lpass_cdc_wsa_macro_cooling_work)) as *mut work_struct))).func = Some(lpass_cdc_wsa_macro_cooling_adjust_gain);
            }
        }
        ((*(wsa_priv)).swr_plat_data).handle = ((wsa_priv) as *mut core::ffi::c_void);
        ((*(wsa_priv)).swr_plat_data).read = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32>::None);
        ((*(wsa_priv)).swr_plat_data).write = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32, i32) -> i32>::None);
        ((*(wsa_priv)).swr_plat_data).bulk_write = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32, *mut u32, u64) -> i32>::None);
        ((*(wsa_priv)).swr_plat_data).clk = Some(wsa_swrm_clock);
        ((*(wsa_priv)).swr_plat_data).core_vote = Some(lpass_cdc_wsa_macro_core_vote);
        ((*(wsa_priv)).swr_plat_data).handle_irq = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, *mut core::ffi::c_void, i32) -> i32>::None);
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,default-clk-id\0".as_ptr()) as *const u8), (((&raw mut (default_clk_id))) as *mut u32));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_probe\0".as_ptr()) as *const u8), ((b"qcom,mux0-clk-id\0".as_ptr()) as *mut u8));
 };
            default_clk_id = (((2 as i32)) as u32);
        }
        (*(wsa_priv)).default_clk_id = ((default_clk_id) as u16);
        dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((wsa_priv) as *mut core::ffi::c_void));
        {
            __mutex_init((((&raw mut (*(wsa_priv)).mclk_lock)) as *mut mutex), ((b"&wsa_priv->mclk_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
        }
        {
            __mutex_init((((&raw mut (*(wsa_priv)).swr_clk_lock)) as *mut mutex), ((b"&wsa_priv->swr_clk_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__3))) as *mut lock_class_key));
        }
        lpass_cdc_wsa_macro_init_ops((((&raw mut (ops))) as *mut macro_ops), wsa_io_base);
        (ops).clk_id_req = (*(wsa_priv)).default_clk_id;
        (ops).default_clk_id = (*(wsa_priv)).default_clk_id;
        ret = lpass_cdc_register_macro((((&raw mut (*(pdev)).dev)) as *mut device), (((2 as i32)) as u16), (((&raw mut (ops))) as *mut macro_ops));
        if ((ret) < ((0 as i32))) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: register macro failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_probe\0".as_ptr()) as *const u8));
 };
            break '__lbl_reg_macro_fail;
        }
        if !(of_find_property((((*((*(wsa_priv)).dev)).of_node) as *const device_node), ((b"#cooling-cells\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,thermal-max-state\0".as_ptr()) as *const u8), (((&raw mut (thermal_max_state))) as *mut u32));
            if (ret) != 0 {
                { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_probe\0".as_ptr()) as *const u8), ((b"qcom,thermal-max-state\0".as_ptr()) as *mut u8));
 };
                (*(wsa_priv)).thermal_max_state = (((11 as i32)) as u32);
            } else {
                (*(wsa_priv)).thermal_max_state = thermal_max_state;
            }
            (*(wsa_priv)).tcdev = devm_thermal_of_cooling_device_register((((&raw mut (*(pdev)).dev)) as *mut device), (0 as u32), ((b"wsa\0".as_ptr()) as *const u8), ((wsa_priv) as *mut core::ffi::c_void), (((((&raw mut (wsa_cooling_ops))) as *mut thermal_cooling_device_ops)) as *const thermal_cooling_device_ops));
            if __kforge_is_err((((*(wsa_priv)).tcdev) as *const core::ffi::c_void)) {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: failed to register wsa macro as cooling device\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_probe\0".as_ptr()) as *const u8));
 };
                (*(wsa_priv)).tcdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut thermal_cooling_device);
            }
        }
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,noise-gate-mode\0".as_ptr()) as *const u8), (((&raw mut (noise_gate_mode))) as *mut u32));
        if (ret) != 0 {
            { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_wsa_macro_probe\0".as_ptr()) as *const u8), ((b"qcom,noise-gate-mode\0".as_ptr()) as *mut u8));
 };
            (*(wsa_priv)).noise_gate_mode = (0 as i32);
        } else {
            if ((((noise_gate_mode) >= ((0 as u32)))) && (((noise_gate_mode) <= ((((3 as i32)) as u32))))) {
                (*(wsa_priv)).noise_gate_mode = ((noise_gate_mode) as i32);
            } else {
                (*(wsa_priv)).noise_gate_mode = (0 as i32);
            }
        }
        pm_runtime_set_autosuspend_delay((((&raw mut (*(pdev)).dev)) as *mut device), (50 as i32));
        pm_runtime_use_autosuspend((((&raw mut (*(pdev)).dev)) as *mut device));
        pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
        pm_suspend_ignore_children((((&raw mut (*(pdev)).dev)) as *mut device), ((1 as i32)) != 0);
        pm_runtime_enable((((&raw mut (*(pdev)).dev)) as *mut device));
        schedule_work((((&raw mut (*(wsa_priv)).lpass_cdc_wsa_macro_add_child_devices_work)) as *mut work_struct));
        return ret;
    } // label: reg_macro_fail
    mutex_destroy((((&raw mut (*(wsa_priv)).mclk_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(wsa_priv)).swr_clk_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 4068
unsafe extern "C" fn lpass_cdc_wsa_macro_remove(mut pdev: *mut platform_device) {
    let mut wsa_priv: *mut lpass_cdc_wsa_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_wsa_macro_priv);
    let mut count: u16 = (0 as u16);
    wsa_priv = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut lpass_cdc_wsa_macro_priv);
    if (!(!(wsa_priv).is_null())) {
        return;
    }
    cancel_delayed_work_sync((((&raw mut ((*(wsa_priv)).wsa_vi_dec_enable_work).dwork)) as *mut delayed_work));
    if !((*(wsa_priv)).tcdev).is_null() {
        thermal_cooling_device_unregister((*(wsa_priv)).tcdev);
    }
    {
        count = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((((((count) as i32)) < ((*(wsa_priv)).child_count))) && (((((count) as i32)) < ((3 as i32)))))) { break '__kf_loop_1; }
            platform_device_unregister((*((((&raw mut (*(wsa_priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset((count) as isize)));
        }
    }
    pm_runtime_disable((((&raw mut (*(pdev)).dev)) as *mut device));
    pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
    lpass_cdc_unregister_macro((((&raw mut (*(pdev)).dev)) as *mut device), (((2 as i32)) as u16));
    mutex_destroy((((&raw mut (*(wsa_priv)).mclk_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(wsa_priv)).swr_clk_lock)) as *mut mutex));
}

// source line 121
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn lpass_cdc_wsa_macro_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (lpass_cdc_wsa_macro_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"lpass_cdc_wsa_macro_dlkm\0".as_ptr()) as *const u8));
}

// source line 129
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn lpass_cdc_wsa_macro_driver_exit() {
    platform_driver_unregister((((&raw mut (lpass_cdc_wsa_macro_driver))) as *mut platform_driver));
}

