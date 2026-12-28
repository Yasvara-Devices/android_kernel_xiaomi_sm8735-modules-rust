// ===========================================================================
// LAYER 1: Module Core Logic — wcd939x
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcd939x/wcd939x.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut tx_mode_bit: [u8; 7] = unsafe { { let mut __init: [u8; 7] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (((2 as i32)) as u8);
__init[3] = (((4 as i32)) as u8);
__init[4] = (((8 as i32)) as u8);
__init[5] = (((16 as i32)) as u8);
__init[6] = (((32 as i32)) as u8);
__init } };
    pub static hph_analog_gain: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((4 as i32)) as u32);
__init[1] = (((8u64)) as u32);
__init[2] = (((600 as i32)) as u32);
__init[3] = ((((3000 as i32)).wrapping_neg()) as u32);
__init } };
    pub static analog_gain: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((8u64)) as u32);
__init[2] = (0 as u32);
__init[3] = (((65561 as i32)) as u32);
__init } };
    pub static mut wcd939x_version: i32 = (2 as i32);
    pub static wcd939x_irqs: [regmap_irq; 17] = unsafe { { let mut __init: [regmap_irq; 17] = core::mem::zeroed();
__init[0].reg_offset = (0 as u32);
__init[0].mask = (((1 as i32)) as u32);
__init[1].reg_offset = (0 as u32);
__init[1].mask = (((2 as i32)) as u32);
__init[2].reg_offset = (0 as u32);
__init[2].mask = (((4 as i32)) as u32);
__init[3].reg_offset = (0 as u32);
__init[3].mask = (((8 as i32)) as u32);
__init[4].reg_offset = (0 as u32);
__init[4].mask = (((16 as i32)) as u32);
__init[5].reg_offset = (0 as u32);
__init[5].mask = (((32 as i32)) as u32);
__init[6].reg_offset = (0 as u32);
__init[6].mask = (((64 as i32)) as u32);
__init[7].reg_offset = (0 as u32);
__init[7].mask = (((128 as i32)) as u32);
__init[8].reg_offset = (((1 as i32)) as u32);
__init[8].mask = (((1 as i32)) as u32);
__init[9].reg_offset = (((1 as i32)) as u32);
__init[9].mask = (((2 as i32)) as u32);
__init[10].reg_offset = (((1 as i32)) as u32);
__init[10].mask = (((4 as i32)) as u32);
__init[11].reg_offset = (((1 as i32)) as u32);
__init[11].mask = (((32 as i32)) as u32);
__init[12].reg_offset = (((1 as i32)) as u32);
__init[12].mask = (((64 as i32)) as u32);
__init[13].reg_offset = (((1 as i32)) as u32);
__init[13].mask = (((128 as i32)) as u32);
__init[14].reg_offset = (((2 as i32)) as u32);
__init[14].mask = (((2 as i32)) as u32);
__init[15].reg_offset = (((2 as i32)) as u32);
__init[15].mask = (((4 as i32)) as u32);
__init[16].reg_offset = (((2 as i32)) as u32);
__init[16].mask = (((8 as i32)) as u32);
__init } };
    pub static mut wcd939x_regmap_irq_chip: regmap_irq_chip = unsafe { { let mut __init: regmap_irq_chip = core::mem::zeroed();
__init.name = ((b"wcd939x\0".as_ptr()) as *const u8);
__init.irqs = (((&raw const (wcd939x_irqs))) as *const regmap_irq);
__init.num_irqs = (((17 as u64)) as i32);
__init.num_regs = (3 as i32);
__init.status_base = (((13422 as i32)) as u32);
__init.mask_base = (((13419 as i32)) as u32);
__init.ack_base = (((13425 as i32)) as u32);
regmap_irq_chip::__bf_set_use_ack(&raw mut __init, (((1 as i32)) as u32));
regmap_irq_chip::__bf_set_runtime_pm(&raw mut __init, (0 as u32));
__init.handle_post_irq = Some(wcd939x_handle_post_irq);
__init.irq_drv_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut tx_master_ch_text: [*const u8; 15] = unsafe { { let mut __init: [*const u8; 15] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"SWRM_PCM_OUT\0".as_ptr()) as *const u8);
__init[2] = ((b"SWRM_TX1_CH1\0".as_ptr()) as *const u8);
__init[3] = ((b"SWRM_TX1_CH2\0".as_ptr()) as *const u8);
__init[4] = ((b"SWRM_TX1_CH3\0".as_ptr()) as *const u8);
__init[5] = ((b"SWRM_TX1_CH4\0".as_ptr()) as *const u8);
__init[6] = ((b"SWRM_TX2_CH1\0".as_ptr()) as *const u8);
__init[7] = ((b"SWRM_TX2_CH2\0".as_ptr()) as *const u8);
__init[8] = ((b"SWRM_TX2_CH3\0".as_ptr()) as *const u8);
__init[9] = ((b"SWRM_TX2_CH4\0".as_ptr()) as *const u8);
__init[10] = ((b"SWRM_TX3_CH1\0".as_ptr()) as *const u8);
__init[11] = ((b"SWRM_TX3_CH2\0".as_ptr()) as *const u8);
__init[12] = ((b"SWRM_TX3_CH3\0".as_ptr()) as *const u8);
__init[13] = ((b"SWRM_TX3_CH4\0".as_ptr()) as *const u8);
__init[14] = ((b"SWRM_PCM_IN\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static tx_master_ch_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((15 as u64)) as u32);
__init.texts = (((&raw mut (tx_master_ch_text))) as *const *const u8);
__init } };
    pub static mut tx_mode_mux_text_wcd9390: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"ADC_INVALID\0".as_ptr()) as *const u8);
__init[1] = ((b"ADC_HIFI\0".as_ptr()) as *const u8);
__init[2] = ((b"ADC_LO_HIF\0".as_ptr()) as *const u8);
__init[3] = ((b"ADC_NORMAL\0".as_ptr()) as *const u8);
__init[4] = ((b"ADC_LP\0".as_ptr()) as *const u8);
__init } };
    pub static tx_mode_mux_enum_wcd9390: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((5 as u64)) as u32);
__init.texts = (((&raw mut (tx_mode_mux_text_wcd9390))) as *const *const u8);
__init } };
    pub static mut tx_mode_mux_text: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"ADC_INVALID\0".as_ptr()) as *const u8);
__init[1] = ((b"ADC_HIFI\0".as_ptr()) as *const u8);
__init[2] = ((b"ADC_LO_HIF\0".as_ptr()) as *const u8);
__init[3] = ((b"ADC_NORMAL\0".as_ptr()) as *const u8);
__init[4] = ((b"ADC_LP\0".as_ptr()) as *const u8);
__init[5] = ((b"ADC_ULP1\0".as_ptr()) as *const u8);
__init[6] = ((b"ADC_ULP2\0".as_ptr()) as *const u8);
__init } };
    pub static tx_mode_mux_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((7 as u64)) as u32);
__init.texts = (((&raw mut (tx_mode_mux_text))) as *const *const u8);
__init } };
    pub static mut rx_hph_mode_mux_text_wcd9390: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"CLS_H_INVALID\0".as_ptr()) as *const u8);
__init[1] = ((b"CLS_H_INVALID_1\0".as_ptr()) as *const u8);
__init[2] = ((b"CLS_H_LP\0".as_ptr()) as *const u8);
__init[3] = ((b"CLS_AB\0".as_ptr()) as *const u8);
__init[4] = ((b"CLS_H_LOHIFI\0".as_ptr()) as *const u8);
__init[5] = ((b"CLS_H_ULP\0".as_ptr()) as *const u8);
__init[6] = ((b"CLS_H_INVALID_2\0".as_ptr()) as *const u8);
__init[7] = ((b"CLS_AB_LP\0".as_ptr()) as *const u8);
__init[8] = ((b"CLS_AB_LOHIFI\0".as_ptr()) as *const u8);
__init } };
    pub static mut wcd939x_ear_pa_gain_text: [*const u8; 17] = unsafe { { let mut __init: [*const u8; 17] = core::mem::zeroed();
__init[0] = ((b"G_6_DB\0".as_ptr()) as *const u8);
__init[1] = ((b"G_4P5_DB\0".as_ptr()) as *const u8);
__init[2] = ((b"G_3_DB\0".as_ptr()) as *const u8);
__init[3] = ((b"G_1P5_DB\0".as_ptr()) as *const u8);
__init[4] = ((b"G_0_DB\0".as_ptr()) as *const u8);
__init[5] = ((b"G_M1P5_DB\0".as_ptr()) as *const u8);
__init[6] = ((b"G_M3_DB\0".as_ptr()) as *const u8);
__init[7] = ((b"G_M4P5_DB\0".as_ptr()) as *const u8);
__init[8] = ((b"G_M6_DB\0".as_ptr()) as *const u8);
__init[9] = ((b"G_7P5_DB\0".as_ptr()) as *const u8);
__init[10] = ((b"G_M9_DB\0".as_ptr()) as *const u8);
__init[11] = ((b"G_M10P5_DB\0".as_ptr()) as *const u8);
__init[12] = ((b"G_M12_DB\0".as_ptr()) as *const u8);
__init[13] = ((b"G_M13P5_DB\0".as_ptr()) as *const u8);
__init[14] = ((b"G_M15_DB\0".as_ptr()) as *const u8);
__init[15] = ((b"G_M16P5_DB\0".as_ptr()) as *const u8);
__init[16] = ((b"G_M18_DB\0".as_ptr()) as *const u8);
__init } };
    pub static rx_hph_mode_mux_enum_wcd9390: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (rx_hph_mode_mux_text_wcd9390))) as *const *const u8);
__init } };
    pub static wcd939x_ear_pa_gain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((17 as u64)) as u32);
__init.texts = (((&raw mut (wcd939x_ear_pa_gain_text))) as *const *const u8);
__init } };
    pub static mut rx_hph_mode_mux_text: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"CLS_H_INVALID\0".as_ptr()) as *const u8);
__init[1] = ((b"CLS_H_HIFI\0".as_ptr()) as *const u8);
__init[2] = ((b"CLS_H_LP\0".as_ptr()) as *const u8);
__init[3] = ((b"CLS_AB\0".as_ptr()) as *const u8);
__init[4] = ((b"CLS_H_LOHIFI\0".as_ptr()) as *const u8);
__init[5] = ((b"CLS_H_ULP\0".as_ptr()) as *const u8);
__init[6] = ((b"CLS_AB_HIFI\0".as_ptr()) as *const u8);
__init[7] = ((b"CLS_AB_LP\0".as_ptr()) as *const u8);
__init[8] = ((b"CLS_AB_LOHIFI\0".as_ptr()) as *const u8);
__init } };
    pub static rx_hph_mode_mux_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (rx_hph_mode_mux_text))) as *const *const u8);
__init } };
    pub static wcd9390_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 6]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 6]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"EAR PA GAIN\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_enum_double);
(*__p)[0].get = Some(wcd939x_ear_pa_gain_get);
(*__p)[0].put = Some(wcd939x_ear_pa_gain_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (wcd939x_ear_pa_gain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"RX HPH Mode\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_enum_double);
(*__p)[1].get = Some(wcd939x_rx_hph_mode_get);
(*__p)[1].put = Some(wcd939x_rx_hph_mode_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_hph_mode_mux_enum_wcd9390))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"TX0 MODE\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_enum_double);
(*__p)[2].get = Some(wcd939x_tx_mode_get);
(*__p)[2].put = Some(wcd939x_tx_mode_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_mode_mux_enum_wcd9390))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"TX1 MODE\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_enum_double);
(*__p)[3].get = Some(wcd939x_tx_mode_get);
(*__p)[3].put = Some(wcd939x_tx_mode_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_mode_mux_enum_wcd9390))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"TX2 MODE\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_enum_double);
(*__p)[4].get = Some(wcd939x_tx_mode_get);
(*__p)[4].put = Some(wcd939x_tx_mode_put);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_mode_mux_enum_wcd9390))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"TX3 MODE\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_enum_double);
(*__p)[5].get = Some(wcd939x_tx_mode_get);
(*__p)[5].put = Some(wcd939x_tx_mode_put);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_mode_mux_enum_wcd9390))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static wcd9395_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 5]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 5]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"RX HPH Mode\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_enum_double);
(*__p)[0].get = Some(wcd939x_rx_hph_mode_get);
(*__p)[0].put = Some(wcd939x_rx_hph_mode_put);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_hph_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"TX0 MODE\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_enum_double);
(*__p)[1].get = Some(wcd939x_tx_mode_get);
(*__p)[1].put = Some(wcd939x_tx_mode_put);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"TX1 MODE\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_enum_double);
(*__p)[2].get = Some(wcd939x_tx_mode_get);
(*__p)[2].put = Some(wcd939x_tx_mode_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"TX2 MODE\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_enum_double);
(*__p)[3].get = Some(wcd939x_tx_mode_get);
(*__p)[3].put = Some(wcd939x_tx_mode_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"TX3 MODE\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_enum_double);
(*__p)[4].get = Some(wcd939x_tx_mode_get);
(*__p)[4].put = Some(wcd939x_tx_mode_put);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
__init.reg = (12595 as i32);
__init.rreg = (12595 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (24 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_5: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (12598 as i32);
__init.rreg = (12598 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (24 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_6: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (12302 as i32);
__init.rreg = (12302 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (20 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_7: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (12303 as i32);
__init.rreg = (12303 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (20 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_8: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (12304 as i32);
__init.rreg = (12304 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (20 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_9: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (12305 as i32);
__init.rreg = (12305 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (20 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_10: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_11: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static wcd939x_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 28]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 28]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"HPHL_COMP Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(wcd939x_get_compander);
(*__p)[0].put = Some(wcd939x_set_compander);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"HPHR_COMP Switch\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(wcd939x_get_compander);
(*__p)[1].put = Some(wcd939x_set_compander);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"LDOH Enable\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(wcd939x_ldoh_get);
(*__p)[2].put = Some(wcd939x_ldoh_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"ADC2_BCS Disable\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(wcd939x_bcs_get);
(*__p)[3].put = Some(wcd939x_bcs_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_3))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"HPHL Volume\0".as_ptr()) as *const u8);
(*__p)[4].access = (((19 as i32)) as u32);
(*__p)[4].tlv.p = (((&raw const (hph_analog_gain))) as *const u32);
(*__p)[4].info = Some(snd_soc_info_volsw);
(*__p)[4].get = Some(snd_soc_get_volsw);
(*__p)[4].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_4))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"HPHR Volume\0".as_ptr()) as *const u8);
(*__p)[5].access = (((19 as i32)) as u32);
(*__p)[5].tlv.p = (((&raw const (hph_analog_gain))) as *const u32);
(*__p)[5].info = Some(snd_soc_info_volsw);
(*__p)[5].get = Some(snd_soc_get_volsw);
(*__p)[5].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_5))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"ADC1 Volume\0".as_ptr()) as *const u8);
(*__p)[6].access = (((19 as i32)) as u32);
(*__p)[6].tlv.p = (((&raw const (analog_gain))) as *const u32);
(*__p)[6].info = Some(snd_soc_info_volsw);
(*__p)[6].get = Some(snd_soc_get_volsw);
(*__p)[6].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_6))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"ADC2 Volume\0".as_ptr()) as *const u8);
(*__p)[7].access = (((19 as i32)) as u32);
(*__p)[7].tlv.p = (((&raw const (analog_gain))) as *const u32);
(*__p)[7].info = Some(snd_soc_info_volsw);
(*__p)[7].get = Some(snd_soc_get_volsw);
(*__p)[7].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_7))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[8].iface = (2 as i32);
(*__p)[8].name = ((b"ADC3 Volume\0".as_ptr()) as *const u8);
(*__p)[8].access = (((19 as i32)) as u32);
(*__p)[8].tlv.p = (((&raw const (analog_gain))) as *const u32);
(*__p)[8].info = Some(snd_soc_info_volsw);
(*__p)[8].get = Some(snd_soc_get_volsw);
(*__p)[8].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[8].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_8))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[9].iface = (2 as i32);
(*__p)[9].name = ((b"ADC4 Volume\0".as_ptr()) as *const u8);
(*__p)[9].access = (((19 as i32)) as u32);
(*__p)[9].tlv.p = (((&raw const (analog_gain))) as *const u32);
(*__p)[9].info = Some(snd_soc_info_volsw);
(*__p)[9].get = Some(snd_soc_get_volsw);
(*__p)[9].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[9].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_9))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[10].iface = (2 as i32);
(*__p)[10].name = ((b"HPHL Compander\0".as_ptr()) as *const u8);
(*__p)[10].info = Some(snd_soc_info_volsw);
(*__p)[10].get = Some(wcd939x_hph_compander_get);
(*__p)[10].put = Some(wcd939x_hph_compander_put);
*((&raw mut (*__p)[10].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_10))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[11].iface = (2 as i32);
(*__p)[11].name = ((b"HPHR Compander\0".as_ptr()) as *const u8);
(*__p)[11].info = Some(snd_soc_info_volsw);
(*__p)[11].get = Some(wcd939x_hph_compander_get);
(*__p)[11].put = Some(wcd939x_hph_compander_put);
*((&raw mut (*__p)[11].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_11))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[12].iface = (2 as i32);
(*__p)[12].name = ((b"HPHL XTALK\0".as_ptr()) as *const u8);
(*__p)[12].info = Some(snd_soc_info_volsw);
(*__p)[12].get = Some(wcd939x_hph_xtalk_get);
(*__p)[12].put = Some(wcd939x_hph_xtalk_put);
*((&raw mut (*__p)[12].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_12))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[13].iface = (2 as i32);
(*__p)[13].name = ((b"HPHR XTALK\0".as_ptr()) as *const u8);
(*__p)[13].info = Some(snd_soc_info_volsw);
(*__p)[13].get = Some(wcd939x_hph_xtalk_get);
(*__p)[13].put = Some(wcd939x_hph_xtalk_put);
*((&raw mut (*__p)[13].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_13))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[14].iface = (2 as i32);
(*__p)[14].name = ((b"HPH PCM Enable\0".as_ptr()) as *const u8);
(*__p)[14].info = Some(snd_soc_info_volsw);
(*__p)[14].get = Some(wcd939x_hph_pcm_enable_get);
(*__p)[14].put = Some(wcd939x_hph_pcm_enable_put);
*((&raw mut (*__p)[14].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_14))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[15].iface = (2 as i32);
(*__p)[15].name = ((b"ADC1 ChMap\0".as_ptr()) as *const u8);
(*__p)[15].info = Some(snd_soc_info_enum_double);
(*__p)[15].get = Some(wcd939x_tx_master_ch_get);
(*__p)[15].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[15].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[16].iface = (2 as i32);
(*__p)[16].name = ((b"ADC2 ChMap\0".as_ptr()) as *const u8);
(*__p)[16].info = Some(snd_soc_info_enum_double);
(*__p)[16].get = Some(wcd939x_tx_master_ch_get);
(*__p)[16].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[16].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[17].iface = (2 as i32);
(*__p)[17].name = ((b"ADC3 ChMap\0".as_ptr()) as *const u8);
(*__p)[17].info = Some(snd_soc_info_enum_double);
(*__p)[17].get = Some(wcd939x_tx_master_ch_get);
(*__p)[17].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[17].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[18].iface = (2 as i32);
(*__p)[18].name = ((b"ADC4 ChMap\0".as_ptr()) as *const u8);
(*__p)[18].info = Some(snd_soc_info_enum_double);
(*__p)[18].get = Some(wcd939x_tx_master_ch_get);
(*__p)[18].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[18].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[19].iface = (2 as i32);
(*__p)[19].name = ((b"DMIC0 ChMap\0".as_ptr()) as *const u8);
(*__p)[19].info = Some(snd_soc_info_enum_double);
(*__p)[19].get = Some(wcd939x_tx_master_ch_get);
(*__p)[19].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[19].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[20].iface = (2 as i32);
(*__p)[20].name = ((b"DMIC1 ChMap\0".as_ptr()) as *const u8);
(*__p)[20].info = Some(snd_soc_info_enum_double);
(*__p)[20].get = Some(wcd939x_tx_master_ch_get);
(*__p)[20].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[20].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[21].iface = (2 as i32);
(*__p)[21].name = ((b"MBHC ChMap\0".as_ptr()) as *const u8);
(*__p)[21].info = Some(snd_soc_info_enum_double);
(*__p)[21].get = Some(wcd939x_tx_master_ch_get);
(*__p)[21].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[21].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[22].iface = (2 as i32);
(*__p)[22].name = ((b"DMIC2 ChMap\0".as_ptr()) as *const u8);
(*__p)[22].info = Some(snd_soc_info_enum_double);
(*__p)[22].get = Some(wcd939x_tx_master_ch_get);
(*__p)[22].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[22].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[23].iface = (2 as i32);
(*__p)[23].name = ((b"DMIC3 ChMap\0".as_ptr()) as *const u8);
(*__p)[23].info = Some(snd_soc_info_enum_double);
(*__p)[23].get = Some(wcd939x_tx_master_ch_get);
(*__p)[23].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[23].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[24].iface = (2 as i32);
(*__p)[24].name = ((b"DMIC4 ChMap\0".as_ptr()) as *const u8);
(*__p)[24].info = Some(snd_soc_info_enum_double);
(*__p)[24].get = Some(wcd939x_tx_master_ch_get);
(*__p)[24].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[24].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[25].iface = (2 as i32);
(*__p)[25].name = ((b"DMIC5 ChMap\0".as_ptr()) as *const u8);
(*__p)[25].info = Some(snd_soc_info_enum_double);
(*__p)[25].get = Some(wcd939x_tx_master_ch_get);
(*__p)[25].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[25].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[26].iface = (2 as i32);
(*__p)[26].name = ((b"DMIC6 ChMap\0".as_ptr()) as *const u8);
(*__p)[26].info = Some(snd_soc_info_enum_double);
(*__p)[26].get = Some(wcd939x_tx_master_ch_get);
(*__p)[26].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[26].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[27].iface = (2 as i32);
(*__p)[27].name = ((b"DMIC7 ChMap\0".as_ptr()) as *const u8);
(*__p)[27].info = Some(snd_soc_info_enum_double);
(*__p)[27].get = Some(wcd939x_tx_master_ch_get);
(*__p)[27].put = Some(wcd939x_tx_master_ch_put);
*((&raw mut (*__p)[27].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_15: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static adc1_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_15))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static adc2_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_16))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static adc3_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_17))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_18: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static adc4_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_18))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static amic1_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_19))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_20: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static amic2_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_20))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_21: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static amic3_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_21))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_22: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static amic4_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_22))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_23: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static amic5_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_23))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_24: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static va_amic1_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_24))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_25: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static va_amic2_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_25))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_26: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static va_amic3_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_26))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_27: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static va_amic4_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_27))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_28: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static va_amic5_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_28))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_29: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static dmic1_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_29))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_30: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static dmic2_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_30))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_31: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static dmic3_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_31))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static dmic4_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_32))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static dmic5_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_33))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static dmic6_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_34))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_35: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static dmic7_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_35))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_36: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static dmic8_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_36))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_37: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static ear_rdac_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_37))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_38: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static hphl_rdac_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_38))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_39: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static hphr_rdac_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_39))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut adc1_mux_text: [*const u8; 6] = unsafe { { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"CH1_AMIC_DISABLE\0".as_ptr()) as *const u8);
__init[1] = ((b"CH1_AMIC1\0".as_ptr()) as *const u8);
__init[2] = ((b"CH1_AMIC2\0".as_ptr()) as *const u8);
__init[3] = ((b"CH1_AMIC3\0".as_ptr()) as *const u8);
__init[4] = ((b"CH1_AMIC4\0".as_ptr()) as *const u8);
__init[5] = ((b"CH1_AMIC5\0".as_ptr()) as *const u8);
__init } };
    pub static adc1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12583 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((6 as u64)) as u32);
__init.texts = (((&raw mut (adc1_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static tx_adc1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"ADC1 MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (adc1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut adc2_mux_text: [*const u8; 6] = unsafe { { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"CH2_AMIC_DISABLE\0".as_ptr()) as *const u8);
__init[1] = ((b"CH2_AMIC1\0".as_ptr()) as *const u8);
__init[2] = ((b"CH2_AMIC2\0".as_ptr()) as *const u8);
__init[3] = ((b"CH2_AMIC3\0".as_ptr()) as *const u8);
__init[4] = ((b"CH2_AMIC4\0".as_ptr()) as *const u8);
__init[5] = ((b"CH2_AMIC5\0".as_ptr()) as *const u8);
__init } };
    pub static adc2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12583 as i32);
__init.shift_l = (((3 as i32)) as u8);
__init.shift_r = (((3 as i32)) as u8);
__init.items = (((6 as u64)) as u32);
__init.texts = (((&raw mut (adc2_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static tx_adc2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"ADC2 MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (adc2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut adc3_mux_text: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"CH3_AMIC_DISABLE\0".as_ptr()) as *const u8);
__init[1] = ((b"CH3_AMIC1\0".as_ptr()) as *const u8);
__init[2] = ((b"CH3_AMIC3\0".as_ptr()) as *const u8);
__init[3] = ((b"CH3_AMIC4\0".as_ptr()) as *const u8);
__init[4] = ((b"CH3_AMIC5\0".as_ptr()) as *const u8);
__init } };
    pub static adc3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12584 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((5 as u64)) as u32);
__init.texts = (((&raw mut (adc3_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static tx_adc3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"ADC3 MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (adc3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut adc4_mux_text: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"CH4_AMIC_DISABLE\0".as_ptr()) as *const u8);
__init[1] = ((b"CH4_AMIC1\0".as_ptr()) as *const u8);
__init[2] = ((b"CH4_AMIC3\0".as_ptr()) as *const u8);
__init[3] = ((b"CH4_AMIC4\0".as_ptr()) as *const u8);
__init[4] = ((b"CH4_AMIC5\0".as_ptr()) as *const u8);
__init } };
    pub static adc4_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (12584 as i32);
__init.shift_l = (((3 as i32)) as u8);
__init.shift_r = (((3 as i32)) as u8);
__init.items = (((5 as u64)) as u32);
__init.texts = (((&raw mut (adc4_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static tx_adc4_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"ADC4 MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (adc4_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut rdac3_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"RX3\0".as_ptr()) as *const u8);
__init[1] = ((b"RX1\0".as_ptr()) as *const u8);
__init } };
    pub static rdac3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (13392 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (rdac3_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static rx_rdac3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"RDAC3_MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rdac3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut rx1_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX1 MUX\0".as_ptr()) as *const u8);
__init } };
    pub static rx1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (0 as u32);
__init.texts = (((&raw mut (rx1_mux_text))) as *const *const u8);
__init.mask = (0 as u32);
__init } };
    pub static rx1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"RX1 MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut rx2_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX2 MUX\0".as_ptr()) as *const u8);
__init } };
    pub static rx2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (0 as u32);
__init.texts = (((&raw mut (rx2_mux_text))) as *const *const u8);
__init.mask = (0 as u32);
__init } };
    pub static rx2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"RX2 MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut rx3_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX3 MUX\0".as_ptr()) as *const u8);
__init } };
    pub static rx3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (0 as u32);
__init.texts = (((&raw mut (rx3_mux_text))) as *const *const u8);
__init.mask = (0 as u32);
__init } };
    pub static rx3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"RX3 MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static wcd939x_dapm_widgets: [snd_soc_dapm_widget; 92] = unsafe { { let mut __init: [snd_soc_dapm_widget; 92] = core::mem::zeroed();
__init[0].id = (0 as u32);
__init[0].name = ((b"AMIC1\0".as_ptr()) as *const u8);
__init[0].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[0].num_kcontrols = (0 as i32);
__init[0].reg = ((1 as i32)).wrapping_neg();
__init[1].id = (0 as u32);
__init[1].name = ((b"AMIC2\0".as_ptr()) as *const u8);
__init[1].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[1].num_kcontrols = (0 as i32);
__init[1].reg = ((1 as i32)).wrapping_neg();
__init[2].id = (0 as u32);
__init[2].name = ((b"AMIC3\0".as_ptr()) as *const u8);
__init[2].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[2].num_kcontrols = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init[3].id = (0 as u32);
__init[3].name = ((b"AMIC4\0".as_ptr()) as *const u8);
__init[3].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[3].num_kcontrols = (0 as i32);
__init[3].reg = ((1 as i32)).wrapping_neg();
__init[4].id = (0 as u32);
__init[4].name = ((b"AMIC5\0".as_ptr()) as *const u8);
__init[4].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[4].num_kcontrols = (0 as i32);
__init[4].reg = ((1 as i32)).wrapping_neg();
__init[5].id = (0 as u32);
__init[5].name = ((b"VA AMIC1\0".as_ptr()) as *const u8);
__init[5].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[5].num_kcontrols = (0 as i32);
__init[5].reg = ((1 as i32)).wrapping_neg();
__init[6].id = (0 as u32);
__init[6].name = ((b"VA AMIC2\0".as_ptr()) as *const u8);
__init[6].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[6].num_kcontrols = (0 as i32);
__init[6].reg = ((1 as i32)).wrapping_neg();
__init[7].id = (0 as u32);
__init[7].name = ((b"VA AMIC3\0".as_ptr()) as *const u8);
__init[7].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[7].num_kcontrols = (0 as i32);
__init[7].reg = ((1 as i32)).wrapping_neg();
__init[8].id = (0 as u32);
__init[8].name = ((b"VA AMIC4\0".as_ptr()) as *const u8);
__init[8].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[8].num_kcontrols = (0 as i32);
__init[8].reg = ((1 as i32)).wrapping_neg();
__init[9].id = (0 as u32);
__init[9].name = ((b"VA AMIC5\0".as_ptr()) as *const u8);
__init[9].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[9].num_kcontrols = (0 as i32);
__init[9].reg = ((1 as i32)).wrapping_neg();
__init[10].id = (0 as u32);
__init[10].name = ((b"IN1_HPHL\0".as_ptr()) as *const u8);
__init[10].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[10].num_kcontrols = (0 as i32);
__init[10].reg = ((1 as i32)).wrapping_neg();
__init[11].id = (0 as u32);
__init[11].name = ((b"IN2_HPHR\0".as_ptr()) as *const u8);
__init[11].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[11].num_kcontrols = (0 as i32);
__init[11].reg = ((1 as i32)).wrapping_neg();
__init[12].id = (0 as u32);
__init[12].name = ((b"IN3_EAR\0".as_ptr()) as *const u8);
__init[12].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[12].num_kcontrols = (0 as i32);
__init[12].reg = ((1 as i32)).wrapping_neg();
__init[13].id = (0 as u32);
__init[13].name = ((b"WCD_TX_DUMMY\0".as_ptr()) as *const u8);
__init[13].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[13].num_kcontrols = (0 as i32);
__init[13].reg = ((1 as i32)).wrapping_neg();
__init[14].id = (((1 as i32)) as u32);
__init[14].name = ((b"WCD_RX_DUMMY\0".as_ptr()) as *const u8);
__init[14].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[14].num_kcontrols = (0 as i32);
__init[14].reg = ((1 as i32)).wrapping_neg();
__init[15].id = (((9 as i32)) as u32);
__init[15].name = ((b"ADC1\0".as_ptr()) as *const u8);
__init[15].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[15].reg = ((1 as i32)).wrapping_neg();
__init[15].mask = (((1 as i32)) as u32);
__init[15].shift = (0 as u8);
__init[15].on_val = (((1 as i32)) as u32);
__init[15].off_val = (0 as u32);
__init[15].event = Some(wcd939x_codec_enable_adc);
__init[15].event_flags = (((9 as i32)) as u16);
__init[16].id = (((9 as i32)) as u32);
__init[16].name = ((b"ADC2\0".as_ptr()) as *const u8);
__init[16].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[16].reg = ((1 as i32)).wrapping_neg();
__init[16].mask = (((1 as i32)) as u32);
__init[16].shift = (((1 as i32)) as u8);
__init[16].on_val = (((1 as i32)) as u32);
__init[16].off_val = (0 as u32);
__init[16].event = Some(wcd939x_codec_enable_adc);
__init[16].event_flags = (((9 as i32)) as u16);
__init[17].id = (((9 as i32)) as u32);
__init[17].name = ((b"ADC3\0".as_ptr()) as *const u8);
__init[17].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[17].reg = ((1 as i32)).wrapping_neg();
__init[17].mask = (((1 as i32)) as u32);
__init[17].shift = (((2 as i32)) as u8);
__init[17].on_val = (((1 as i32)) as u32);
__init[17].off_val = (0 as u32);
__init[17].event = Some(wcd939x_codec_enable_adc);
__init[17].event_flags = (((9 as i32)) as u16);
__init[18].id = (((9 as i32)) as u32);
__init[18].name = ((b"ADC4\0".as_ptr()) as *const u8);
__init[18].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[18].reg = ((1 as i32)).wrapping_neg();
__init[18].mask = (((1 as i32)) as u32);
__init[18].shift = (((3 as i32)) as u8);
__init[18].on_val = (((1 as i32)) as u32);
__init[18].off_val = (0 as u32);
__init[18].event = Some(wcd939x_codec_enable_adc);
__init[18].event_flags = (((9 as i32)) as u16);
__init[19].id = (((9 as i32)) as u32);
__init[19].name = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[19].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[19].reg = ((1 as i32)).wrapping_neg();
__init[19].mask = (((1 as i32)) as u32);
__init[19].shift = (0 as u8);
__init[19].on_val = (((1 as i32)) as u32);
__init[19].off_val = (0 as u32);
__init[19].event = Some(wcd939x_codec_enable_dmic);
__init[19].event_flags = (((9 as i32)) as u16);
__init[20].id = (((9 as i32)) as u32);
__init[20].name = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[20].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[20].reg = ((1 as i32)).wrapping_neg();
__init[20].mask = (((1 as i32)) as u32);
__init[20].shift = (((1 as i32)) as u8);
__init[20].on_val = (((1 as i32)) as u32);
__init[20].off_val = (0 as u32);
__init[20].event = Some(wcd939x_codec_enable_dmic);
__init[20].event_flags = (((9 as i32)) as u16);
__init[21].id = (((9 as i32)) as u32);
__init[21].name = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[21].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[21].reg = ((1 as i32)).wrapping_neg();
__init[21].mask = (((1 as i32)) as u32);
__init[21].shift = (((2 as i32)) as u8);
__init[21].on_val = (((1 as i32)) as u32);
__init[21].off_val = (0 as u32);
__init[21].event = Some(wcd939x_codec_enable_dmic);
__init[21].event_flags = (((9 as i32)) as u16);
__init[22].id = (((9 as i32)) as u32);
__init[22].name = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[22].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[22].reg = ((1 as i32)).wrapping_neg();
__init[22].mask = (((1 as i32)) as u32);
__init[22].shift = (((3 as i32)) as u8);
__init[22].on_val = (((1 as i32)) as u32);
__init[22].off_val = (0 as u32);
__init[22].event = Some(wcd939x_codec_enable_dmic);
__init[22].event_flags = (((9 as i32)) as u16);
__init[23].id = (((9 as i32)) as u32);
__init[23].name = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[23].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[23].reg = ((1 as i32)).wrapping_neg();
__init[23].mask = (((1 as i32)) as u32);
__init[23].shift = (((4 as i32)) as u8);
__init[23].on_val = (((1 as i32)) as u32);
__init[23].off_val = (0 as u32);
__init[23].event = Some(wcd939x_codec_enable_dmic);
__init[23].event_flags = (((9 as i32)) as u16);
__init[24].id = (((9 as i32)) as u32);
__init[24].name = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[24].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[24].reg = ((1 as i32)).wrapping_neg();
__init[24].mask = (((1 as i32)) as u32);
__init[24].shift = (((5 as i32)) as u8);
__init[24].on_val = (((1 as i32)) as u32);
__init[24].off_val = (0 as u32);
__init[24].event = Some(wcd939x_codec_enable_dmic);
__init[24].event_flags = (((9 as i32)) as u16);
__init[25].id = (((9 as i32)) as u32);
__init[25].name = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[25].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[25].reg = ((1 as i32)).wrapping_neg();
__init[25].mask = (((1 as i32)) as u32);
__init[25].shift = (((6 as i32)) as u8);
__init[25].on_val = (((1 as i32)) as u32);
__init[25].off_val = (0 as u32);
__init[25].event = Some(wcd939x_codec_enable_dmic);
__init[25].event_flags = (((9 as i32)) as u16);
__init[26].id = (((9 as i32)) as u32);
__init[26].name = ((b"DMIC8\0".as_ptr()) as *const u8);
__init[26].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[26].reg = ((1 as i32)).wrapping_neg();
__init[26].mask = (((1 as i32)) as u32);
__init[26].shift = (((7 as i32)) as u8);
__init[26].on_val = (((1 as i32)) as u32);
__init[26].off_val = (0 as u32);
__init[26].event = Some(wcd939x_codec_enable_dmic);
__init[26].event_flags = (((9 as i32)) as u16);
__init[27].id = (((5 as i32)) as u32);
__init[27].name = ((b"ADC1 REQ\0".as_ptr()) as *const u8);
__init[27].reg = ((1 as i32)).wrapping_neg();
__init[27].mask = (((1 as i32)) as u32);
__init[27].shift = (0 as u8);
__init[27].on_val = (((1 as i32)) as u32);
__init[27].off_val = (0 as u32);
__init[27].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[27].num_kcontrols = (0 as i32);
__init[27].event = Some(wcd939x_enable_req);
__init[27].event_flags = (((9 as i32)) as u16);
__init[28].id = (((5 as i32)) as u32);
__init[28].name = ((b"ADC2 REQ\0".as_ptr()) as *const u8);
__init[28].reg = ((1 as i32)).wrapping_neg();
__init[28].mask = (((1 as i32)) as u32);
__init[28].shift = (((1 as i32)) as u8);
__init[28].on_val = (((1 as i32)) as u32);
__init[28].off_val = (0 as u32);
__init[28].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[28].num_kcontrols = (0 as i32);
__init[28].event = Some(wcd939x_enable_req);
__init[28].event_flags = (((9 as i32)) as u16);
__init[29].id = (((5 as i32)) as u32);
__init[29].name = ((b"ADC3 REQ\0".as_ptr()) as *const u8);
__init[29].reg = ((1 as i32)).wrapping_neg();
__init[29].mask = (((1 as i32)) as u32);
__init[29].shift = (((2 as i32)) as u8);
__init[29].on_val = (((1 as i32)) as u32);
__init[29].off_val = (0 as u32);
__init[29].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[29].num_kcontrols = (0 as i32);
__init[29].event = Some(wcd939x_enable_req);
__init[29].event_flags = (((9 as i32)) as u16);
__init[30].id = (((5 as i32)) as u32);
__init[30].name = ((b"ADC4 REQ\0".as_ptr()) as *const u8);
__init[30].reg = ((1 as i32)).wrapping_neg();
__init[30].mask = (((1 as i32)) as u32);
__init[30].shift = (((3 as i32)) as u8);
__init[30].on_val = (((1 as i32)) as u32);
__init[30].off_val = (0 as u32);
__init[30].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[30].num_kcontrols = (0 as i32);
__init[30].event = Some(wcd939x_enable_req);
__init[30].event_flags = (((9 as i32)) as u16);
__init[31].id = (((5 as i32)) as u32);
__init[31].name = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[31].reg = ((1 as i32)).wrapping_neg();
__init[31].mask = (((1 as i32)) as u32);
__init[31].shift = (0 as u8);
__init[31].on_val = (((1 as i32)) as u32);
__init[31].off_val = (0 as u32);
__init[31].kcontrol_news = (((((&raw const (amic1_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[31].num_kcontrols = (((1 as u64)) as i32);
__init[31].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[31].event_flags = (((9 as i32)) as u16);
__init[32].id = (((5 as i32)) as u32);
__init[32].name = ((b"AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[32].reg = ((1 as i32)).wrapping_neg();
__init[32].mask = (((1 as i32)) as u32);
__init[32].shift = (0 as u8);
__init[32].on_val = (((1 as i32)) as u32);
__init[32].off_val = (0 as u32);
__init[32].kcontrol_news = (((((&raw const (amic2_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[32].num_kcontrols = (((1 as u64)) as i32);
__init[32].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[32].event_flags = (((9 as i32)) as u16);
__init[33].id = (((5 as i32)) as u32);
__init[33].name = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[33].reg = ((1 as i32)).wrapping_neg();
__init[33].mask = (((1 as i32)) as u32);
__init[33].shift = (0 as u8);
__init[33].on_val = (((1 as i32)) as u32);
__init[33].off_val = (0 as u32);
__init[33].kcontrol_news = (((((&raw const (amic3_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[33].num_kcontrols = (((1 as u64)) as i32);
__init[33].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[33].event_flags = (((9 as i32)) as u16);
__init[34].id = (((5 as i32)) as u32);
__init[34].name = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[34].reg = ((1 as i32)).wrapping_neg();
__init[34].mask = (((1 as i32)) as u32);
__init[34].shift = (0 as u8);
__init[34].on_val = (((1 as i32)) as u32);
__init[34].off_val = (0 as u32);
__init[34].kcontrol_news = (((((&raw const (amic4_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[34].num_kcontrols = (((1 as u64)) as i32);
__init[34].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[34].event_flags = (((9 as i32)) as u16);
__init[35].id = (((5 as i32)) as u32);
__init[35].name = ((b"AMIC5_MIXER\0".as_ptr()) as *const u8);
__init[35].reg = ((1 as i32)).wrapping_neg();
__init[35].mask = (((1 as i32)) as u32);
__init[35].shift = (0 as u8);
__init[35].on_val = (((1 as i32)) as u32);
__init[35].off_val = (0 as u32);
__init[35].kcontrol_news = (((((&raw const (amic5_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[35].num_kcontrols = (((1 as u64)) as i32);
__init[35].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[35].event_flags = (((9 as i32)) as u16);
__init[36].id = (((5 as i32)) as u32);
__init[36].name = ((b"VA_AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[36].reg = ((1 as i32)).wrapping_neg();
__init[36].mask = (((1 as i32)) as u32);
__init[36].shift = (0 as u8);
__init[36].on_val = (((1 as i32)) as u32);
__init[36].off_val = (0 as u32);
__init[36].kcontrol_news = (((((&raw const (va_amic1_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[36].num_kcontrols = (((1 as u64)) as i32);
__init[36].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[36].event_flags = (((9 as i32)) as u16);
__init[37].id = (((5 as i32)) as u32);
__init[37].name = ((b"VA_AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[37].reg = ((1 as i32)).wrapping_neg();
__init[37].mask = (((1 as i32)) as u32);
__init[37].shift = (0 as u8);
__init[37].on_val = (((1 as i32)) as u32);
__init[37].off_val = (0 as u32);
__init[37].kcontrol_news = (((((&raw const (va_amic2_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[37].num_kcontrols = (((1 as u64)) as i32);
__init[37].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[37].event_flags = (((9 as i32)) as u16);
__init[38].id = (((5 as i32)) as u32);
__init[38].name = ((b"VA_AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[38].reg = ((1 as i32)).wrapping_neg();
__init[38].mask = (((1 as i32)) as u32);
__init[38].shift = (0 as u8);
__init[38].on_val = (((1 as i32)) as u32);
__init[38].off_val = (0 as u32);
__init[38].kcontrol_news = (((((&raw const (va_amic3_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[38].num_kcontrols = (((1 as u64)) as i32);
__init[38].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[38].event_flags = (((9 as i32)) as u16);
__init[39].id = (((5 as i32)) as u32);
__init[39].name = ((b"VA_AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[39].reg = ((1 as i32)).wrapping_neg();
__init[39].mask = (((1 as i32)) as u32);
__init[39].shift = (0 as u8);
__init[39].on_val = (((1 as i32)) as u32);
__init[39].off_val = (0 as u32);
__init[39].kcontrol_news = (((((&raw const (va_amic4_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[39].num_kcontrols = (((1 as u64)) as i32);
__init[39].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[39].event_flags = (((9 as i32)) as u16);
__init[40].id = (((5 as i32)) as u32);
__init[40].name = ((b"VA_AMIC5_MIXER\0".as_ptr()) as *const u8);
__init[40].reg = ((1 as i32)).wrapping_neg();
__init[40].mask = (((1 as i32)) as u32);
__init[40].shift = (0 as u8);
__init[40].on_val = (((1 as i32)) as u32);
__init[40].off_val = (0 as u32);
__init[40].kcontrol_news = (((((&raw const (va_amic5_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[40].num_kcontrols = (((1 as u64)) as i32);
__init[40].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[40].event_flags = (((9 as i32)) as u16);
__init[41].id = (((2 as i32)) as u32);
__init[41].name = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[41].reg = ((1 as i32)).wrapping_neg();
__init[41].mask = (((1 as i32)) as u32);
__init[41].shift = (0 as u8);
__init[41].on_val = (((1 as i32)) as u32);
__init[41].off_val = (0 as u32);
__init[41].kcontrol_news = (((((&raw const (tx_adc1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[41].num_kcontrols = (1 as i32);
__init[42].id = (((2 as i32)) as u32);
__init[42].name = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[42].reg = ((1 as i32)).wrapping_neg();
__init[42].mask = (((1 as i32)) as u32);
__init[42].shift = (0 as u8);
__init[42].on_val = (((1 as i32)) as u32);
__init[42].off_val = (0 as u32);
__init[42].kcontrol_news = (((((&raw const (tx_adc2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[42].num_kcontrols = (1 as i32);
__init[43].id = (((2 as i32)) as u32);
__init[43].name = ((b"ADC3 MUX\0".as_ptr()) as *const u8);
__init[43].reg = ((1 as i32)).wrapping_neg();
__init[43].mask = (((1 as i32)) as u32);
__init[43].shift = (0 as u8);
__init[43].on_val = (((1 as i32)) as u32);
__init[43].off_val = (0 as u32);
__init[43].kcontrol_news = (((((&raw const (tx_adc3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[43].num_kcontrols = (1 as i32);
__init[44].id = (((2 as i32)) as u32);
__init[44].name = ((b"ADC4 MUX\0".as_ptr()) as *const u8);
__init[44].reg = ((1 as i32)).wrapping_neg();
__init[44].mask = (((1 as i32)) as u32);
__init[44].shift = (0 as u8);
__init[44].on_val = (((1 as i32)) as u32);
__init[44].off_val = (0 as u32);
__init[44].kcontrol_news = (((((&raw const (tx_adc4_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[44].num_kcontrols = (1 as i32);
__init[45].id = (((5 as i32)) as u32);
__init[45].name = ((b"ADC1_MIXER\0".as_ptr()) as *const u8);
__init[45].reg = ((1 as i32)).wrapping_neg();
__init[45].mask = (((1 as i32)) as u32);
__init[45].shift = (0 as u8);
__init[45].on_val = (((1 as i32)) as u32);
__init[45].off_val = (0 as u32);
__init[45].kcontrol_news = (((((&raw const (adc1_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[45].num_kcontrols = (((1 as u64)) as i32);
__init[45].event = Some(wcd939x_tx_swr_ctrl);
__init[45].event_flags = (((9 as i32)) as u16);
__init[46].id = (((5 as i32)) as u32);
__init[46].name = ((b"ADC2_MIXER\0".as_ptr()) as *const u8);
__init[46].reg = ((1 as i32)).wrapping_neg();
__init[46].mask = (((1 as i32)) as u32);
__init[46].shift = (((1 as i32)) as u8);
__init[46].on_val = (((1 as i32)) as u32);
__init[46].off_val = (0 as u32);
__init[46].kcontrol_news = (((((&raw const (adc2_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[46].num_kcontrols = (((1 as u64)) as i32);
__init[46].event = Some(wcd939x_tx_swr_ctrl);
__init[46].event_flags = (((9 as i32)) as u16);
__init[47].id = (((5 as i32)) as u32);
__init[47].name = ((b"ADC3_MIXER\0".as_ptr()) as *const u8);
__init[47].reg = ((1 as i32)).wrapping_neg();
__init[47].mask = (((1 as i32)) as u32);
__init[47].shift = (((2 as i32)) as u8);
__init[47].on_val = (((1 as i32)) as u32);
__init[47].off_val = (0 as u32);
__init[47].kcontrol_news = (((((&raw const (adc3_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[47].num_kcontrols = (((1 as u64)) as i32);
__init[47].event = Some(wcd939x_tx_swr_ctrl);
__init[47].event_flags = (((9 as i32)) as u16);
__init[48].id = (((5 as i32)) as u32);
__init[48].name = ((b"ADC4_MIXER\0".as_ptr()) as *const u8);
__init[48].reg = ((1 as i32)).wrapping_neg();
__init[48].mask = (((1 as i32)) as u32);
__init[48].shift = (((3 as i32)) as u8);
__init[48].on_val = (((1 as i32)) as u32);
__init[48].off_val = (0 as u32);
__init[48].kcontrol_news = (((((&raw const (adc4_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[48].num_kcontrols = (((1 as u64)) as i32);
__init[48].event = Some(wcd939x_tx_swr_ctrl);
__init[48].event_flags = (((9 as i32)) as u16);
__init[49].id = (((5 as i32)) as u32);
__init[49].name = ((b"DMIC1_MIXER\0".as_ptr()) as *const u8);
__init[49].reg = ((1 as i32)).wrapping_neg();
__init[49].mask = (((1 as i32)) as u32);
__init[49].shift = (0 as u8);
__init[49].on_val = (((1 as i32)) as u32);
__init[49].off_val = (0 as u32);
__init[49].kcontrol_news = (((((&raw const (dmic1_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[49].num_kcontrols = (((1 as u64)) as i32);
__init[49].event = Some(wcd939x_tx_swr_ctrl);
__init[49].event_flags = (((9 as i32)) as u16);
__init[50].id = (((5 as i32)) as u32);
__init[50].name = ((b"DMIC2_MIXER\0".as_ptr()) as *const u8);
__init[50].reg = ((1 as i32)).wrapping_neg();
__init[50].mask = (((1 as i32)) as u32);
__init[50].shift = (((1 as i32)) as u8);
__init[50].on_val = (((1 as i32)) as u32);
__init[50].off_val = (0 as u32);
__init[50].kcontrol_news = (((((&raw const (dmic2_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[50].num_kcontrols = (((1 as u64)) as i32);
__init[50].event = Some(wcd939x_tx_swr_ctrl);
__init[50].event_flags = (((9 as i32)) as u16);
__init[51].id = (((5 as i32)) as u32);
__init[51].name = ((b"DMIC3_MIXER\0".as_ptr()) as *const u8);
__init[51].reg = ((1 as i32)).wrapping_neg();
__init[51].mask = (((1 as i32)) as u32);
__init[51].shift = (((2 as i32)) as u8);
__init[51].on_val = (((1 as i32)) as u32);
__init[51].off_val = (0 as u32);
__init[51].kcontrol_news = (((((&raw const (dmic3_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[51].num_kcontrols = (((1 as u64)) as i32);
__init[51].event = Some(wcd939x_tx_swr_ctrl);
__init[51].event_flags = (((9 as i32)) as u16);
__init[52].id = (((5 as i32)) as u32);
__init[52].name = ((b"DMIC4_MIXER\0".as_ptr()) as *const u8);
__init[52].reg = ((1 as i32)).wrapping_neg();
__init[52].mask = (((1 as i32)) as u32);
__init[52].shift = (((3 as i32)) as u8);
__init[52].on_val = (((1 as i32)) as u32);
__init[52].off_val = (0 as u32);
__init[52].kcontrol_news = (((((&raw const (dmic4_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[52].num_kcontrols = (((1 as u64)) as i32);
__init[52].event = Some(wcd939x_tx_swr_ctrl);
__init[52].event_flags = (((9 as i32)) as u16);
__init[53].id = (((5 as i32)) as u32);
__init[53].name = ((b"DMIC5_MIXER\0".as_ptr()) as *const u8);
__init[53].reg = ((1 as i32)).wrapping_neg();
__init[53].mask = (((1 as i32)) as u32);
__init[53].shift = (((4 as i32)) as u8);
__init[53].on_val = (((1 as i32)) as u32);
__init[53].off_val = (0 as u32);
__init[53].kcontrol_news = (((((&raw const (dmic5_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[53].num_kcontrols = (((1 as u64)) as i32);
__init[53].event = Some(wcd939x_tx_swr_ctrl);
__init[53].event_flags = (((9 as i32)) as u16);
__init[54].id = (((5 as i32)) as u32);
__init[54].name = ((b"DMIC6_MIXER\0".as_ptr()) as *const u8);
__init[54].reg = ((1 as i32)).wrapping_neg();
__init[54].mask = (((1 as i32)) as u32);
__init[54].shift = (((5 as i32)) as u8);
__init[54].on_val = (((1 as i32)) as u32);
__init[54].off_val = (0 as u32);
__init[54].kcontrol_news = (((((&raw const (dmic6_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[54].num_kcontrols = (((1 as u64)) as i32);
__init[54].event = Some(wcd939x_tx_swr_ctrl);
__init[54].event_flags = (((9 as i32)) as u16);
__init[55].id = (((5 as i32)) as u32);
__init[55].name = ((b"DMIC7_MIXER\0".as_ptr()) as *const u8);
__init[55].reg = ((1 as i32)).wrapping_neg();
__init[55].mask = (((1 as i32)) as u32);
__init[55].shift = (((6 as i32)) as u8);
__init[55].on_val = (((1 as i32)) as u32);
__init[55].off_val = (0 as u32);
__init[55].kcontrol_news = (((((&raw const (dmic7_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[55].num_kcontrols = (((1 as u64)) as i32);
__init[55].event = Some(wcd939x_tx_swr_ctrl);
__init[55].event_flags = (((9 as i32)) as u16);
__init[56].id = (((5 as i32)) as u32);
__init[56].name = ((b"DMIC8_MIXER\0".as_ptr()) as *const u8);
__init[56].reg = ((1 as i32)).wrapping_neg();
__init[56].mask = (((1 as i32)) as u32);
__init[56].shift = (((7 as i32)) as u8);
__init[56].on_val = (((1 as i32)) as u32);
__init[56].off_val = (0 as u32);
__init[56].kcontrol_news = (((((&raw const (dmic8_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[56].num_kcontrols = (((1 as u64)) as i32);
__init[56].event = Some(wcd939x_tx_swr_ctrl);
__init[56].event_flags = (((9 as i32)) as u16);
__init[57].id = (((20 as i32)) as u32);
__init[57].name = ((b"MIC BIAS1\0".as_ptr()) as *const u8);
__init[57].reg = ((1 as i32)).wrapping_neg();
__init[57].mask = (((1 as i32)) as u32);
__init[57].shift = (0 as u8);
__init[57].on_val = (((1 as i32)) as u32);
__init[57].off_val = (0 as u32);
__init[57].event = Some(wcd939x_codec_enable_micbias);
__init[57].event_flags = (((11 as i32)) as u16);
__init[58].id = (((20 as i32)) as u32);
__init[58].name = ((b"MIC BIAS2\0".as_ptr()) as *const u8);
__init[58].reg = ((1 as i32)).wrapping_neg();
__init[58].mask = (((1 as i32)) as u32);
__init[58].shift = (0 as u8);
__init[58].on_val = (((1 as i32)) as u32);
__init[58].off_val = (0 as u32);
__init[58].event = Some(wcd939x_codec_enable_micbias);
__init[58].event_flags = (((11 as i32)) as u16);
__init[59].id = (((20 as i32)) as u32);
__init[59].name = ((b"MIC BIAS3\0".as_ptr()) as *const u8);
__init[59].reg = ((1 as i32)).wrapping_neg();
__init[59].mask = (((1 as i32)) as u32);
__init[59].shift = (0 as u8);
__init[59].on_val = (((1 as i32)) as u32);
__init[59].off_val = (0 as u32);
__init[59].event = Some(wcd939x_codec_enable_micbias);
__init[59].event_flags = (((11 as i32)) as u16);
__init[60].id = (((20 as i32)) as u32);
__init[60].name = ((b"MIC BIAS4\0".as_ptr()) as *const u8);
__init[60].reg = ((1 as i32)).wrapping_neg();
__init[60].mask = (((1 as i32)) as u32);
__init[60].shift = (0 as u8);
__init[60].on_val = (((1 as i32)) as u32);
__init[60].off_val = (0 as u32);
__init[60].event = Some(wcd939x_codec_enable_micbias);
__init[60].event_flags = (((11 as i32)) as u16);
__init[61].id = (((20 as i32)) as u32);
__init[61].name = ((b"MIC BIAS1 Standalone\0".as_ptr()) as *const u8);
__init[61].reg = ((1 as i32)).wrapping_neg();
__init[61].mask = (((1 as i32)) as u32);
__init[61].shift = (0 as u8);
__init[61].on_val = (((1 as i32)) as u32);
__init[61].off_val = (0 as u32);
__init[61].event = Some(wcd939x_codec_force_enable_micbias);
__init[61].event_flags = (((9 as i32)) as u16);
__init[62].id = (((20 as i32)) as u32);
__init[62].name = ((b"MIC BIAS2 Standalone\0".as_ptr()) as *const u8);
__init[62].reg = ((1 as i32)).wrapping_neg();
__init[62].mask = (((1 as i32)) as u32);
__init[62].shift = (0 as u8);
__init[62].on_val = (((1 as i32)) as u32);
__init[62].off_val = (0 as u32);
__init[62].event = Some(wcd939x_codec_force_enable_micbias);
__init[62].event_flags = (((9 as i32)) as u16);
__init[63].id = (((20 as i32)) as u32);
__init[63].name = ((b"MIC BIAS3 Standalone\0".as_ptr()) as *const u8);
__init[63].reg = ((1 as i32)).wrapping_neg();
__init[63].mask = (((1 as i32)) as u32);
__init[63].shift = (0 as u8);
__init[63].on_val = (((1 as i32)) as u32);
__init[63].off_val = (0 as u32);
__init[63].event = Some(wcd939x_codec_force_enable_micbias);
__init[63].event_flags = (((9 as i32)) as u16);
__init[64].id = (((20 as i32)) as u32);
__init[64].name = ((b"MIC BIAS4 Standalone\0".as_ptr()) as *const u8);
__init[64].reg = ((1 as i32)).wrapping_neg();
__init[64].mask = (((1 as i32)) as u32);
__init[64].shift = (0 as u8);
__init[64].on_val = (((1 as i32)) as u32);
__init[64].off_val = (0 as u32);
__init[64].event = Some(wcd939x_codec_force_enable_micbias);
__init[64].event_flags = (((9 as i32)) as u16);
__init[65].id = (((20 as i32)) as u32);
__init[65].name = ((b"VDD_BUCK\0".as_ptr()) as *const u8);
__init[65].reg = ((1 as i32)).wrapping_neg();
__init[65].mask = (((1 as i32)) as u32);
__init[65].shift = (0 as u8);
__init[65].on_val = (((1 as i32)) as u32);
__init[65].off_val = (0 as u32);
__init[65].event = Some(wcd939x_codec_enable_vdd_buck);
__init[65].event_flags = (((9 as i32)) as u16);
__init[66].id = (((20 as i32)) as u32);
__init[66].name = ((b"CLS_H_PORT\0".as_ptr()) as *const u8);
__init[66].reg = ((1 as i32)).wrapping_neg();
__init[66].mask = (((1 as i32)) as u32);
__init[66].shift = (0 as u8);
__init[66].on_val = (((1 as i32)) as u32);
__init[66].off_val = (0 as u32);
__init[66].event = Some(wcd939x_enable_clsh);
__init[66].event_flags = (((9 as i32)) as u16);
__init[66].subseq = (1 as i32);
__init[67].id = (((20 as i32)) as u32);
__init[67].name = ((b"CLS_H_DUMMY\0".as_ptr()) as *const u8);
__init[67].reg = ((1 as i32)).wrapping_neg();
__init[67].mask = (((1 as i32)) as u32);
__init[67].shift = (0 as u8);
__init[67].on_val = (((1 as i32)) as u32);
__init[67].off_val = (0 as u32);
__init[67].event = Some(wcd939x_clsh_dummy);
__init[67].event_flags = (((8 as i32)) as u16);
__init[67].subseq = (1 as i32);
__init[68].id = (((7 as i32)) as u32);
__init[68].name = ((b"EAR PGA\0".as_ptr()) as *const u8);
__init[68].reg = (12298 as i32);
__init[68].mask = (((1 as i32)) as u32);
__init[68].shift = (((7 as i32)) as u8);
__init[68].on_val = (((1 as i32)) as u32);
__init[68].off_val = (0 as u32);
__init[68].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[68].num_kcontrols = (0 as i32);
__init[68].event = Some(wcd939x_codec_enable_ear_pa);
__init[68].event_flags = (((15 as i32)) as u16);
__init[69].id = (((7 as i32)) as u32);
__init[69].name = ((b"HPHL PGA\0".as_ptr()) as *const u8);
__init[69].reg = (12297 as i32);
__init[69].mask = (((1 as i32)) as u32);
__init[69].shift = (((7 as i32)) as u8);
__init[69].on_val = (((1 as i32)) as u32);
__init[69].off_val = (0 as u32);
__init[69].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[69].num_kcontrols = (0 as i32);
__init[69].event = Some(wcd939x_codec_enable_hphl_pa);
__init[69].event_flags = (((15 as i32)) as u16);
__init[70].id = (((7 as i32)) as u32);
__init[70].name = ((b"HPHR PGA\0".as_ptr()) as *const u8);
__init[70].reg = (12297 as i32);
__init[70].mask = (((1 as i32)) as u32);
__init[70].shift = (((6 as i32)) as u8);
__init[70].on_val = (((1 as i32)) as u32);
__init[70].off_val = (0 as u32);
__init[70].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[70].num_kcontrols = (0 as i32);
__init[70].event = Some(wcd939x_codec_enable_hphr_pa);
__init[70].event_flags = (((15 as i32)) as u16);
__init[71].id = (((10 as i32)) as u32);
__init[71].name = ((b"RDAC1\0".as_ptr()) as *const u8);
__init[71].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[71].reg = ((1 as i32)).wrapping_neg();
__init[71].mask = (((1 as i32)) as u32);
__init[71].shift = (0 as u8);
__init[71].on_val = (((1 as i32)) as u32);
__init[71].off_val = (0 as u32);
__init[71].event = Some(wcd939x_codec_hphl_dac_event);
__init[71].event_flags = (((15 as i32)) as u16);
__init[72].id = (((10 as i32)) as u32);
__init[72].name = ((b"RDAC2\0".as_ptr()) as *const u8);
__init[72].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[72].reg = ((1 as i32)).wrapping_neg();
__init[72].mask = (((1 as i32)) as u32);
__init[72].shift = (0 as u8);
__init[72].on_val = (((1 as i32)) as u32);
__init[72].off_val = (0 as u32);
__init[72].event = Some(wcd939x_codec_hphr_dac_event);
__init[72].event_flags = (((15 as i32)) as u16);
__init[73].id = (((10 as i32)) as u32);
__init[73].name = ((b"RDAC3\0".as_ptr()) as *const u8);
__init[73].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[73].reg = ((1 as i32)).wrapping_neg();
__init[73].mask = (((1 as i32)) as u32);
__init[73].shift = (0 as u8);
__init[73].on_val = (((1 as i32)) as u32);
__init[73].off_val = (0 as u32);
__init[73].event = Some(wcd939x_codec_ear_dac_event);
__init[73].event_flags = (((15 as i32)) as u16);
__init[74].id = (((2 as i32)) as u32);
__init[74].name = ((b"RDAC3_MUX\0".as_ptr()) as *const u8);
__init[74].reg = ((1 as i32)).wrapping_neg();
__init[74].mask = (((1 as i32)) as u32);
__init[74].shift = (0 as u8);
__init[74].on_val = (((1 as i32)) as u32);
__init[74].off_val = (0 as u32);
__init[74].kcontrol_news = (((((&raw const (rx_rdac3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[74].num_kcontrols = (1 as i32);
__init[75].id = (((2 as i32)) as u32);
__init[75].name = ((b"RX1 MUX\0".as_ptr()) as *const u8);
__init[75].reg = ((1 as i32)).wrapping_neg();
__init[75].mask = (((1 as i32)) as u32);
__init[75].shift = (0 as u8);
__init[75].on_val = (((1 as i32)) as u32);
__init[75].off_val = (0 as u32);
__init[75].kcontrol_news = (((((&raw const (rx1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[75].num_kcontrols = (1 as i32);
__init[75].event = Some(wcd939x_rx_mux);
__init[75].event_flags = (((11 as i32)) as u16);
__init[76].id = (((2 as i32)) as u32);
__init[76].name = ((b"RX2 MUX\0".as_ptr()) as *const u8);
__init[76].reg = ((1 as i32)).wrapping_neg();
__init[76].mask = (((1 as i32)) as u32);
__init[76].shift = (((1 as i32)) as u8);
__init[76].on_val = (((1 as i32)) as u32);
__init[76].off_val = (0 as u32);
__init[76].kcontrol_news = (((((&raw const (rx2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[76].num_kcontrols = (1 as i32);
__init[76].event = Some(wcd939x_rx_mux);
__init[76].event_flags = (((11 as i32)) as u16);
__init[77].id = (((2 as i32)) as u32);
__init[77].name = ((b"RX3 MUX\0".as_ptr()) as *const u8);
__init[77].reg = ((1 as i32)).wrapping_neg();
__init[77].mask = (((1 as i32)) as u32);
__init[77].shift = (((2 as i32)) as u8);
__init[77].on_val = (((1 as i32)) as u32);
__init[77].off_val = (0 as u32);
__init[77].kcontrol_news = (((((&raw const (rx3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[77].num_kcontrols = (1 as i32);
__init[77].event = Some(wcd939x_rx3_mux);
__init[77].event_flags = (((9 as i32)) as u16);
__init[78].id = (((5 as i32)) as u32);
__init[78].name = ((b"RX1\0".as_ptr()) as *const u8);
__init[78].reg = ((1 as i32)).wrapping_neg();
__init[78].mask = (((1 as i32)) as u32);
__init[78].shift = (0 as u8);
__init[78].on_val = (((1 as i32)) as u32);
__init[78].off_val = (0 as u32);
__init[78].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[78].num_kcontrols = (0 as i32);
__init[78].event = Some(wcd939x_enable_rx1);
__init[78].event_flags = (((9 as i32)) as u16);
__init[79].id = (((5 as i32)) as u32);
__init[79].name = ((b"RX2\0".as_ptr()) as *const u8);
__init[79].reg = ((1 as i32)).wrapping_neg();
__init[79].mask = (((1 as i32)) as u32);
__init[79].shift = (0 as u8);
__init[79].on_val = (((1 as i32)) as u32);
__init[79].off_val = (0 as u32);
__init[79].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[79].num_kcontrols = (0 as i32);
__init[79].event = Some(wcd939x_enable_rx2);
__init[79].event_flags = (((9 as i32)) as u16);
__init[80].id = (((5 as i32)) as u32);
__init[80].name = ((b"RX3\0".as_ptr()) as *const u8);
__init[80].reg = ((1 as i32)).wrapping_neg();
__init[80].mask = (((1 as i32)) as u32);
__init[80].shift = (0 as u8);
__init[80].on_val = (((1 as i32)) as u32);
__init[80].off_val = (0 as u32);
__init[80].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[80].num_kcontrols = (0 as i32);
__init[80].event = Some(wcd939x_enable_rx3);
__init[80].event_flags = (((9 as i32)) as u16);
__init[81].id = (((5 as i32)) as u32);
__init[81].name = ((b"EAR_RDAC\0".as_ptr()) as *const u8);
__init[81].reg = ((1 as i32)).wrapping_neg();
__init[81].mask = (((1 as i32)) as u32);
__init[81].shift = (0 as u8);
__init[81].on_val = (((1 as i32)) as u32);
__init[81].off_val = (0 as u32);
__init[81].kcontrol_news = (((((&raw const (ear_rdac_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[81].num_kcontrols = (((1 as u64)) as i32);
__init[82].id = (((5 as i32)) as u32);
__init[82].name = ((b"HPHL_RDAC\0".as_ptr()) as *const u8);
__init[82].reg = ((1 as i32)).wrapping_neg();
__init[82].mask = (((1 as i32)) as u32);
__init[82].shift = (0 as u8);
__init[82].on_val = (((1 as i32)) as u32);
__init[82].off_val = (0 as u32);
__init[82].kcontrol_news = (((((&raw const (hphl_rdac_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[82].num_kcontrols = (((1 as u64)) as i32);
__init[83].id = (((5 as i32)) as u32);
__init[83].name = ((b"HPHR_RDAC\0".as_ptr()) as *const u8);
__init[83].reg = ((1 as i32)).wrapping_neg();
__init[83].mask = (((1 as i32)) as u32);
__init[83].shift = (0 as u8);
__init[83].on_val = (((1 as i32)) as u32);
__init[83].off_val = (0 as u32);
__init[83].kcontrol_news = (((((&raw const (hphr_rdac_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[83].num_kcontrols = (((1 as u64)) as i32);
__init[84].id = (((1 as i32)) as u32);
__init[84].name = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[84].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[84].num_kcontrols = (0 as i32);
__init[84].reg = ((1 as i32)).wrapping_neg();
__init[85].id = (((1 as i32)) as u32);
__init[85].name = ((b"EAR\0".as_ptr()) as *const u8);
__init[85].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[85].num_kcontrols = (0 as i32);
__init[85].reg = ((1 as i32)).wrapping_neg();
__init[86].id = (((1 as i32)) as u32);
__init[86].name = ((b"HPHL\0".as_ptr()) as *const u8);
__init[86].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[86].num_kcontrols = (0 as i32);
__init[86].reg = ((1 as i32)).wrapping_neg();
__init[87].id = (((1 as i32)) as u32);
__init[87].name = ((b"HPHR\0".as_ptr()) as *const u8);
__init[87].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[87].num_kcontrols = (0 as i32);
__init[87].reg = ((1 as i32)).wrapping_neg();
__init[88].id = (((20 as i32)) as u32);
__init[88].name = ((b"VA MIC BIAS1\0".as_ptr()) as *const u8);
__init[88].reg = ((1 as i32)).wrapping_neg();
__init[88].mask = (((1 as i32)) as u32);
__init[88].shift = (0 as u8);
__init[88].on_val = (((1 as i32)) as u32);
__init[88].off_val = (0 as u32);
__init[88].event = Some(wcd939x_codec_enable_micbias_pullup);
__init[88].event_flags = (((11 as i32)) as u16);
__init[89].id = (((20 as i32)) as u32);
__init[89].name = ((b"VA MIC BIAS2\0".as_ptr()) as *const u8);
__init[89].reg = ((1 as i32)).wrapping_neg();
__init[89].mask = (((1 as i32)) as u32);
__init[89].shift = (0 as u8);
__init[89].on_val = (((1 as i32)) as u32);
__init[89].off_val = (0 as u32);
__init[89].event = Some(wcd939x_codec_enable_micbias_pullup);
__init[89].event_flags = (((11 as i32)) as u16);
__init[90].id = (((20 as i32)) as u32);
__init[90].name = ((b"VA MIC BIAS3\0".as_ptr()) as *const u8);
__init[90].reg = ((1 as i32)).wrapping_neg();
__init[90].mask = (((1 as i32)) as u32);
__init[90].shift = (0 as u8);
__init[90].on_val = (((1 as i32)) as u32);
__init[90].off_val = (0 as u32);
__init[90].event = Some(wcd939x_codec_enable_micbias_pullup);
__init[90].event_flags = (((11 as i32)) as u16);
__init[91].id = (((20 as i32)) as u32);
__init[91].name = ((b"VA MIC BIAS4\0".as_ptr()) as *const u8);
__init[91].reg = ((1 as i32)).wrapping_neg();
__init[91].mask = (((1 as i32)) as u32);
__init[91].shift = (0 as u8);
__init[91].on_val = (((1 as i32)) as u32);
__init[91].off_val = (0 as u32);
__init[91].event = Some(wcd939x_codec_enable_micbias_pullup);
__init[91].event_flags = (((11 as i32)) as u16);
__init } };
    pub static wcd939x_audio_map: [snd_soc_dapm_route; 98] = unsafe { { let mut __init: [snd_soc_dapm_route; 98] = core::mem::zeroed();
__init[0].sink = ((b"WCD_TX_DUMMY\0".as_ptr()) as *const u8);
__init[0].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[0].source = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[1].sink = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[1].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[1].source = ((b"ADC1_MIXER\0".as_ptr()) as *const u8);
__init[2].sink = ((b"ADC1_MIXER\0".as_ptr()) as *const u8);
__init[2].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[2].source = ((b"ADC1 REQ\0".as_ptr()) as *const u8);
__init[3].sink = ((b"ADC1 REQ\0".as_ptr()) as *const u8);
__init[3].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[3].source = ((b"ADC1\0".as_ptr()) as *const u8);
__init[4].sink = ((b"ADC1\0".as_ptr()) as *const u8);
__init[4].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[4].source = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[5].sink = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[5].control = ((b"CH1_AMIC1\0".as_ptr()) as *const u8);
__init[5].source = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[6].sink = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[6].control = ((b"CH1_AMIC2\0".as_ptr()) as *const u8);
__init[6].source = ((b"AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[7].sink = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[7].control = ((b"CH1_AMIC3\0".as_ptr()) as *const u8);
__init[7].source = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[8].sink = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[8].control = ((b"CH1_AMIC4\0".as_ptr()) as *const u8);
__init[8].source = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[9].sink = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[9].control = ((b"CH1_AMIC5\0".as_ptr()) as *const u8);
__init[9].source = ((b"AMIC5_MIXER\0".as_ptr()) as *const u8);
__init[10].sink = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[10].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[10].source = ((b"AMIC1\0".as_ptr()) as *const u8);
__init[11].sink = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[11].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[11].source = ((b"VA_AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[12].sink = ((b"VA_AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[12].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[12].source = ((b"VA AMIC1\0".as_ptr()) as *const u8);
__init[13].sink = ((b"AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[13].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[13].source = ((b"AMIC2\0".as_ptr()) as *const u8);
__init[14].sink = ((b"AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[14].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[14].source = ((b"VA_AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[15].sink = ((b"VA_AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[15].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[15].source = ((b"VA AMIC2\0".as_ptr()) as *const u8);
__init[16].sink = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[16].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[16].source = ((b"AMIC3\0".as_ptr()) as *const u8);
__init[17].sink = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[17].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[17].source = ((b"VA_AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[18].sink = ((b"VA_AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[18].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[18].source = ((b"VA AMIC3\0".as_ptr()) as *const u8);
__init[19].sink = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[19].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[19].source = ((b"AMIC4\0".as_ptr()) as *const u8);
__init[20].sink = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[20].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[20].source = ((b"VA_AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[21].sink = ((b"VA_AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[21].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[21].source = ((b"VA AMIC4\0".as_ptr()) as *const u8);
__init[22].sink = ((b"AMIC5_MIXER\0".as_ptr()) as *const u8);
__init[22].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[22].source = ((b"AMIC5\0".as_ptr()) as *const u8);
__init[23].sink = ((b"AMIC5_MIXER\0".as_ptr()) as *const u8);
__init[23].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[23].source = ((b"VA_AMIC5_MIXER\0".as_ptr()) as *const u8);
__init[24].sink = ((b"VA_AMIC5_MIXER\0".as_ptr()) as *const u8);
__init[24].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[24].source = ((b"VA AMIC5\0".as_ptr()) as *const u8);
__init[25].sink = ((b"WCD_TX_DUMMY\0".as_ptr()) as *const u8);
__init[25].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[25].source = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[26].sink = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[26].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[26].source = ((b"ADC2_MIXER\0".as_ptr()) as *const u8);
__init[27].sink = ((b"ADC2_MIXER\0".as_ptr()) as *const u8);
__init[27].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[27].source = ((b"ADC2 REQ\0".as_ptr()) as *const u8);
__init[28].sink = ((b"ADC2 REQ\0".as_ptr()) as *const u8);
__init[28].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[28].source = ((b"ADC2\0".as_ptr()) as *const u8);
__init[29].sink = ((b"ADC2\0".as_ptr()) as *const u8);
__init[29].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[29].source = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[30].sink = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[30].control = ((b"CH2_AMIC1\0".as_ptr()) as *const u8);
__init[30].source = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[31].sink = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[31].control = ((b"CH2_AMIC2\0".as_ptr()) as *const u8);
__init[31].source = ((b"AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[32].sink = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[32].control = ((b"CH2_AMIC3\0".as_ptr()) as *const u8);
__init[32].source = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[33].sink = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[33].control = ((b"CH2_AMIC4\0".as_ptr()) as *const u8);
__init[33].source = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[34].sink = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[34].control = ((b"CH2_AMIC5\0".as_ptr()) as *const u8);
__init[34].source = ((b"AMIC5_MIXER\0".as_ptr()) as *const u8);
__init[35].sink = ((b"WCD_TX_DUMMY\0".as_ptr()) as *const u8);
__init[35].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[35].source = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[36].sink = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[36].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[36].source = ((b"ADC3_MIXER\0".as_ptr()) as *const u8);
__init[37].sink = ((b"ADC3_MIXER\0".as_ptr()) as *const u8);
__init[37].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[37].source = ((b"ADC3 REQ\0".as_ptr()) as *const u8);
__init[38].sink = ((b"ADC3 REQ\0".as_ptr()) as *const u8);
__init[38].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[38].source = ((b"ADC3\0".as_ptr()) as *const u8);
__init[39].sink = ((b"ADC3\0".as_ptr()) as *const u8);
__init[39].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[39].source = ((b"ADC3 MUX\0".as_ptr()) as *const u8);
__init[40].sink = ((b"ADC3 MUX\0".as_ptr()) as *const u8);
__init[40].control = ((b"CH3_AMIC1\0".as_ptr()) as *const u8);
__init[40].source = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[41].sink = ((b"ADC3 MUX\0".as_ptr()) as *const u8);
__init[41].control = ((b"CH3_AMIC3\0".as_ptr()) as *const u8);
__init[41].source = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[42].sink = ((b"ADC3 MUX\0".as_ptr()) as *const u8);
__init[42].control = ((b"CH3_AMIC4\0".as_ptr()) as *const u8);
__init[42].source = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[43].sink = ((b"ADC3 MUX\0".as_ptr()) as *const u8);
__init[43].control = ((b"CH3_AMIC5\0".as_ptr()) as *const u8);
__init[43].source = ((b"AMIC5_MIXER\0".as_ptr()) as *const u8);
__init[44].sink = ((b"WCD_TX_DUMMY\0".as_ptr()) as *const u8);
__init[44].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[44].source = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[45].sink = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[45].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[45].source = ((b"ADC4_MIXER\0".as_ptr()) as *const u8);
__init[46].sink = ((b"ADC4_MIXER\0".as_ptr()) as *const u8);
__init[46].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[46].source = ((b"ADC4 REQ\0".as_ptr()) as *const u8);
__init[47].sink = ((b"ADC4 REQ\0".as_ptr()) as *const u8);
__init[47].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[47].source = ((b"ADC4\0".as_ptr()) as *const u8);
__init[48].sink = ((b"ADC4\0".as_ptr()) as *const u8);
__init[48].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[48].source = ((b"ADC4 MUX\0".as_ptr()) as *const u8);
__init[49].sink = ((b"ADC4 MUX\0".as_ptr()) as *const u8);
__init[49].control = ((b"CH4_AMIC1\0".as_ptr()) as *const u8);
__init[49].source = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[50].sink = ((b"ADC4 MUX\0".as_ptr()) as *const u8);
__init[50].control = ((b"CH4_AMIC3\0".as_ptr()) as *const u8);
__init[50].source = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[51].sink = ((b"ADC4 MUX\0".as_ptr()) as *const u8);
__init[51].control = ((b"CH4_AMIC4\0".as_ptr()) as *const u8);
__init[51].source = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[52].sink = ((b"ADC4 MUX\0".as_ptr()) as *const u8);
__init[52].control = ((b"CH4_AMIC5\0".as_ptr()) as *const u8);
__init[52].source = ((b"AMIC5_MIXER\0".as_ptr()) as *const u8);
__init[53].sink = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[53].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[53].source = ((b"DMIC1_MIXER\0".as_ptr()) as *const u8);
__init[54].sink = ((b"DMIC1_MIXER\0".as_ptr()) as *const u8);
__init[54].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[54].source = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[55].sink = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[55].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[55].source = ((b"DMIC2_MIXER\0".as_ptr()) as *const u8);
__init[56].sink = ((b"DMIC2_MIXER\0".as_ptr()) as *const u8);
__init[56].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[56].source = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[57].sink = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[57].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[57].source = ((b"DMIC3_MIXER\0".as_ptr()) as *const u8);
__init[58].sink = ((b"DMIC3_MIXER\0".as_ptr()) as *const u8);
__init[58].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[58].source = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[59].sink = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[59].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[59].source = ((b"DMIC4_MIXER\0".as_ptr()) as *const u8);
__init[60].sink = ((b"DMIC4_MIXER\0".as_ptr()) as *const u8);
__init[60].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[60].source = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[61].sink = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[61].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[61].source = ((b"DMIC5_MIXER\0".as_ptr()) as *const u8);
__init[62].sink = ((b"DMIC5_MIXER\0".as_ptr()) as *const u8);
__init[62].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[62].source = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[63].sink = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[63].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[63].source = ((b"DMIC6_MIXER\0".as_ptr()) as *const u8);
__init[64].sink = ((b"DMIC6_MIXER\0".as_ptr()) as *const u8);
__init[64].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[64].source = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[65].sink = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[65].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[65].source = ((b"DMIC7_MIXER\0".as_ptr()) as *const u8);
__init[66].sink = ((b"DMIC7_MIXER\0".as_ptr()) as *const u8);
__init[66].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[66].source = ((b"DMIC7\0".as_ptr()) as *const u8);
__init[67].sink = ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8);
__init[67].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[67].source = ((b"DMIC8_MIXER\0".as_ptr()) as *const u8);
__init[68].sink = ((b"DMIC8_MIXER\0".as_ptr()) as *const u8);
__init[68].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[68].source = ((b"DMIC8\0".as_ptr()) as *const u8);
__init[69].sink = ((b"IN1_HPHL\0".as_ptr()) as *const u8);
__init[69].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[69].source = ((b"WCD_RX_DUMMY\0".as_ptr()) as *const u8);
__init[70].sink = ((b"IN1_HPHL\0".as_ptr()) as *const u8);
__init[70].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[70].source = ((b"VDD_BUCK\0".as_ptr()) as *const u8);
__init[71].sink = ((b"IN1_HPHL\0".as_ptr()) as *const u8);
__init[71].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[71].source = ((b"CLS_H_PORT\0".as_ptr()) as *const u8);
__init[72].sink = ((b"RX1 MUX\0".as_ptr()) as *const u8);
__init[72].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[72].source = ((b"IN1_HPHL\0".as_ptr()) as *const u8);
__init[73].sink = ((b"RX1\0".as_ptr()) as *const u8);
__init[73].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[73].source = ((b"RX1 MUX\0".as_ptr()) as *const u8);
__init[74].sink = ((b"RDAC1\0".as_ptr()) as *const u8);
__init[74].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[74].source = ((b"RX1\0".as_ptr()) as *const u8);
__init[75].sink = ((b"HPHL_RDAC\0".as_ptr()) as *const u8);
__init[75].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[75].source = ((b"RDAC1\0".as_ptr()) as *const u8);
__init[76].sink = ((b"HPHL PGA\0".as_ptr()) as *const u8);
__init[76].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[76].source = ((b"HPHL_RDAC\0".as_ptr()) as *const u8);
__init[77].sink = ((b"HPHL\0".as_ptr()) as *const u8);
__init[77].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[77].source = ((b"HPHL PGA\0".as_ptr()) as *const u8);
__init[78].sink = ((b"IN2_HPHR\0".as_ptr()) as *const u8);
__init[78].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[78].source = ((b"WCD_RX_DUMMY\0".as_ptr()) as *const u8);
__init[79].sink = ((b"IN2_HPHR\0".as_ptr()) as *const u8);
__init[79].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[79].source = ((b"VDD_BUCK\0".as_ptr()) as *const u8);
__init[80].sink = ((b"IN2_HPHR\0".as_ptr()) as *const u8);
__init[80].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[80].source = ((b"CLS_H_PORT\0".as_ptr()) as *const u8);
__init[81].sink = ((b"RX2 MUX\0".as_ptr()) as *const u8);
__init[81].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[81].source = ((b"IN2_HPHR\0".as_ptr()) as *const u8);
__init[82].sink = ((b"RX2\0".as_ptr()) as *const u8);
__init[82].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[82].source = ((b"RX2 MUX\0".as_ptr()) as *const u8);
__init[83].sink = ((b"RDAC2\0".as_ptr()) as *const u8);
__init[83].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[83].source = ((b"RX2\0".as_ptr()) as *const u8);
__init[84].sink = ((b"HPHR_RDAC\0".as_ptr()) as *const u8);
__init[84].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[84].source = ((b"RDAC2\0".as_ptr()) as *const u8);
__init[85].sink = ((b"HPHR PGA\0".as_ptr()) as *const u8);
__init[85].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[85].source = ((b"HPHR_RDAC\0".as_ptr()) as *const u8);
__init[86].sink = ((b"HPHR\0".as_ptr()) as *const u8);
__init[86].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[86].source = ((b"HPHR PGA\0".as_ptr()) as *const u8);
__init[87].sink = ((b"IN3_EAR\0".as_ptr()) as *const u8);
__init[87].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[87].source = ((b"WCD_RX_DUMMY\0".as_ptr()) as *const u8);
__init[88].sink = ((b"IN3_EAR\0".as_ptr()) as *const u8);
__init[88].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[88].source = ((b"VDD_BUCK\0".as_ptr()) as *const u8);
__init[89].sink = ((b"IN3_EAR\0".as_ptr()) as *const u8);
__init[89].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[89].source = ((b"CLS_H_DUMMY\0".as_ptr()) as *const u8);
__init[90].sink = ((b"RX3 MUX\0".as_ptr()) as *const u8);
__init[90].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[90].source = ((b"IN3_EAR\0".as_ptr()) as *const u8);
__init[91].sink = ((b"RX3\0".as_ptr()) as *const u8);
__init[91].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[91].source = ((b"RX3 MUX\0".as_ptr()) as *const u8);
__init[92].sink = ((b"RDAC3_MUX\0".as_ptr()) as *const u8);
__init[92].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[92].source = ((b"RX3\0".as_ptr()) as *const u8);
__init[93].sink = ((b"RDAC3_MUX\0".as_ptr()) as *const u8);
__init[93].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[93].source = ((b"RX1\0".as_ptr()) as *const u8);
__init[94].sink = ((b"RDAC3\0".as_ptr()) as *const u8);
__init[94].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[94].source = ((b"RDAC3_MUX\0".as_ptr()) as *const u8);
__init[95].sink = ((b"EAR_RDAC\0".as_ptr()) as *const u8);
__init[95].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[95].source = ((b"RDAC3\0".as_ptr()) as *const u8);
__init[96].sink = ((b"EAR PGA\0".as_ptr()) as *const u8);
__init[96].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[96].source = ((b"EAR_RDAC\0".as_ptr()) as *const u8);
__init[97].sink = ((b"EAR\0".as_ptr()) as *const u8);
__init[97].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[97].source = ((b"EAR PGA\0".as_ptr()) as *const u8);
__init } };
    pub static mut wcd939x_info_ops: snd_info_entry_ops = unsafe { { let mut __init: snd_info_entry_ops = core::mem::zeroed();
__init.read = Some(wcd939x_version_read);
__init } };
    pub static mut wcd939x_variant_ops: snd_info_entry_ops = unsafe { { let mut __init: snd_info_entry_ops = core::mem::zeroed();
__init.read = Some(wcd939x_variant_read);
__init } };
    pub static wcd939x_proc_ops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(wcd939x_proc_read);
__init } };
    pub static mut soc_codec_dev_wcd939x: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.name = ((b"wcd939x_codec\0".as_ptr()) as *const u8);
__init.probe = Some(wcd939x_soc_codec_probe);
__init.remove = Some(wcd939x_soc_codec_remove);
__init.controls = (((((&raw const (wcd939x_snd_controls))) as *const [snd_kcontrol_new; 28])) as *const snd_kcontrol_new);
__init.num_controls = (((28 as u64)) as u32);
__init.dapm_widgets = (((&raw const (wcd939x_dapm_widgets))) as *const snd_soc_dapm_widget);
__init.num_dapm_widgets = (((92 as u64)) as u32);
__init.dapm_routes = (((&raw const (wcd939x_audio_map))) as *const snd_soc_dapm_route);
__init.num_dapm_routes = (((98 as u64)) as u32);
__init.suspend = Some(wcd939x_soc_codec_suspend);
__init.resume = Some(wcd939x_soc_codec_resume);
__init } };
    pub static mut wcd939x_dai: [snd_soc_dai_driver; 1] = unsafe { { let mut __init: [snd_soc_dai_driver; 1] = core::mem::zeroed();
__init[0].name = ((b"wcd939x_cdc\0".as_ptr()) as *const u8);
__init[0].playback.stream_name = ((b"WCD939X_AIF Playback\0".as_ptr()) as *const u8);
__init[0].playback.rates = (32490 as u32);
__init[0].playback.formats = (4294968388 as u64);
__init[0].playback.rate_max = (((384000 as i32)) as u32);
__init[0].playback.rate_min = (((8000 as i32)) as u32);
__init[0].playback.channels_min = (((1 as i32)) as u32);
__init[0].playback.channels_max = (((4 as i32)) as u32);
__init[0].capture.stream_name = ((b"WCD939X_AIF Capture\0".as_ptr()) as *const u8);
__init[0].capture.rates = (32490 as u32);
__init[0].capture.formats = (4294968388 as u64);
__init[0].capture.rate_max = (((384000 as i32)) as u32);
__init[0].capture.rate_min = (((8000 as i32)) as u32);
__init[0].capture.channels_min = (((1 as i32)) as u32);
__init[0].capture.channels_max = (((4 as i32)) as u32);
__init } };
    pub static reg_def_1_1: [reg_default; 5] = unsafe { { let mut __init: [reg_default; 5] = core::mem::zeroed();
__init[0].reg = (((12329 as i32)) as u32);
__init[0].def = (((165 as i32)) as u32);
__init[1].reg = (((12534 as i32)) as u32);
__init[1].def = (0 as u32);
__init[2].reg = (((12535 as i32)) as u32);
__init[2].def = (0 as u32);
__init[3].reg = (((12536 as i32)) as u32);
__init[3].def = (((68 as i32)) as u32);
__init[4].reg = (((12598 as i32)) as u32);
__init[4].def = (((128 as i32)) as u32);
__init } };
    pub static reg_def_2_0: [reg_default; 1] = unsafe { { let mut __init: [reg_default; 1] = core::mem::zeroed();
__init[0].reg = (((13421 as i32)) as u32);
__init[0].def = (((62 as i32)) as u32);
__init } };
    pub static wcd939x_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 119u8;
__init[0].compatible[6] = 99u8;
__init[0].compatible[7] = 100u8;
__init[0].compatible[8] = 57u8;
__init[0].compatible[9] = 51u8;
__init[0].compatible[10] = 57u8;
__init[0].compatible[11] = 120u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 99u8;
__init[0].compatible[14] = 111u8;
__init[0].compatible[15] = 100u8;
__init[0].compatible[16] = 101u8;
__init[0].compatible[17] = 99u8;
__init[0].data = ((b"wcd939x\0".as_ptr()) as *const core::ffi::c_void);
__init } };
    pub static wcd939x_comp_ops: component_master_ops = unsafe { { let mut __init: component_master_ops = core::mem::zeroed();
__init.bind = Some(wcd939x_bind);
__init.unbind = Some(wcd939x_unbind);
__init } };
    pub static wcd939x_dev_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend_late = Some(wcd939x_suspend);
__init.resume_early = Some(wcd939x_resume);
__init } };
    pub static mut wcd939x_codec_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(wcd939x_probe);
__init.remove = Some(wcd939x_remove);
__init.driver.name = ((b"wcd939x_codec\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (wcd939x_dt_match))) as *const of_device_id);
__init.driver.pm = (((&raw const (wcd939x_dev_pm_ops))) as *const dev_pm_ops);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::tx_mode_bit;
use __globals::hph_analog_gain;
use __globals::analog_gain;
use __globals::wcd939x_version;
use __globals::wcd939x_irqs;
use __globals::wcd939x_regmap_irq_chip;
pub use __globals::tx_master_ch_text;
pub use __globals::tx_master_ch_enum;
use __globals::tx_mode_mux_text_wcd9390;
use __globals::tx_mode_mux_enum_wcd9390;
use __globals::tx_mode_mux_text;
use __globals::tx_mode_mux_enum;
use __globals::rx_hph_mode_mux_text_wcd9390;
use __globals::wcd939x_ear_pa_gain_text;
use __globals::rx_hph_mode_mux_enum_wcd9390;
use __globals::wcd939x_ear_pa_gain_enum;
use __globals::rx_hph_mode_mux_text;
use __globals::rx_hph_mode_mux_enum;
use __globals::wcd9390_snd_controls;
use __globals::wcd9395_snd_controls;
use __globals::__kforge_cl_0;
use __globals::__kforge_cl_1;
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
use __globals::wcd939x_snd_controls;
use __globals::__kforge_cl_15;
use __globals::adc1_switch;
use __globals::__kforge_cl_16;
use __globals::adc2_switch;
use __globals::__kforge_cl_17;
use __globals::adc3_switch;
use __globals::__kforge_cl_18;
use __globals::adc4_switch;
use __globals::__kforge_cl_19;
use __globals::amic1_switch;
use __globals::__kforge_cl_20;
use __globals::amic2_switch;
use __globals::__kforge_cl_21;
use __globals::amic3_switch;
use __globals::__kforge_cl_22;
use __globals::amic4_switch;
use __globals::__kforge_cl_23;
use __globals::amic5_switch;
use __globals::__kforge_cl_24;
use __globals::va_amic1_switch;
use __globals::__kforge_cl_25;
use __globals::va_amic2_switch;
use __globals::__kforge_cl_26;
use __globals::va_amic3_switch;
use __globals::__kforge_cl_27;
use __globals::va_amic4_switch;
use __globals::__kforge_cl_28;
use __globals::va_amic5_switch;
use __globals::__kforge_cl_29;
use __globals::dmic1_switch;
use __globals::__kforge_cl_30;
use __globals::dmic2_switch;
use __globals::__kforge_cl_31;
use __globals::dmic3_switch;
use __globals::__kforge_cl_32;
use __globals::dmic4_switch;
use __globals::__kforge_cl_33;
use __globals::dmic5_switch;
use __globals::__kforge_cl_34;
use __globals::dmic6_switch;
use __globals::__kforge_cl_35;
use __globals::dmic7_switch;
use __globals::__kforge_cl_36;
use __globals::dmic8_switch;
use __globals::__kforge_cl_37;
use __globals::ear_rdac_switch;
use __globals::__kforge_cl_38;
use __globals::hphl_rdac_switch;
use __globals::__kforge_cl_39;
use __globals::hphr_rdac_switch;
use __globals::adc1_mux_text;
use __globals::adc1_enum;
use __globals::tx_adc1_mux;
use __globals::adc2_mux_text;
use __globals::adc2_enum;
use __globals::tx_adc2_mux;
use __globals::adc3_mux_text;
use __globals::adc3_enum;
use __globals::tx_adc3_mux;
use __globals::adc4_mux_text;
use __globals::adc4_enum;
use __globals::tx_adc4_mux;
use __globals::rdac3_mux_text;
use __globals::rdac3_enum;
use __globals::rx_rdac3_mux;
use __globals::rx1_mux_text;
use __globals::rx1_enum;
use __globals::rx1_mux;
use __globals::rx2_mux_text;
use __globals::rx2_enum;
use __globals::rx2_mux;
use __globals::rx3_mux_text;
use __globals::rx3_enum;
use __globals::rx3_mux;
use __globals::wcd939x_dapm_widgets;
use __globals::wcd939x_audio_map;
use __globals::wcd939x_info_ops;
use __globals::wcd939x_variant_ops;
use __globals::wcd939x_proc_ops;
use __globals::soc_codec_dev_wcd939x;
use __globals::wcd939x_dai;
use __globals::reg_def_1_1;
use __globals::reg_def_2_0;
use __globals::wcd939x_dt_match;
use __globals::wcd939x_comp_ops;
use __globals::wcd939x_dev_pm_ops;
use __globals::wcd939x_codec_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, wcd939x_codec_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, wcd939x_codec_driver_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_soc_get_mbhc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_soc_get_mbhc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_get_micb_vout_ctl_val: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_get_micb_vout_ctl_val ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_mbhc_micb_adjust_voltage: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_mbhc_micb_adjust_voltage ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_micbias_control: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_micbias_control ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_swr_dmic_register_notifier: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_swr_dmic_register_notifier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_codec_force_enable_micbias_v2: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_codec_force_enable_micbias_v2 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_codec_get_dev_num: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_codec_get_dev_num ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_get_codec_variant: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_get_codec_variant ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_info_create_codec_entry: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_info_create_codec_entry ; .previous");

// source line 195
unsafe extern "C" fn wcd939x_readable_register(mut dev: *mut device, mut reg: u32) -> bool {
    if ((reg) <= ((((12288 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    if ((((reg) >= ((((12534 as i32)) as u32)))) && (((reg) <= ((((12536 as i32)) as u32))))) {
        if ((wcd939x_version) == ((0 as i32))) {
            return ((0 as i32)) != 0;
        }
    }
    return ((((((*((((&raw const (wcd939x_reg_access))) as *const u8)).wrapping_offset((((((reg).wrapping_sub((((12287 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) as isize))) as i32)) & ((1 as i32)))) != 0;
}

// source line 207
unsafe extern "C" fn wcd939x_handle_post_irq(mut data: *mut core::ffi::c_void) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = ((data) as *mut wcd939x_priv);
    let mut sts1: u32 = (0 as u32);
    let mut sts2: u32 = (0 as u32);
    let mut sts3: u32 = (0 as u32);
    regmap_read((*(wcd939x)).regmap, (((13422 as i32)) as u32), (((&raw mut (sts1))) as *mut u32));
    regmap_read((*(wcd939x)).regmap, (((13423 as i32)) as u32), (((&raw mut (sts2))) as *mut u32));
    regmap_read((*(wcd939x)).regmap, (((13424 as i32)) as u32), (((&raw mut (sts3))) as *mut u32));
    (*((*(wcd939x)).tx_swr_dev)).slave_irq_pending = ((if (((((sts1) != 0) || ((sts2) != 0))) || ((sts3) != 0)) { (1 as i32) } else { (0 as i32) })) != 0;
    return (1 as i32);
}

// source line 222
unsafe extern "C" fn wcd939x_hph_compander_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut compander: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(wcd939x)).compander_enabled)) as *mut i32)).wrapping_offset((compander) as isize))) as i64);
    return (0 as i32);
}

// source line 237
unsafe extern "C" fn wcd939x_hph_compander_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut compander: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    if ((((value) < ((2 as i32)))) && (((value) >= ((0 as i32))))) {
        (*((((&raw mut (*(wcd939x)).compander_enabled)) as *mut i32)).wrapping_offset((compander) as isize)) = value;
    } else {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid comp value = %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_hph_compander_put\0".as_ptr()) as *const u8), value);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    return (0 as i32);
}

// source line 261
unsafe extern "C" fn wcd939x_hph_xtalk_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut xtalk: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    if ((((((((value) < ((2 as i32)))) && (((value) >= ((0 as i32)))))) && (((xtalk) < ((2 as i32)))))) && (((xtalk) >= ((0 as i32))))) {
        (*((((&raw mut (*(wcd939x)).xtalk_enabled)) as *mut i32)).wrapping_offset((xtalk) as isize)) = value;
    } else {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid xtalk value = %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_hph_xtalk_put\0".as_ptr()) as *const u8), value);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    return (0 as i32);
}

// source line 288
unsafe extern "C" fn wcd939x_hph_xtalk_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut xtalk: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    if ((((xtalk) >= ((2 as i32)))) || (((xtalk) < ((0 as i32))))) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid xtalk value = %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_hph_xtalk_get\0".as_ptr()) as *const u8), xtalk);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(wcd939x)).xtalk_enabled)) as *mut i32)).wrapping_offset((xtalk) as isize))) as i64);
    return (0 as i32);
}

// source line 308
unsafe extern "C" fn wcd939x_hph_pcm_enable_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    (*(wcd939x)).hph_pcm_enabled = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u8);
    {  };
    return (0 as i32);
}

// source line 322
unsafe extern "C" fn wcd939x_hph_pcm_enable_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wcd939x)).hph_pcm_enabled) as i64);
    return (0 as i32);
}

// source line 334
unsafe extern "C" fn wcd939x_swr_slv_get_current_bank(mut dev: *mut swr_device, mut devnum: u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut bank: i32 = (0 as i32);
    ret = swr_read(dev, devnum, (((68 as i32)) as u16), (((((&raw mut (bank))) as *mut i32)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    if (ret) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    return (if (((bank) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) });
}

// source line 346
unsafe extern "C" fn wcd939x_get_clk_rate(mut mode: i32) -> i32 {
    let mut rate: i32 = 0 as i32;
    match ((mode) as i128) {
        6 => '__kf_sw_1: {
            rate = (600000 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            rate = (1200000 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            rate = (4800000 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rate = (9600000 as i32);
            break '__kf_sw_1;
        },
    }
    return rate;
}

// source line 372
unsafe extern "C" fn wcd939x_set_swr_clk_rate(mut component: *mut snd_soc_component, mut rate: i32, mut bank: i32) -> i32 {
    let mut mask: u8 = (((if (bank) != 0 { (240 as i32) } else { (15 as i32) })) as u8);
    let mut val: u8 = (0 as u8);
    match ((rate) as i128) {
        600000 => '__kf_sw_1: {
            val = (((if (bank) != 0 { (96 as i32) } else { (6 as i32) })) as u8);
            break '__kf_sw_1;
        },
        1200000 => '__kf_sw_1: {
            val = (((if (bank) != 0 { (80 as i32) } else { (5 as i32) })) as u8);
            break '__kf_sw_1;
        },
        2400000 => '__kf_sw_1: {
            val = (((if (bank) != 0 { (48 as i32) } else { (3 as i32) })) as u8);
            break '__kf_sw_1;
        },
        4800000 => '__kf_sw_1: {
            val = (((if (bank) != 0 { (16 as i32) } else { (1 as i32) })) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            val = (0 as u8);
            break '__kf_sw_1;
        },
    }
    snd_soc_component_update_bits(component, (((13317 as i32)) as u32), ((mask) as u32), ((val) as u32));
    return (0 as i32);
}

// source line 403
unsafe extern "C" fn wcd939x_init_reg(mut component: *mut snd_soc_component) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    snd_soc_component_update_bits(component, (((12289 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12289 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
    usleep_range((((10000 as i32)) as u64), (((10010 as i32)) as u64));
    snd_soc_component_update_bits(component, (((12289 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
    snd_soc_component_update_bits(component, (((12608 as i32)) as u32), (((63 as i32)) as u32), (((21 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12609 as i32)) as u32), (((63 as i32)) as u32), (((21 as i32)) as u32));
    snd_soc_component_update_bits(component, (((13403 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12769 as i32)) as u32), (((240 as i32)) as u32), (((16 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12769 as i32)) as u32), (((15 as i32)) as u32), (((4 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12767 as i32)) as u32), (((31 as i32)) as u32), (((8 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12395 as i32)) as u32), (((224 as i32)) as u32), (((224 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12398 as i32)) as u32), (((224 as i32)) as u32), (((224 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12401 as i32)) as u32), (((224 as i32)) as u32), (((224 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12404 as i32)) as u32), (((224 as i32)) as u32), (((224 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12431 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    if !(of_find_property((((*((*((*(component)).card)).dev)).of_node) as *const device_node), ((b"qcom,wcd-disable-legacy-surge\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        snd_soc_component_update_bits(component, (((12514 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((12514 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
    } else {
        snd_soc_component_update_bits(component, (((12514 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
        snd_soc_component_update_bits(component, (((12514 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
    }
    snd_soc_component_update_bits(component, (((12494 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
    snd_soc_component_update_bits(component, (((12494 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
    if (((*(wcd939x)).version) != ((((2 as i32)) as u32))) {
        snd_soc_component_write(component, (((13697 as i32)) as u32), (((5 as i32)) as u32));
    }
    snd_soc_component_update_bits(component, (((12377 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    return (0 as i32);
}

// source line 473
unsafe extern "C" fn wcd939x_set_port_params(mut component: *mut snd_soc_component, mut slv_prt_type: u8, mut port_id: *mut u8, mut num_ch: *mut u8, mut ch_mask: *mut u8, mut ch_rate: *mut u32, mut port_type: *mut u8, mut path: u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut num_ports: u8 = 0 as u8;
    let mut map: *mut [[codec_port_info; 8]; 8] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[codec_port_info; 8]; 8]);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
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
    '__lbl_found: {
        num_ports = (0 as u8);
        wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
        match ((((path) as i32)) as i128) {
            1 => '__kf_sw_1: {
                map = (((&raw mut (*(wcd939x)).rx_port_mapping)) as *mut [[codec_port_info; 8]; 8]);
                num_ports = (*(wcd939x)).num_rx_ports;
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                map = (((&raw mut (*(wcd939x)).tx_port_mapping)) as *mut [[codec_port_info; 8]; 8]);
                num_ports = (*(wcd939x)).num_tx_ports;
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_set_port_params\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s Invalid path selected %u\n\0".as_ptr()) as *const u8), ((b"wcd939x_set_port_params\0".as_ptr()) as *const u8), ((path) as i32));
 };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            },
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) <= (((num_ports) as i32)))) { break '__kf_loop_2; }
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((8 as i32)))) { break '__kf_loop_3; }
                        if ((((*(((((((map) as *mut [codec_port_info; 8])).wrapping_offset((i) as isize))) as *mut codec_port_info)).wrapping_offset((j) as isize))).slave_port_type) == (((slv_prt_type) as u32))) {
                            break '__lbl_found;
                        }
                    }
                }
            }
        }
    } // label: found
    if ((((i) > (((num_ports) as i32)))) || (((j) == ((8 as i32))))) {
        {
            if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"wcd939x_set_port_params\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s Failed to find slave port for type %u\n\0".as_ptr()) as *const u8), ((b"wcd939x_set_port_params\0".as_ptr()) as *const u8), ((slv_prt_type) as i32));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(port_id)) = ((i) as u8);
    (*(num_ch)) = ((((*(((((((map) as *mut [codec_port_info; 8])).wrapping_offset((i) as isize))) as *mut codec_port_info)).wrapping_offset((j) as isize))).num_ch) as u8);
    (*(ch_mask)) = ((((*(((((((map) as *mut [codec_port_info; 8])).wrapping_offset((i) as isize))) as *mut codec_port_info)).wrapping_offset((j) as isize))).ch_mask) as u8);
    (*(ch_rate)) = ((*(((((((map) as *mut [codec_port_info; 8])).wrapping_offset((i) as isize))) as *mut codec_port_info)).wrapping_offset((j) as isize))).ch_rate;
    (*(port_type)) = ((((*(((((((map) as *mut [codec_port_info; 8])).wrapping_offset((i) as isize))) as *mut codec_port_info)).wrapping_offset((j) as isize))).master_port_type) as u8);
    return (0 as i32);
    0 as i32
}

// source line 524
unsafe extern "C" fn wcd939x_parse_port_params(mut dev: *mut device, mut prop: *mut u8, mut path: u8) -> i32 {
    let mut dt_array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut map_size: u32 = 0 as u32;
    let mut max_uc: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut cnt: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut map: *mut [[swr_port_params; 4]; 4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[swr_port_params; 4]; 4]);
    let mut map_uc: *mut [swr_dev_frame_config; 4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [swr_dev_frame_config; 4]);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_port_map: {
        '__lbl_err_alloc: {
            '__lbl_err_pdata_fail: {
                ret = (0 as i32);
                cnt = (0 as u32);
                wcd939x = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd939x_priv);
                match ((((path) as i32)) as i128) {
                    0 => '__kf_sw_1: {
                        map = (((&raw mut (*(wcd939x)).tx_port_params)) as *mut [[swr_port_params; 4]; 4]);
                        map_uc = (((&raw mut (*(wcd939x)).swr_tx_port_params)) as *mut [swr_dev_frame_config; 4]);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_err_port_map;
                    },
                }
                if (!(!(of_find_property((((*(dev)).of_node) as *const device_node), ((prop) as *const u8), (((((&raw mut (map_size))) as *mut u32)) as *mut i32))).is_null())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"missing port mapping prop %s\n\0".as_ptr()) as *const u8), prop);
 };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_err_port_map;
                }
                max_uc = (({ let __a: u64 = ((map_size) as u64); let __b: u64 = (32 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                if ((max_uc) != ((((4 as i32)) as u32))) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: port params not provided for all usecases\n\0".as_ptr()) as *const u8), ((b"wcd939x_parse_port_params\0".as_ptr()) as *const u8));
 };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_err_port_map;
                }
                dt_array = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((map_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((map_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                if (!(!(dt_array).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_alloc;
                }
                ret = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), ((prop) as *const u8), dt_array, (((((((8 as i32)) as u32)).wrapping_mul(max_uc))) as u64));
                if (ret) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: Failed to read  port mapping from prop %s\n\0".as_ptr()) as *const u8), ((b"wcd939x_parse_port_params\0".as_ptr()) as *const u8), prop);
 };
                    break '__lbl_err_pdata_fail;
                }
                {
                    i = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (max_uc))) { break '__kf_loop_2; }
                        {
                            j = (0 as u32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < ((((4 as i32)) as u32)))) { break '__kf_loop_3; }
                                cnt = ((((((i).wrapping_mul((((4 as i32)) as u32)))).wrapping_add(j))).wrapping_mul((((2 as i32)) as u32)));
                                ((*(((((((map) as *mut [swr_port_params; 4])).wrapping_offset((i) as isize))) as *mut swr_port_params)).wrapping_offset((j) as isize))).offset1 = (*(dt_array).wrapping_offset((cnt) as isize));
                                ((*(((((((map) as *mut [swr_port_params; 4])).wrapping_offset((i) as isize))) as *mut swr_port_params)).wrapping_offset((j) as isize))).lane_ctrl = (*(dt_array).wrapping_offset((((cnt).wrapping_add((((1 as i32)) as u32)))) as isize));
                            }
                        }
                        ((*(((map_uc) as *mut swr_dev_frame_config)).wrapping_offset((i) as isize))).pp = ((((((((((map) as *mut [swr_port_params; 4])).wrapping_offset((i) as isize))) as *mut swr_port_params)).wrapping_offset(((0 as i32)) as isize))) as *mut swr_port_params);
                    }
                }
                kfree(((dt_array) as *const core::ffi::c_void));
                return (0 as i32);
            } // label: err_pdata_fail
            kfree(((dt_array) as *const core::ffi::c_void));
        } // label: err_alloc
    } // label: err_port_map
    return ret;
    0 as i32
}

// source line 592
unsafe extern "C" fn wcd939x_parse_port_mapping(mut dev: *mut device, mut prop: *mut u8, mut path: u8) -> i32 {
    let mut dt_array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut map_size: u32 = 0 as u32;
    let mut map_length: u32 = 0 as u32;
    let mut port_num: u32 = 0 as u32;
    let mut ch_mask: u32 = 0 as u32;
    let mut ch_rate: u32 = 0 as u32;
    let mut old_port_num: u32 = 0 as u32;
    let mut slave_port_type: u32 = 0 as u32;
    let mut master_port_type: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut ch_iter: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut num_ports: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut map: *mut [[codec_port_info; 8]; 8] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[codec_port_info; 8]; 8]);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_port_map: {
        '__lbl_err_alloc: {
            '__lbl_err_pdata_fail: {
                port_num = (0 as u32);
                old_port_num = (0 as u32);
                ch_iter = (0 as u32);
                ret = (0 as i32);
                num_ports = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                wcd939x = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd939x_priv);
                match ((((path) as i32)) as i128) {
                    1 => '__kf_sw_1: {
                        map = (((&raw mut (*(wcd939x)).rx_port_mapping)) as *mut [[codec_port_info; 8]; 8]);
                        num_ports = (((&raw mut (*(wcd939x)).num_rx_ports)) as *mut u8);
                        break '__kf_sw_1;
                    },
                    0 => '__kf_sw_1: {
                        map = (((&raw mut (*(wcd939x)).tx_port_mapping)) as *mut [[codec_port_info; 8]; 8]);
                        num_ports = (((&raw mut (*(wcd939x)).num_tx_ports)) as *mut u8);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s Invalid path selected %u\n\0".as_ptr()) as *const u8), ((b"wcd939x_parse_port_mapping\0".as_ptr()) as *const u8), ((path) as i32));
 };
                        return ((22 as i32)).wrapping_neg();
                    },
                }
                if (!(!(of_find_property((((*(dev)).of_node) as *const device_node), ((prop) as *const u8), (((((&raw mut (map_size))) as *mut u32)) as *mut i32))).is_null())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"missing port mapping prop %s\n\0".as_ptr()) as *const u8), prop);
 };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_err_port_map;
                }
                map_length = (({ let __a: u64 = ((map_size) as u64); let __b: u64 = (20 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                dt_array = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((map_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((map_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                if (!(!(dt_array).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_alloc;
                }
                ret = of_property_read_u32_array((((*(dev)).of_node) as *const device_node), ((prop) as *const u8), dt_array, (((((((5 as i32)) as u32)).wrapping_mul(map_length))) as u64));
                if (ret) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: Failed to read  port mapping from prop %s\n\0".as_ptr()) as *const u8), ((b"wcd939x_parse_port_mapping\0".as_ptr()) as *const u8), prop);
 };
                    break '__lbl_err_pdata_fail;
                }
                {
                    i = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (map_length))) { break '__kf_loop_2; }
                        port_num = (*(dt_array).wrapping_offset(((((((5 as i32)) as u32)).wrapping_mul(i))) as isize));
                        if ((((port_num) >= ((((8 as i32)) as u32)))) || (((ch_iter) >= ((((8 as i32)) as u32))))) {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s: Invalid port or channel number\n\0".as_ptr()) as *const u8), ((b"wcd939x_parse_port_mapping\0".as_ptr()) as *const u8));
 };
                            break '__lbl_err_pdata_fail;
                        }
                        slave_port_type = (*(dt_array).wrapping_offset(((((((((5 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((1 as i32)) as u32)))) as isize));
                        ch_mask = (*(dt_array).wrapping_offset(((((((((5 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((2 as i32)) as u32)))) as isize));
                        ch_rate = (*(dt_array).wrapping_offset(((((((((5 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((3 as i32)) as u32)))) as isize));
                        master_port_type = (*(dt_array).wrapping_offset(((((((((5 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((4 as i32)) as u32)))) as isize));
                        if ((port_num) != (old_port_num)) {
                            ch_iter = (0 as u32);
                        }
                        ((*(((((((map) as *mut [codec_port_info; 8])).wrapping_offset((port_num) as isize))) as *mut codec_port_info)).wrapping_offset((ch_iter) as isize))).slave_port_type = slave_port_type;
                        ((*(((((((map) as *mut [codec_port_info; 8])).wrapping_offset((port_num) as isize))) as *mut codec_port_info)).wrapping_offset((ch_iter) as isize))).ch_mask = ch_mask;
                        ((*(((((((map) as *mut [codec_port_info; 8])).wrapping_offset((port_num) as isize))) as *mut codec_port_info)).wrapping_offset((ch_iter) as isize))).master_port_type = master_port_type;
                        ((*(((((((map) as *mut [codec_port_info; 8])).wrapping_offset((port_num) as isize))) as *mut codec_port_info)).wrapping_offset((ch_iter) as isize))).num_ch = __sw_hweight8(ch_mask);
                        ((*(((((((map) as *mut [codec_port_info; 8])).wrapping_offset((port_num) as isize))) as *mut codec_port_info)).wrapping_offset(({ let __old = ch_iter; let __nv = (__old).wrapping_add(1); ch_iter = __nv; __old }) as isize))).ch_rate = ch_rate;
                        old_port_num = port_num;
                    }
                }
                (*(num_ports)) = ((port_num) as u8);
                kfree(((dt_array) as *const core::ffi::c_void));
                return (0 as i32);
            } // label: err_pdata_fail
            kfree(((dt_array) as *const core::ffi::c_void));
        } // label: err_alloc
    } // label: err_port_map
    return ret;
    0 as i32
}

// source line 676
unsafe extern "C" fn wcd939x_tx_connect_port(mut component: *mut snd_soc_component, mut slv_port_type: u8, mut clk_rate: i32, mut enable: u8) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut port_id: u8 = 0 as u8;
    let mut num_ch: u8 = 0 as u8;
    let mut ch_mask: u8 = 0 as u8;
    let mut ch_type: u8 = (0 as u8);
    let mut ch_rate: u32 = 0 as u32;
    let mut slave_ch_idx: i32 = 0 as i32;
    let mut num_port: u8 = (((1 as i32)) as u8);
    let mut ret: i32 = (0 as i32);
    ret = wcd939x_set_port_params(component, slv_port_type, (((&raw mut (port_id))) as *mut u8), (((&raw mut (num_ch))) as *mut u8), (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (ch_rate))) as *mut u32), (((&raw mut (ch_type))) as *mut u8), (0 as u8));
    if (ret) != 0 {
        return ret;
    }
    if (clk_rate) != 0 {
        ch_rate = ((clk_rate) as u32);
    }
    slave_ch_idx = wcd939x_slave_get_slave_ch_val(((slv_port_type) as i32));
    if ((slave_ch_idx) != (((22 as i32)).wrapping_neg())) {
        ch_type = (*((((&raw mut (*(wcd939x)).tx_master_ch_map)) as *mut u8)).wrapping_offset((slave_ch_idx) as isize));
    }
    {  };
    if (enable) != 0 {
        ret = swr_connect_port((*(wcd939x)).tx_swr_dev, (((&raw mut (port_id))) as *mut u8), num_port, (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (ch_rate))) as *mut u32), (((&raw mut (num_ch))) as *mut u8), (((&raw mut (ch_type))) as *mut u8));
    } else {
        ret = swr_disconnect_port((*(wcd939x)).tx_swr_dev, (((&raw mut (port_id))) as *mut u8), num_port, (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (ch_type))) as *mut u8));
    }
    return ret;
}

// source line 714
unsafe extern "C" fn wcd939x_rx_connect_port(mut component: *mut snd_soc_component, mut slv_port_type: u8, mut enable: u8) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut port_id: u8 = 0 as u8;
    let mut num_ch: u8 = 0 as u8;
    let mut ch_mask: u8 = 0 as u8;
    let mut port_type: u8 = 0 as u8;
    let mut ch_rate: u32 = 0 as u32;
    let mut num_port: u8 = (((1 as i32)) as u8);
    let mut ret: i32 = (0 as i32);
    ret = wcd939x_set_port_params(component, slv_port_type, (((&raw mut (port_id))) as *mut u8), (((&raw mut (num_ch))) as *mut u8), (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (ch_rate))) as *mut u32), (((&raw mut (port_type))) as *mut u8), (((1 as i32)) as u8));
    if (ret) != 0 {
        return ret;
    }
    if (enable) != 0 {
        ret = swr_connect_port((*(wcd939x)).rx_swr_dev, (((&raw mut (port_id))) as *mut u8), num_port, (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (ch_rate))) as *mut u32), (((&raw mut (num_ch))) as *mut u8), (((&raw mut (port_type))) as *mut u8));
    } else {
        ret = swr_disconnect_port((*(wcd939x)).rx_swr_dev, (((&raw mut (port_id))) as *mut u8), num_port, (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (port_type))) as *mut u8));
    }
    return ret;
}

// source line 740
unsafe extern "C" fn wcd939x_rx_clk_enable(mut component: *mut snd_soc_component, mut rx_num: i32) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    {  };
    if (((*(wcd939x)).rx_clk_cnt) == ((0 as u32))) {
        snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
        snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
        snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
        snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
        snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
        snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
        snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
    }
    { let __lp = ((&raw mut (*(wcd939x)).rx_clk_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 773
unsafe extern "C" fn wcd939x_rx_clk_disable(mut component: *mut snd_soc_component) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    {  };
    if (((*(wcd939x)).rx_clk_cnt) == ((0 as u32))) {
        return (0 as i32);
    }
    { let __lp = ((&raw mut (*(wcd939x)).rx_clk_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (((*(wcd939x)).rx_clk_cnt) == ((0 as u32))) {
        snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    }
    return (0 as i32);
}

// source line 814
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_soc_get_mbhc(mut component: *mut snd_soc_component) -> *mut wcd939x_mbhc {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_soc_get_mbhc\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid params, NULL component\n\0".as_ptr()) as *const u8), ((b"wcd939x_soc_get_mbhc\0".as_ptr()) as *const u8)) };
}
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_mbhc);
    }
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_soc_get_mbhc\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd939x is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_soc_get_mbhc\0".as_ptr()) as *const u8)) };
}
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_mbhc);
    }
    return (*(wcd939x)).mbhc;
}

// source line 833
unsafe extern "C" fn wcd939x_config_power_mode(mut component: *mut snd_soc_component, mut event: i32, mut index: i32, mut mode: i32) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if ((mode) == ((5 as i32))) {
                snd_soc_component_update_bits(component, (((12509 as i32)) as u32), (((12 as i32)) as u32), (((4 as i32)) as u32));
                snd_soc_component_update_bits(component, (((12509 as i32)) as u32), (((3 as i32)) as u32), (((1 as i32)) as u32));
                if ((*((((&raw mut (*(wcd939x)).compander_enabled)) as *mut i32)).wrapping_offset((index) as isize))) != 0 {
                    if ((index) == ((0 as i32))) {
                        snd_soc_component_update_bits(component, (((13644 as i32)) as u32), (((127 as i32)) as u32), (((33 as i32)) as u32));
                        snd_soc_component_update_bits(component, (((13645 as i32)) as u32), (((127 as i32)) as u32), (((48 as i32)) as u32));
                        snd_soc_component_update_bits(component, (((13646 as i32)) as u32), (((127 as i32)) as u32), (((63 as i32)) as u32));
                        snd_soc_component_update_bits(component, (((13647 as i32)) as u32), (((127 as i32)) as u32), (((72 as i32)) as u32));
                        snd_soc_component_update_bits(component, (((13649 as i32)) as u32), (((63 as i32)) as u32), (((12 as i32)) as u32));
                    } else {
                        if ((index) == ((1 as i32))) {
                            snd_soc_component_update_bits(component, (((13676 as i32)) as u32), (((127 as i32)) as u32), (((33 as i32)) as u32));
                            snd_soc_component_update_bits(component, (((13677 as i32)) as u32), (((127 as i32)) as u32), (((48 as i32)) as u32));
                            snd_soc_component_update_bits(component, (((13678 as i32)) as u32), (((127 as i32)) as u32), (((63 as i32)) as u32));
                            snd_soc_component_update_bits(component, (((13679 as i32)) as u32), (((127 as i32)) as u32), (((72 as i32)) as u32));
                            snd_soc_component_update_bits(component, (((13681 as i32)) as u32), (((63 as i32)) as u32), (((12 as i32)) as u32));
                        }
                    }
                }
            } else {
                if ((*((((&raw mut (*(wcd939x)).compander_enabled)) as *mut i32)).wrapping_offset((index) as isize))) != 0 {
                    if ((index) == ((0 as i32))) {
                        snd_soc_component_update_bits(component, (((13644 as i32)) as u32), (((127 as i32)) as u32), (((30 as i32)) as u32));
                        snd_soc_component_update_bits(component, (((13645 as i32)) as u32), (((127 as i32)) as u32), (((42 as i32)) as u32));
                        snd_soc_component_update_bits(component, (((13646 as i32)) as u32), (((127 as i32)) as u32), (((54 as i32)) as u32));
                        snd_soc_component_update_bits(component, (((13647 as i32)) as u32), (((127 as i32)) as u32), (((60 as i32)) as u32));
                        snd_soc_component_update_bits(component, (((13649 as i32)) as u32), (((63 as i32)) as u32), (0 as u32));
                    } else {
                        if ((index) == ((1 as i32))) {
                            snd_soc_component_update_bits(component, (((13676 as i32)) as u32), (((127 as i32)) as u32), (((30 as i32)) as u32));
                            snd_soc_component_update_bits(component, (((13677 as i32)) as u32), (((127 as i32)) as u32), (((42 as i32)) as u32));
                            snd_soc_component_update_bits(component, (((13678 as i32)) as u32), (((127 as i32)) as u32), (((54 as i32)) as u32));
                            snd_soc_component_update_bits(component, (((13679 as i32)) as u32), (((127 as i32)) as u32), (((60 as i32)) as u32));
                            snd_soc_component_update_bits(component, (((13681 as i32)) as u32), (((63 as i32)) as u32), (0 as u32));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if ((mode) == ((5 as i32))) {
                snd_soc_component_update_bits(component, (((12509 as i32)) as u32), (((3 as i32)) as u32), (0 as u32));
                snd_soc_component_update_bits(component, (((12509 as i32)) as u32), (((12 as i32)) as u32), (0 as u32));
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 912
unsafe extern "C" fn wcd939x_get_usbss_hph_power_mode(mut hph_mode: i32) -> i32 {
    match ((hph_mode) as i128) {
        1 | 4 => '__kf_sw_1: {
            return (4 as i32);
        },
        _ => '__kf_sw_1: {
            return (2 as i32);
        },
    }
    0 as i32
}

// source line 925
unsafe extern "C" fn wcd939x_enable_hph_pcm_index(mut component: *mut snd_soc_component, mut event: i32, mut hph: i32) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_enable_hph_pcm_index\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid params, NULL component\n\0".as_ptr()) as *const u8), ((b"wcd939x_enable_hph_pcm_index\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
        return (0 as i32);
    }
    match ((event) as i128) {
        2 => '__kf_sw_1: {
            if ((hph) == ((0 as i32))) {
                if (((((*(wcd939x)).rx_clk_config) as i32)) == ((2 as i32))) {
                    snd_soc_component_update_bits(component, (((13597 as i32)) as u32), (((3 as i32)) as u32), (((2 as i32)) as u32));
                } else {
                    if (((((*(wcd939x)).rx_clk_config) as i32)) == ((0 as i32))) {
                        snd_soc_component_update_bits(component, (((13597 as i32)) as u32), (((3 as i32)) as u32), (((3 as i32)) as u32));
                    }
                }
                snd_soc_component_update_bits(component, (((13596 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                snd_soc_component_update_bits(component, (((13596 as i32)) as u32), (((2 as i32)) as u32), (((6 as i32)) as u32));
            } else {
                if ((hph) == ((1 as i32))) {
                    if (((((*(wcd939x)).rx_clk_config) as i32)) == ((2 as i32))) {
                        snd_soc_component_update_bits(component, (((13599 as i32)) as u32), (((3 as i32)) as u32), (((2 as i32)) as u32));
                    } else {
                        if (((((*(wcd939x)).rx_clk_config) as i32)) == ((0 as i32))) {
                            snd_soc_component_update_bits(component, (((13599 as i32)) as u32), (((3 as i32)) as u32), (((3 as i32)) as u32));
                        }
                    }
                    snd_soc_component_update_bits(component, (((13598 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((13598 as i32)) as u32), (((4 as i32)) as u32), (((12 as i32)) as u32));
                }
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 981
unsafe extern "C" fn wcd939x_config_compander(mut component: *mut snd_soc_component, mut event: i32, mut compander_indx: i32) -> i32 {
    let mut comp_ctl7_reg: u16 = (0 as u16);
    let mut comp_ctl0_reg: u16 = (0 as u16);
    let mut comp_en_mask_val: u16 = (0 as u16);
    let mut gain_source_sel: u16 = (0 as u16);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    if ((((compander_indx) >= ((2 as i32)))) || (((compander_indx) < ((0 as i32))))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_config_compander\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid compander value: %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_config_compander\0".as_ptr()) as *const u8), compander_indx) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_config_compander\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid params, NULL component\n\0".as_ptr()) as *const u8), ((b"wcd939x_config_compander\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
        return (0 as i32);
    }
    {  };
    if (!(((*((((&raw mut (*(wcd939x)).compander_enabled)) as *mut i32)).wrapping_offset((compander_indx) as isize))) != 0)) {
        gain_source_sel = (((1 as i32)) as u16);
        snd_soc_component_update_bits(component, (((12595 as i32)) as u32), (((31 as i32)) as u32), ((snd_soc_component_read(component, (((12595 as i32)) as u32))) & ((((31 as i32)) as u32))));
        snd_soc_component_update_bits(component, (((12598 as i32)) as u32), (((31 as i32)) as u32), ((snd_soc_component_read(component, (((12598 as i32)) as u32))) & ((((31 as i32)) as u32))));
        if ((compander_indx) == ((0 as i32))) {
            snd_soc_component_update_bits(component, (((12499 as i32)) as u32), (((32 as i32)) as u32), ((((((gain_source_sel) as i32)) << (((5 as i32)) as u32))) as u32));
        } else {
            if ((compander_indx) == ((1 as i32))) {
                snd_soc_component_update_bits(component, (((12502 as i32)) as u32), (((32 as i32)) as u32), ((((((gain_source_sel) as i32)) << (((5 as i32)) as u32))) as u32));
            }
        }
        wcd939x_config_2Vpk_mode(component, wcd939x, (2 as i32));
        return (0 as i32);
    }
    if ((*((((&raw mut (*(wcd939x)).compander_enabled)) as *mut i32)).wrapping_offset((compander_indx) as isize))) != 0 {
        if ((compander_indx) == ((0 as i32))) {
            snd_soc_component_update_bits(component, (((12499 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
        } else {
            if ((compander_indx) == ((1 as i32))) {
                snd_soc_component_update_bits(component, (((12502 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
            }
        }
    }
    if ((compander_indx) == ((0 as i32))) {
        comp_en_mask_val = (((2 as i32)) as u16);
    } else {
        if ((compander_indx) == ((1 as i32))) {
            comp_en_mask_val = (((1 as i32)) as u16);
        } else {
            return (0 as i32);
        }
    }
    comp_ctl0_reg = (((((13632 as i32)).wrapping_add(((compander_indx).wrapping_mul((32 as i32)))))) as u16);
    comp_ctl7_reg = (((((13639 as i32)).wrapping_add(((compander_indx).wrapping_mul((32 as i32)))))) as u16);
    if (((event) & ((3 as i32)))) != 0 {
        snd_soc_component_update_bits(component, ((comp_ctl7_reg) as u32), (((30 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
        usleep_range((((250 as i32)) as u64), (((260 as i32)) as u64));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((2 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((13332 as i32)) as u32), ((comp_en_mask_val) as u32), ((comp_en_mask_val) as u32));
    } else {
        if (((event) & ((12 as i32)))) != 0 {
            snd_soc_component_update_bits(component, (((13332 as i32)) as u32), (((3 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((12595 as i32)) as u32), (((31 as i32)) as u32), (((4 as i32)) as u32));
            snd_soc_component_update_bits(component, (((12598 as i32)) as u32), (((31 as i32)) as u32), (((4 as i32)) as u32));
            snd_soc_component_update_bits(component, (((12499 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            snd_soc_component_update_bits(component, (((12502 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((3 as i32)) as u32), (((2 as i32)) as u32));
        }
    }
    return (0 as i32);
}

// source line 1087
unsafe extern "C" fn wcd939x_config_xtalk(mut component: *mut snd_soc_component, mut event: i32, mut xtalk_indx: i32) -> i32 {
    let mut xtalk_sec0: u16 = (0 as u16);
    let mut xtalk_sec1: u16 = (0 as u16);
    let mut xtalk_sec2: u16 = (0 as u16);
    let mut xtalk_sec3: u16 = (0 as u16);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut pdata: *mut wcd939x_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_config_xtalk\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid params, NULL component\n\0".as_ptr()) as *const u8), ((b"wcd939x_config_xtalk\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(((*((((&raw mut (*(wcd939x)).xtalk_enabled)) as *mut i32)).wrapping_offset((xtalk_indx) as isize))) != 0)) {
        return (0 as i32);
    }
    pdata = ((dev_get_platdata((((*(wcd939x)).dev) as *const device))) as *mut wcd939x_pdata);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            xtalk_sec0 = (((((13601 as i32)).wrapping_add(((xtalk_indx).wrapping_mul((4 as i32)))))) as u16);
            xtalk_sec1 = (((((13602 as i32)).wrapping_add(((xtalk_indx).wrapping_mul((4 as i32)))))) as u16);
            xtalk_sec2 = (((((13603 as i32)).wrapping_add(((xtalk_indx).wrapping_mul((4 as i32)))))) as u16);
            xtalk_sec3 = (((((13604 as i32)).wrapping_add(((xtalk_indx).wrapping_mul((4 as i32)))))) as u16);
            if ((xtalk_indx) == ((0 as i32))) {
                snd_soc_component_update_bits(component, ((xtalk_sec1) as u32), (((255 as i32)) as u32), (((((*(pdata)).usbcss_hs).xtalk).alpha_l) as u32));
                snd_soc_component_update_bits(component, ((xtalk_sec0) as u32), (((31 as i32)) as u32), (((((*(pdata)).usbcss_hs).xtalk).scale_l) as u32));
            } else {
                if ((xtalk_indx) == ((1 as i32))) {
                    snd_soc_component_update_bits(component, ((xtalk_sec1) as u32), (((255 as i32)) as u32), (((((*(pdata)).usbcss_hs).xtalk).alpha_r) as u32));
                    snd_soc_component_update_bits(component, ((xtalk_sec0) as u32), (((31 as i32)) as u32), (((((*(pdata)).usbcss_hs).xtalk).scale_r) as u32));
                } else {
                    snd_soc_component_update_bits(component, ((xtalk_sec1) as u32), (((255 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, ((xtalk_sec0) as u32), (((31 as i32)) as u32), (((31 as i32)) as u32));
                }
            }
            {  };
            snd_soc_component_update_bits(component, ((xtalk_sec3) as u32), (((255 as i32)) as u32), (((79 as i32)) as u32));
            snd_soc_component_update_bits(component, ((xtalk_sec2) as u32), (((31 as i32)) as u32), (((17 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((13600 as i32)) as u32), (((15 as i32)) as u32), (((15 as i32)) as u32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((13600 as i32)) as u32), (0 as u32), (0 as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1154
unsafe extern "C" fn wcd939x_rx3_mux(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wcd939x_rx_clk_enable(component, (((*(w)).shift) as i32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wcd939x_rx_clk_disable(component);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1174
unsafe extern "C" fn wcd939x_rx_mux(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut hph_mode: i32 = (0 as i32);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    hph_mode = (((*(wcd939x)).hph_mode) as i32);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wcd939x_rx_clk_enable(component, (((*(w)).shift) as i32));
            if ((*(wcd939x)).hph_pcm_enabled) != 0 {
                wcd939x_config_power_mode(component, event, (((*(w)).shift) as i32), hph_mode);
            }
            wcd939x_config_compander(component, event, (((*(w)).shift) as i32));
            wcd939x_config_xtalk(component, event, (((*(w)).shift) as i32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            wcd939x_config_xtalk(component, event, (((*(w)).shift) as i32));
            if ((*(wcd939x)).hph_pcm_enabled) != 0 {
                if ((((hph_mode) == ((1 as i32)))) || (((hph_mode) == ((6 as i32))))) {
                    snd_soc_component_update_bits(component, (((13569 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                } else {
                    snd_soc_component_update_bits(component, (((13569 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                }
            }
            wcd939x_enable_hph_pcm_index(component, event, (((*(w)).shift) as i32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wcd939x_config_xtalk(component, event, (((*(w)).shift) as i32));
            wcd939x_config_compander(component, event, (((*(w)).shift) as i32));
            if ((*(wcd939x)).hph_pcm_enabled) != 0 {
                wcd939x_config_power_mode(component, event, (((*(w)).shift) as i32), hph_mode);
            }
            wcd939x_rx_clk_disable(component);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1223
unsafe extern "C" fn wcd939x_config_2Vpk_mode(mut component: *mut snd_soc_component, mut wcd939x: *mut wcd939x_priv, mut mode_2vpk: i32) {
    let mut zl: u32 = (0 as u32);
    let mut zr: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    if (!((*(wcd939x)).in_2Vpk_mode)) {
        return;
    }
    rc = wcd_mbhc_get_impedance((((&raw mut (*((*(wcd939x)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc), (((&raw mut (zl))) as *mut u32), (((&raw mut (zr))) as *mut u32));
    if (rc) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_config_2Vpk_mode\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Unable to get impedance for 2Vpk mode\0".as_ptr()) as *const u8), ((b"wcd939x_config_2Vpk_mode\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    match ((mode_2vpk) as i128) {
        0 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((12595 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
            if ((zl) < ((((260 as i32)) as u32))) {
                snd_soc_component_update_bits(component, (((12595 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            } else {
                snd_soc_component_update_bits(component, (((12595 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((zl) >= ((((260 as i32)) as u32))) {
                snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                snd_soc_component_update_bits(component, (((12466 as i32)) as u32), (((15 as i32)) as u32), (((2 as i32)) as u32));
            } else {
                snd_soc_component_update_bits(component, (((12466 as i32)) as u32), (((15 as i32)) as u32), (((13 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((zl) >= ((((260 as i32)) as u32))) {
                snd_soc_component_update_bits(component, (((12595 as i32)) as u32), (((31 as i32)) as u32), (((2 as i32)) as u32));
                snd_soc_component_update_bits(component, (((12598 as i32)) as u32), (((31 as i32)) as u32), (((2 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
}

// source line 1271
unsafe extern "C" fn wcd939x_codec_hphl_dac_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
                snd_soc_component_update_bits(component, (((12505 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            }
            wcd939x_config_2Vpk_mode(component, wcd939x, (0 as i32));
            snd_soc_component_update_bits(component, (((13390 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((12608 as i32)) as u32), (((63 as i32)) as u32), (((29 as i32)) as u32));
            if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
                if (*(wcd939x)).comp1_enable {
                    snd_soc_component_update_bits(component, (((13332 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                    if (((!((*(wcd939x)).comp2_enable))) || ((((snd_soc_component_read(component, (((13332 as i32)) as u32))) & ((((1 as i32)) as u32)))) != 0)) {
                        usleep_range((((5000 as i32)) as u64), (((5010 as i32)) as u64));
                    }
                    snd_soc_component_update_bits(component, (((12602 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                } else {
                    snd_soc_component_update_bits(component, (((13332 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((12499 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
                }
            }
            if ((*(wcd939x)).hph_pcm_enabled) != 0 {
                snd_soc_component_update_bits(component, (((12602 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                snd_soc_component_write(component, (((12453 as i32)) as u32), (((235 as i32)) as u32));
                if (((*(wcd939x)).hph_mode) == ((((4 as i32)) as u32))) {
                    snd_soc_component_write(component, (((12613 as i32)) as u32), (((82 as i32)) as u32));
                } else {
                    snd_soc_component_write(component, (((12613 as i32)) as u32), (((100 as i32)) as u32));
                }
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((12608 as i32)) as u32), (((63 as i32)) as u32), (((1 as i32)) as u32));
            snd_soc_component_update_bits(component, (((13390 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1335
unsafe extern "C" fn wcd939x_codec_hphr_dac_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
                snd_soc_component_update_bits(component, (((12505 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            }
            wcd939x_config_2Vpk_mode(component, wcd939x, (0 as i32));
            snd_soc_component_update_bits(component, (((13390 as i32)) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((12609 as i32)) as u32), (((63 as i32)) as u32), (((29 as i32)) as u32));
            if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
                if (*(wcd939x)).comp1_enable {
                    snd_soc_component_update_bits(component, (((13332 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                    if (((!((*(wcd939x)).comp2_enable))) || ((((snd_soc_component_read(component, (((13332 as i32)) as u32))) & ((((2 as i32)) as u32)))) != 0)) {
                        usleep_range((((5000 as i32)) as u64), (((5010 as i32)) as u64));
                    }
                    snd_soc_component_update_bits(component, (((12602 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                } else {
                    snd_soc_component_update_bits(component, (((13332 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((12502 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
                }
            }
            if ((*(wcd939x)).hph_pcm_enabled) != 0 {
                snd_soc_component_write(component, (((12453 as i32)) as u32), (((235 as i32)) as u32));
                if (((*(wcd939x)).hph_mode) == ((((4 as i32)) as u32))) {
                    snd_soc_component_write(component, (((12613 as i32)) as u32), (((82 as i32)) as u32));
                } else {
                    snd_soc_component_write(component, (((12613 as i32)) as u32), (((100 as i32)) as u32));
                }
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((12609 as i32)) as u32), (((63 as i32)) as u32), (((1 as i32)) as u32));
            snd_soc_component_update_bits(component, (((13390 as i32)) as u32), (((8 as i32)) as u32), (0 as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1397
unsafe extern "C" fn wcd939x_codec_ear_dac_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((13391 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            snd_soc_component_update_bits(component, (((12524 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            usleep_range((((5000 as i32)) as u64), (((5010 as i32)) as u64));
            wcd_cls_h_fsm(component, (((&raw mut (*(wcd939x)).clsh_info)) as *mut wcd_clsh_cdc_info), (((1 as i32)) as u8), (((1 as i32)) as u8), (6 as i32));
            snd_soc_component_update_bits(component, (((12456 as i32)) as u32), (((240 as i32)) as u32), (((208 as i32)) as u32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((12524 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1432
unsafe extern "C" fn wcd939x_codec_enable_hphr_pa(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut ret: i32 = (0 as i32);
    let mut hph_mode: i32 = (((*(wcd939x)).hph_mode) as i32);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if (*(wcd939x)).ldoh {
                snd_soc_component_update_bits(component, (((12391 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
            }
            if ((*(wcd939x)).update_wcd_event).is_some() {
                (((*(wcd939x)).update_wcd_event).unwrap_unchecked())((*(wcd939x)).handle, (((1 as i32)) as u16), (((65537 as i32)) as u32));
            }
            ret = swr_slvdev_datapath_control((*(wcd939x)).rx_swr_dev, (*((*(wcd939x)).rx_swr_dev)).dev_num, ((1 as i32)) != 0);
            wcd_cls_h_fsm(component, (((&raw mut (*(wcd939x)).clsh_info)) as *mut wcd_clsh_cdc_info), (((1 as i32)) as u8), (((4 as i32)) as u8), hph_mode);
            wcd939x_config_2Vpk_mode(component, wcd939x, (1 as i32));
            if ((((((hph_mode) == ((2 as i32)))) || (((hph_mode) == ((4 as i32)))))) || (((hph_mode) == ((5 as i32))))) {
                if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
                    snd_soc_component_update_bits(component, (((12510 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                }
            }
            if ((hph_mode) == ((4 as i32))) {
                snd_soc_component_update_bits(component, (((12297 as i32)) as u32), (((12 as i32)) as u32), (0 as u32));
            }
            if ((*(((*((*(wcd939x)).mbhc)).wcd_mbhc).mbhc_cfg)).enable_usbc_analog) != 0 {
                wcd_usbss_audio_config(!((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)).is_null(), (0 as u32), ((wcd939x_get_usbss_hph_power_mode(hph_mode)) as u32));
            }
            snd_soc_component_update_bits(component, (((12456 as i32)) as u32), (((240 as i32)) as u32), (((208 as i32)) as u32));
            snd_soc_component_update_bits(component, (((12297 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            if ((((snd_soc_component_read(component, (((12297 as i32)) as u32))) & ((((48 as i32)) as u32)))) == ((((48 as i32)) as u32))) {
                usleep_range((((2500 as i32)) as u64), (((2600 as i32)) as u64));
            }
            set_bit((((6 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
                snd_soc_component_update_bits(component, (((13414 as i32)) as u32), (((7 as i32)) as u32), (((3 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                if (!((*(wcd939x)).comp2_enable)) {
                    usleep_range((((20000 as i32)) as u64), (((20100 as i32)) as u64));
                } else {
                    usleep_range((((7000 as i32)) as u64), (((7100 as i32)) as u64));
                }
                if ((((((hph_mode) == ((2 as i32)))) || (((hph_mode) == ((4 as i32)))))) || (((hph_mode) == ((5 as i32))))) {
                    if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
                        snd_soc_component_update_bits(component, (((12510 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                    }
                }
                clear_bit((((6 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            }
            snd_soc_component_update_bits(component, (((12602 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            if ((((((((hph_mode) == ((3 as i32)))) || (((hph_mode) == ((6 as i32)))))) || (((hph_mode) == ((7 as i32)))))) || (((hph_mode) == ((8 as i32))))) {
                snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            }
            if ((*(wcd939x)).update_wcd_event).is_some() {
                (((*(wcd939x)).update_wcd_event).unwrap_unchecked())((*(wcd939x)).handle, (((1 as i32)) as u16), (((65536 as i32)) as u32));
            }
            if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
                wcd_enable_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (12 as i32));
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((*(wcd939x)).update_wcd_event).is_some() {
                (((*(wcd939x)).update_wcd_event).unwrap_unchecked())((*(wcd939x)).handle, (((1 as i32)) as u16), (((65537 as i32)) as u32));
            }
            wcd_disable_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (12 as i32));
            if ((((*(wcd939x)).update_wcd_event).is_some()) && (((((*(wcd939x)).comp2_enable) as i32)) != 0)) {
                (((*(wcd939x)).update_wcd_event).unwrap_unchecked())((*(wcd939x)).handle, (((4 as i32)) as u16), (((65536 as i32)) as u32));
            }
            if (!((*(wcd939x)).comp2_enable)) {
                usleep_range((((20000 as i32)) as u64), (((20100 as i32)) as u64));
            } else {
                usleep_range((((7000 as i32)) as u64), (((7100 as i32)) as u64));
            }
            snd_soc_component_update_bits(component, (((12297 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
            blocking_notifier_call_chain((((&raw mut (*((*(wcd939x)).mbhc)).notifier)) as *mut blocking_notifier_head), (((14 as i32)) as u64), (((((&raw mut (*((*(wcd939x)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
            set_bit((((6 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                if (!((*(wcd939x)).comp2_enable)) {
                    usleep_range((((20000 as i32)) as u64), (((20100 as i32)) as u64));
                } else {
                    usleep_range((((7000 as i32)) as u64), (((7100 as i32)) as u64));
                }
                clear_bit((((6 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            }
            blocking_notifier_call_chain((((&raw mut (*((*(wcd939x)).mbhc)).notifier)) as *mut blocking_notifier_head), (((12 as i32)) as u64), (((((&raw mut (*((*(wcd939x)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
            snd_soc_component_update_bits(component, (((12297 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((13414 as i32)) as u32), (((7 as i32)) as u32), (0 as u32));
            if ((((((*(((*((*(wcd939x)).mbhc)).wcd_mbhc).mbhc_cfg)).enable_usbc_analog) != 0) && ((!((((snd_soc_component_read(component, (((12297 as i32)) as u32))) & ((((192 as i32)) as u32)))) != 0))))) && ((((*(wcd939x)).adc_count) == ((0 as i32))))) {
                wcd_usbss_audio_config(!((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)).is_null(), (0 as u32), (((1 as i32)) as u32));
            }
            wcd_cls_h_fsm(component, (((&raw mut (*(wcd939x)).clsh_info)) as *mut wcd_clsh_cdc_info), (((2 as i32)) as u8), (((4 as i32)) as u8), hph_mode);
            if (*(wcd939x)).ldoh {
                snd_soc_component_update_bits(component, (((12391 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 1590
unsafe extern "C" fn wcd939x_codec_enable_hphl_pa(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut ret: i32 = (0 as i32);
    let mut hph_mode: i32 = (((*(wcd939x)).hph_mode) as i32);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if (*(wcd939x)).ldoh {
                snd_soc_component_update_bits(component, (((12391 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
            }
            if ((*(wcd939x)).update_wcd_event).is_some() {
                (((*(wcd939x)).update_wcd_event).unwrap_unchecked())((*(wcd939x)).handle, (((1 as i32)) as u16), (((1 as i32)) as u32));
            }
            ret = swr_slvdev_datapath_control((*(wcd939x)).rx_swr_dev, (*((*(wcd939x)).rx_swr_dev)).dev_num, ((1 as i32)) != 0);
            wcd_cls_h_fsm(component, (((&raw mut (*(wcd939x)).clsh_info)) as *mut wcd_clsh_cdc_info), (((1 as i32)) as u8), (((2 as i32)) as u8), hph_mode);
            wcd939x_config_2Vpk_mode(component, wcd939x, (1 as i32));
            if ((((((hph_mode) == ((2 as i32)))) || (((hph_mode) == ((4 as i32)))))) || (((hph_mode) == ((5 as i32))))) {
                if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
                    snd_soc_component_update_bits(component, (((12510 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                }
            }
            if ((hph_mode) == ((4 as i32))) {
                snd_soc_component_update_bits(component, (((12297 as i32)) as u32), (((12 as i32)) as u32), (0 as u32));
            }
            if ((*(((*((*(wcd939x)).mbhc)).wcd_mbhc).mbhc_cfg)).enable_usbc_analog) != 0 {
                wcd_usbss_audio_config(!((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)).is_null(), (0 as u32), ((wcd939x_get_usbss_hph_power_mode(hph_mode)) as u32));
            }
            snd_soc_component_update_bits(component, (((12456 as i32)) as u32), (((240 as i32)) as u32), (((208 as i32)) as u32));
            snd_soc_component_update_bits(component, (((12297 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            if ((((snd_soc_component_read(component, (((12297 as i32)) as u32))) & ((((48 as i32)) as u32)))) == ((((48 as i32)) as u32))) {
                usleep_range((((2500 as i32)) as u64), (((2600 as i32)) as u64));
            }
            set_bit((((6 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
                snd_soc_component_update_bits(component, (((13413 as i32)) as u32), (((7 as i32)) as u32), (((3 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                if (!((*(wcd939x)).comp1_enable)) {
                    usleep_range((((20000 as i32)) as u64), (((20100 as i32)) as u64));
                } else {
                    usleep_range((((7000 as i32)) as u64), (((7100 as i32)) as u64));
                }
                if ((((((hph_mode) == ((2 as i32)))) || (((hph_mode) == ((4 as i32)))))) || (((hph_mode) == ((5 as i32))))) {
                    if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
                        snd_soc_component_update_bits(component, (((12510 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                    }
                }
                clear_bit((((6 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            }
            snd_soc_component_update_bits(component, (((12602 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            if ((((((((hph_mode) == ((3 as i32)))) || (((hph_mode) == ((6 as i32)))))) || (((hph_mode) == ((7 as i32)))))) || (((hph_mode) == ((8 as i32))))) {
                snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            }
            if ((*(wcd939x)).update_wcd_event).is_some() {
                (((*(wcd939x)).update_wcd_event).unwrap_unchecked())((*(wcd939x)).handle, (((1 as i32)) as u16), (0 as u32));
            }
            if (!(((*(wcd939x)).hph_pcm_enabled) != 0)) {
                wcd_enable_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (11 as i32));
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if ((*(wcd939x)).update_wcd_event).is_some() {
                (((*(wcd939x)).update_wcd_event).unwrap_unchecked())((*(wcd939x)).handle, (((1 as i32)) as u16), (((1 as i32)) as u32));
            }
            wcd_disable_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (11 as i32));
            if ((((*(wcd939x)).update_wcd_event).is_some()) && (((((*(wcd939x)).comp1_enable) as i32)) != 0)) {
                (((*(wcd939x)).update_wcd_event).unwrap_unchecked())((*(wcd939x)).handle, (((4 as i32)) as u16), (0 as u32));
            }
            if (!((*(wcd939x)).comp1_enable)) {
                usleep_range((((20000 as i32)) as u64), (((20100 as i32)) as u64));
            } else {
                usleep_range((((7000 as i32)) as u64), (((7100 as i32)) as u64));
            }
            snd_soc_component_update_bits(component, (((12297 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            blocking_notifier_call_chain((((&raw mut (*((*(wcd939x)).mbhc)).notifier)) as *mut blocking_notifier_head), (((13 as i32)) as u64), (((((&raw mut (*((*(wcd939x)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
            set_bit((((6 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                if (!((*(wcd939x)).comp1_enable)) {
                    usleep_range((((21000 as i32)) as u64), (((21100 as i32)) as u64));
                } else {
                    usleep_range((((7000 as i32)) as u64), (((7100 as i32)) as u64));
                }
                clear_bit((((6 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            }
            blocking_notifier_call_chain((((&raw mut (*((*(wcd939x)).mbhc)).notifier)) as *mut blocking_notifier_head), (((10 as i32)) as u64), (((((&raw mut (*((*(wcd939x)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
            snd_soc_component_update_bits(component, (((12297 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((13413 as i32)) as u32), (((7 as i32)) as u32), (0 as u32));
            if ((((((*(((*((*(wcd939x)).mbhc)).wcd_mbhc).mbhc_cfg)).enable_usbc_analog) != 0) && ((!((((snd_soc_component_read(component, (((12297 as i32)) as u32))) & ((((192 as i32)) as u32)))) != 0))))) && ((((*(wcd939x)).adc_count) == ((0 as i32))))) {
                wcd_usbss_audio_config(!((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)).is_null(), (0 as u32), (((1 as i32)) as u32));
            }
            wcd_cls_h_fsm(component, (((&raw mut (*(wcd939x)).clsh_info)) as *mut wcd_clsh_cdc_info), (((2 as i32)) as u8), (((2 as i32)) as u8), hph_mode);
            if (*(wcd939x)).ldoh {
                snd_soc_component_update_bits(component, (((12391 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 1747
unsafe extern "C" fn wcd939x_codec_enable_ear_pa(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut ret: i32 = (0 as i32);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            ret = swr_slvdev_datapath_control((*(wcd939x)).rx_swr_dev, (*((*(wcd939x)).rx_swr_dev)).dev_num, ((1 as i32)) != 0);
            snd_soc_component_update_bits(component, (((13413 as i32)) as u32), (((7 as i32)) as u32), (((3 as i32)) as u32));
            snd_soc_component_update_bits(component, (((12296 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            snd_soc_component_update_bits(component, (((12299 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            usleep_range((((6000 as i32)) as u64), (((6010 as i32)) as u64));
            if ((*(wcd939x)).update_wcd_event).is_some() {
                (((*(wcd939x)).update_wcd_event).unwrap_unchecked())((*(wcd939x)).handle, (((1 as i32)) as u16), (((131072 as i32)) as u32));
            }
            wcd_enable_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (13 as i32));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            wcd_disable_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (13 as i32));
            if ((*(wcd939x)).update_wcd_event).is_some() {
                (((*(wcd939x)).update_wcd_event).unwrap_unchecked())((*(wcd939x)).handle, (((1 as i32)) as u16), (((131073 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((12299 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            usleep_range((((7000 as i32)) as u64), (((7010 as i32)) as u64));
            snd_soc_component_update_bits(component, (((13413 as i32)) as u32), (((7 as i32)) as u32), (0 as u32));
            wcd_cls_h_fsm(component, (((&raw mut (*(wcd939x)).clsh_info)) as *mut wcd_clsh_cdc_info), (((2 as i32)) as u8), (((1 as i32)) as u8), (6 as i32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 1808
unsafe extern "C" fn wcd939x_clsh_dummy(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut ret: i32 = (0 as i32);
    {  };
    if (((event) & ((12 as i32)))) != 0 {
        ret = swr_slvdev_datapath_control((*(wcd939x)).rx_swr_dev, (*((*(wcd939x)).rx_swr_dev)).dev_num, ((0 as i32)) != 0);
    }
    return ret;
}

// source line 1828
unsafe extern "C" fn wcd939x_enable_clsh(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut mode: i32 = (((*(wcd939x)).hph_mode) as i32);
    let mut ret: i32 = (0 as i32);
    {  };
    if ((((((((mode) == ((4 as i32)))) || (((mode) == ((5 as i32)))))) || (((mode) == ((1 as i32)))))) || (((mode) == ((2 as i32))))) {
        wcd939x_rx_connect_port(component, (((18 as i32)) as u8), ((((event) & ((3 as i32)))) as u8));
    }
    if (((event) & ((12 as i32)))) != 0 {
        ret = swr_slvdev_datapath_control((*(wcd939x)).rx_swr_dev, (*((*(wcd939x)).rx_swr_dev)).dev_num, ((0 as i32)) != 0);
    }
    return ret;
}

// source line 1854
unsafe extern "C" fn wcd939x_enable_rx1(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if ((*(wcd939x)).hph_pcm_enabled) != 0 {
                wcd939x_rx_connect_port(component, (((59 as i32)) as u8), (((1 as i32)) as u8));
            } else {
                wcd939x_rx_connect_port(component, (((14 as i32)) as u8), (((1 as i32)) as u8));
                if (*(wcd939x)).comp1_enable {
                    wcd939x_rx_connect_port(component, (((16 as i32)) as u8), (((1 as i32)) as u8));
                }
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if ((*(wcd939x)).hph_pcm_enabled) != 0 {
                wcd939x_rx_connect_port(component, (((59 as i32)) as u8), (0 as u8));
            } else {
                wcd939x_rx_connect_port(component, (((14 as i32)) as u8), (0 as u8));
                if (*(wcd939x)).comp1_enable {
                    wcd939x_rx_connect_port(component, (((16 as i32)) as u8), (0 as u8));
                }
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1889
unsafe extern "C" fn wcd939x_enable_rx2(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if ((*(wcd939x)).hph_pcm_enabled) != 0 {
                wcd939x_rx_connect_port(component, (((60 as i32)) as u8), (((1 as i32)) as u8));
            } else {
                wcd939x_rx_connect_port(component, (((15 as i32)) as u8), (((1 as i32)) as u8));
                if (*(wcd939x)).comp2_enable {
                    wcd939x_rx_connect_port(component, (((17 as i32)) as u8), (((1 as i32)) as u8));
                }
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if ((*(wcd939x)).hph_pcm_enabled) != 0 {
                wcd939x_rx_connect_port(component, (((60 as i32)) as u8), (0 as u8));
            } else {
                wcd939x_rx_connect_port(component, (((15 as i32)) as u8), (0 as u8));
                if (*(wcd939x)).comp2_enable {
                    wcd939x_rx_connect_port(component, (((17 as i32)) as u8), (0 as u8));
                }
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1923
unsafe extern "C" fn wcd939x_enable_rx3(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wcd939x_rx_connect_port(component, (((19 as i32)) as u8), (((1 as i32)) as u8));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wcd939x_rx_connect_port(component, (((19 as i32)) as u8), (0 as u8));
            usleep_range((((6000 as i32)) as u64), (((6010 as i32)) as u64));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1947
unsafe extern "C" fn wcd939x_codec_enable_dmic(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut dmic_clk_reg: u16 = 0 as u16;
    let mut dmic_clk_en_reg: u16 = 0 as u16;
    let mut dmic_clk_cnt: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut dmic_ctl_shift: u8 = (0 as u8);
    let mut dmic_clk_shift: u8 = (0 as u8);
    let mut dmic_clk_mask: u8 = (0 as u8);
    let mut dmic2_left_en: u16 = (0 as u16);
    let mut ret: i32 = (0 as i32);
    {  };
    let __kf_sw_s_1: usize = match (((((*(w)).shift) as i32)) as i128) {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        5 => 5,
        6 => 6,
        7 => 7,
        _ => 8,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 1 {
            dmic_clk_cnt = (((&raw mut (*(wcd939x)).dmic_0_1_clk_cnt)) as *mut i32);
            dmic_clk_reg = (((13410 as i32)) as u16);
            dmic_clk_en_reg = (((13404 as i32)) as u16);
            dmic_clk_mask = (((15 as i32)) as u8);
            dmic_clk_shift = (0 as u8);
            dmic_ctl_shift = (0 as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            dmic2_left_en = (((13405 as i32)) as u16);
        }
        if __kf_sw_s_1 <= 3 {
            dmic_clk_cnt = (((&raw mut (*(wcd939x)).dmic_2_3_clk_cnt)) as *mut i32);
            dmic_clk_reg = (((13410 as i32)) as u16);
            dmic_clk_en_reg = (((13405 as i32)) as u16);
            dmic_clk_mask = (((240 as i32)) as u8);
            dmic_clk_shift = (((4 as i32)) as u8);
            dmic_ctl_shift = (((1 as i32)) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            dmic_clk_cnt = (((&raw mut (*(wcd939x)).dmic_4_5_clk_cnt)) as *mut i32);
            dmic_clk_reg = (((13411 as i32)) as u16);
            dmic_clk_en_reg = (((13406 as i32)) as u16);
            dmic_clk_mask = (((15 as i32)) as u8);
            dmic_clk_shift = (0 as u8);
            dmic_ctl_shift = (((2 as i32)) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 7 {
            dmic_clk_cnt = (((&raw mut (*(wcd939x)).dmic_6_7_clk_cnt)) as *mut i32);
            dmic_clk_reg = (((13411 as i32)) as u16);
            dmic_clk_en_reg = (((13407 as i32)) as u16);
            dmic_clk_mask = (((240 as i32)) as u8);
            dmic_clk_shift = (((4 as i32)) as u8);
            dmic_ctl_shift = (((3 as i32)) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 8 {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_codec_enable_dmic\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid DMIC Selection\n\0".as_ptr()) as *const u8), ((b"wcd939x_codec_enable_dmic\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_2: {
            snd_soc_component_update_bits(component, (((13402 as i32)) as u32), (((((1 as i32)) << ((((dmic_ctl_shift) as i32)) as u32))) as u32), (0 as u32));
            usleep_range((((250 as i32)) as u64), (((260 as i32)) as u64));
            if (dmic2_left_en) != 0 {
                snd_soc_component_update_bits(component, ((dmic2_left_en) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
            }
            snd_soc_component_update_bits(component, ((dmic_clk_reg) as u32), ((dmic_clk_mask) as u32), (((((3 as i32)) << ((((dmic_clk_shift) as i32)) as u32))) as u32));
            snd_soc_component_update_bits(component, ((dmic_clk_en_reg) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
            snd_soc_component_update_bits(component, (((13403 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            snd_soc_component_update_bits(component, (((13403 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
            ret = swr_slvdev_datapath_control((*(wcd939x)).tx_swr_dev, (*((*(wcd939x)).tx_swr_dev)).dev_num, ((1 as i32)) != 0);
            break '__kf_sw_2;
        },
        8 => '__kf_sw_2: {
            wcd939x_tx_connect_port(component, (((((34 as i32)).wrapping_add((((*(w)).shift) as i32)))) as u8), (0 as i32), (0 as u8));
            snd_soc_component_update_bits(component, (((13402 as i32)) as u32), (((((1 as i32)) << ((((dmic_ctl_shift) as i32)) as u32))) as u32), (((((1 as i32)) << ((((dmic_ctl_shift) as i32)) as u32))) as u32));
            if (dmic2_left_en) != 0 {
                snd_soc_component_update_bits(component, ((dmic2_left_en) as u32), (((128 as i32)) as u32), (0 as u32));
            }
            snd_soc_component_update_bits(component, ((dmic_clk_en_reg) as u32), (((8 as i32)) as u32), (0 as u32));
            break '__kf_sw_2;
        },
        _ => {}
    }
    return ret;
}

// source line 2060
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_get_micb_vout_ctl_val(mut micb_mv: u32) -> i32 {
    if ((((micb_mv) < ((((1000 as i32)) as u32)))) || (((micb_mv) > ((((2850 as i32)) as u32))))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_get_micb_vout_ctl_val\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: unsupported micbias voltage\n\0".as_ptr()) as *const u8), ((b"wcd939x_get_micb_vout_ctl_val\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (({ let __a: u32 = ((micb_mv).wrapping_sub((((1000 as i32)) as u32))); let __b: u32 = (((50 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
}

// source line 2080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_mbhc_micb_adjust_voltage(mut component: *mut snd_soc_component, mut req_volt: i32, mut micb_num: i32) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut cur_vout_ctl: i32 = 0 as i32;
    let mut req_vout_ctl: i32 = 0 as i32;
    let mut micb_reg: i32 = 0 as i32;
    let mut micb_val: i32 = 0 as i32;
    let mut micb_en: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
        ret = (0 as i32);
        match ((micb_num) as i128) {
            1 => '__kf_sw_1: {
                micb_reg = (12322 as i32);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                micb_reg = (12323 as i32);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                micb_reg = (12325 as i32);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                micb_reg = (12326 as i32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                return ((22 as i32)).wrapping_neg();
            },
        }
        mutex_lock((((&raw mut (*(wcd939x)).micb_lock)) as *mut mutex));
        micb_val = ((snd_soc_component_read(component, ((micb_reg) as u32))) as i32);
        micb_en = ((((micb_val) & ((192 as i32)))) >> (((6 as i32)) as u32));
        cur_vout_ctl = ((micb_val) & ((63 as i32)));
        req_vout_ctl = wcd939x_get_micb_vout_ctl_val(((req_volt) as u32));
        if ((req_vout_ctl) < ((0 as i32))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if ((cur_vout_ctl) == (req_vout_ctl)) {
            ret = (0 as i32);
            break '__lbl_exit;
        }
        {  };
        if ((micb_en) == ((1 as i32))) {
            snd_soc_component_update_bits(component, ((micb_reg) as u32), (((192 as i32)) as u32), (((128 as i32)) as u32));
        }
        snd_soc_component_update_bits(component, ((micb_reg) as u32), (((63 as i32)) as u32), ((req_vout_ctl) as u32));
        if ((micb_en) == ((1 as i32))) {
            snd_soc_component_update_bits(component, ((micb_reg) as u32), (((192 as i32)) as u32), (((64 as i32)) as u32));
            usleep_range((((2000 as i32)) as u64), (((2100 as i32)) as u64));
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(wcd939x)).micb_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2151
unsafe extern "C" fn wcd939x_tx_swr_ctrl(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut ret: i32 = (0 as i32);
    let mut bank: i32 = (0 as i32);
    let mut mode: u8 = (0 as u8);
    let mut i: i32 = (0 as i32);
    let mut rate: i32 = (0 as i32);
    bank = (if (wcd939x_swr_slv_get_current_bank((*(wcd939x)).tx_swr_dev, (*((*(wcd939x)).tx_swr_dev)).dev_num)) != 0 { (0 as i32) } else { (1 as i32) });
    if !(strnstr((*(w)).name, ((b"ADC\0".as_ptr()) as *const u8), (4u64))).is_null() {
        rate = wcd939x_get_clk_rate((((*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset(((*(w)).shift) as isize))) as i32));
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if !(strnstr((*(w)).name, ((b"ADC\0".as_ptr()) as *const u8), (4u64))).is_null() {
                if (((((((*(w)).shift) as i32)) == ((1 as i32)))) && (((((((snd_soc_component_read(component, (((12583 as i32)) as u32))) & ((((56 as i32)) as u32)))) >> (((3 as i32)) as u32))) == ((((2 as i32)) as u32))))) {
                    if (!((*(wcd939x)).bcs_dis)) {
                        wcd939x_tx_connect_port(component, (((29 as i32)) as u8), (4800000 as i32), (((1 as i32)) as u8));
                        set_bit((((7 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                    }
                }
                set_bit((((*(w)).shift) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                wcd939x_tx_connect_port(component, (((((((*(w)).shift) as i32)).wrapping_add((30 as i32)))) as u8), rate, (((1 as i32)) as u8));
            } else {
                wcd939x_tx_connect_port(component, (((((((*(w)).shift) as i32)).wrapping_add((34 as i32)))) as u8), (2400000 as i32), (((1 as i32)) as u8));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if !(strnstr((*(w)).name, ((b"ADC\0".as_ptr()) as *const u8), (4u64))).is_null() {
                if !(strnstr((*(w)).name, ((b"ADC1\0".as_ptr()) as *const u8), (5u64))).is_null() {
                    clear_bit((0 as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                    clear_bit((((9 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                } else {
                    if !(strnstr((*(w)).name, ((b"ADC2\0".as_ptr()) as *const u8), (5u64))).is_null() {
                        clear_bit((((1 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                        clear_bit((((10 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                    } else {
                        if !(strnstr((*(w)).name, ((b"ADC3\0".as_ptr()) as *const u8), (5u64))).is_null() {
                            clear_bit((((2 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                            clear_bit((((11 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                        } else {
                            if !(strnstr((*(w)).name, ((b"ADC4\0".as_ptr()) as *const u8), (5u64))).is_null() {
                                clear_bit((((3 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                                clear_bit((((12 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                            }
                        }
                    }
                }
            }
            if !(strnstr((*(w)).name, ((b"ADC\0".as_ptr()) as *const u8), (4u64))).is_null() {
                if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    { let __old = mode; let __nv = (__old | ((((((*((((&raw mut (tx_mode_bit))) as *mut u8)).wrapping_offset(((*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))) as i32)) as u8))); mode = __nv; __nv };
                }
                if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    { let __old = mode; let __nv = (__old | ((((((*((((&raw mut (tx_mode_bit))) as *mut u8)).wrapping_offset(((*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))) as i32)) as u8))); mode = __nv; __nv };
                }
                if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    { let __old = mode; let __nv = (__old | ((((((*((((&raw mut (tx_mode_bit))) as *mut u8)).wrapping_offset(((*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as isize))) as i32)) as u8))); mode = __nv; __nv };
                }
                if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    { let __old = mode; let __nv = (__old | ((((((*((((&raw mut (tx_mode_bit))) as *mut u8)).wrapping_offset(((*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as isize))) as i32)) as u8))); mode = __nv; __nv };
                }
                if ((((mode) as i32)) != ((0 as i32))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((6 as i32)))) { break '__kf_loop_2; }
                            if (((((mode) as i32)) & ((((1 as i32)) << ((i) as u32))))) != 0 {
                                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                                break '__kf_loop_2;
                            }
                        }
                    }
                }
                rate = wcd939x_get_clk_rate(i);
                if ((*(wcd939x)).adc_count) != 0 {
                    rate = (((*(wcd939x)).adc_count).wrapping_mul(rate));
                    if ((rate) > ((9600000 as i32))) {
                        rate = (9600000 as i32);
                    }
                }
                wcd939x_set_swr_clk_rate(component, rate, bank);
            }
            ret = swr_slvdev_datapath_control((*(wcd939x)).tx_swr_dev, (*((*(wcd939x)).tx_swr_dev)).dev_num, ((0 as i32)) != 0);
            if !(strnstr((*(w)).name, ((b"ADC\0".as_ptr()) as *const u8), (4u64))).is_null() {
                wcd939x_set_swr_clk_rate(component, rate, (((!((bank) != 0))) as i32));
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 2252
unsafe extern "C" fn wcd939x_get_adc_mode(mut val: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((val) as i128) {
        0 => '__kf_sw_1: {
            ret = (3 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = (1 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = (2 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = (3 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = (5 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ret = (9 as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = (11 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_get_adc_mode\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: invalid ADC mode value %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_get_adc_mode\0".as_ptr()) as *const u8), val) };
}
 };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_tx_channel_config(mut component: *mut snd_soc_component, mut channel: i32, mut mode: i32) -> i32 {
    let mut reg: i32 = (12303 as i32);
    let mut mask: i32 = (0 as i32);
    let mut val: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    match ((channel) as i128) {
        0 => '__kf_sw_1: {
            reg = (12303 as i32);
            mask = (64 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            reg = (12303 as i32);
            mask = (32 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            reg = (12305 as i32);
            mask = (64 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            reg = (12305 as i32);
            mask = (32 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_tx_channel_config\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid channel num %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_tx_channel_config\0".as_ptr()) as *const u8), channel) };
}
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (!((mode) != 0)) {
        val = (0 as i32);
    } else {
        val = mask;
    }
    if (!((ret) != 0)) {
        snd_soc_component_update_bits(component, ((reg) as u32), ((mask) as u32), ((val) as u32));
    }
    return ret;
}

// source line 2326
unsafe extern "C" fn wcd939x_codec_enable_adc(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut clk_rate: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut mode: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut bank: i32 = (0 as i32);
    {  };
    bank = (if (wcd939x_swr_slv_get_current_bank((*(wcd939x)).tx_swr_dev, (*((*(wcd939x)).tx_swr_dev)).dev_num)) != 0 { (0 as i32) } else { (1 as i32) });
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(wcd939x)).adc_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                { let __old = mode; let __nv = (__old | ((((*((((&raw mut (tx_mode_bit))) as *mut u8)).wrapping_offset(((*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as isize))) as i32))); mode = __nv; __nv };
            }
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                { let __old = mode; let __nv = (__old | ((((*((((&raw mut (tx_mode_bit))) as *mut u8)).wrapping_offset(((*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as isize))) as i32))); mode = __nv; __nv };
            }
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                { let __old = mode; let __nv = (__old | ((((*((((&raw mut (tx_mode_bit))) as *mut u8)).wrapping_offset(((*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as isize))) as i32))); mode = __nv; __nv };
            }
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                { let __old = mode; let __nv = (__old | ((((*((((&raw mut (tx_mode_bit))) as *mut u8)).wrapping_offset(((*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as isize))) as i32))); mode = __nv; __nv };
            }
            if ((mode) != ((0 as i32))) {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((6 as i32)))) { break '__kf_loop_2; }
                        if (((mode) & ((((1 as i32)) << ((i) as u32))))) != 0 {
                            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                            break '__kf_loop_2;
                        }
                    }
                }
            }
            clk_rate = wcd939x_get_clk_rate(i);
            clk_rate = (((*(wcd939x)).adc_count).wrapping_mul(clk_rate));
            if ((clk_rate) > ((9600000 as i32))) {
                clk_rate = (9600000 as i32);
            }
            wcd939x_set_swr_clk_rate(component, clk_rate, bank);
            ret = swr_slvdev_datapath_control((*(wcd939x)).tx_swr_dev, (*((*(wcd939x)).tx_swr_dev)).dev_num, ((1 as i32)) != 0);
            wcd939x_set_swr_clk_rate(component, clk_rate, (((!((bank) != 0))) as i32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(wcd939x)).adc_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((*(wcd939x)).adc_count) < ((0 as i32))) {
                (*(wcd939x)).adc_count = (0 as i32);
            }
            wcd939x_tx_connect_port(component, (((((30 as i32)).wrapping_add((((*(w)).shift) as i32)))) as u8), (0 as i32), (0 as u8));
            if (((((((((*(w)).shift) as i32)).wrapping_add((30 as i32)))) == ((31 as i32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                wcd939x_tx_connect_port(component, (((29 as i32)) as u8), (0 as i32), (0 as u8));
                clear_bit((((7 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 2393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_disable_bcs_before_slow_insert(mut component: *mut snd_soc_component, mut bcs_disable: bool) {
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if ((*(wcd939x)).update_wcd_event).is_some() {
        if bcs_disable {
            (((*(wcd939x)).update_wcd_event).unwrap_unchecked())((*(wcd939x)).handle, (((5 as i32)) as u16), (0 as u32));
        } else {
            (((*(wcd939x)).update_wcd_event).unwrap_unchecked())((*(wcd939x)).handle, (((5 as i32)) as u16), (((1 as i32)) as u32));
        }
    }
}

// source line 2408
unsafe extern "C" fn wcd939x_enable_req(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut ret: i32 = (0 as i32);
    let mut mode: u8 = (0 as u8);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
            snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            snd_soc_component_update_bits(component, (((13399 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            snd_soc_component_update_bits(component, (((13399 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            ret = wcd939x_tx_channel_config(component, (((*(w)).shift) as i32), (1 as i32));
            mode = ((wcd939x_get_adc_mode((((*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset(((*(w)).shift) as isize))) as i32))) as u8);
            if ((((mode) as i32)) < ((0 as i32))) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_enable_req\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_info((((*(component)).dev) as *const device), ((b"%s: invalid mode, setting to normal mode\n\0".as_ptr()) as *const u8), ((b"wcd939x_enable_req\0".as_ptr()) as *const u8));
 };
                    }
                }
                mode = (((3 as i32)) as u8);
            }
            match (((((*(w)).shift) as i32)) as i128) {
                0 => '__kf_sw_2: {
                    snd_soc_component_update_bits(component, (((13328 as i32)) as u32), (((15 as i32)) as u32), ((mode) as u32));
                    snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    if ((*(((*((*(wcd939x)).mbhc)).wcd_mbhc).mbhc_cfg)).enable_usbc_analog) != 0 {
                        wcd_usbss_audio_config(!((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)).is_null(), (0 as u32), (((4 as i32)) as u32));
                    }
                    snd_soc_component_update_bits(component, (((13328 as i32)) as u32), (((240 as i32)) as u32), ((((((mode) as i32)) << (((4 as i32)) as u32))) as u32));
                    snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    snd_soc_component_update_bits(component, (((13329 as i32)) as u32), (((15 as i32)) as u32), ((mode) as u32));
                    snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    snd_soc_component_update_bits(component, (((13329 as i32)) as u32), (((240 as i32)) as u32), ((((((mode) as i32)) << (((4 as i32)) as u32))) as u32));
                    snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            { let __old = ret; let __nv = (__old | (wcd939x_tx_channel_config(component, (((*(w)).shift) as i32), (0 as i32)))); ret = __nv; __nv };
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            match (((((*(w)).shift) as i32)) as i128) {
                0 => '__kf_sw_3: {
                    snd_soc_component_update_bits(component, (((13328 as i32)) as u32), (((15 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
                    break '__kf_sw_3;
                },
                1 => '__kf_sw_3: {
                    snd_soc_component_update_bits(component, (((13328 as i32)) as u32), (((240 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
                    break '__kf_sw_3;
                },
                2 => '__kf_sw_3: {
                    snd_soc_component_update_bits(component, (((13329 as i32)) as u32), (((15 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
                    break '__kf_sw_3;
                },
                3 => '__kf_sw_3: {
                    snd_soc_component_update_bits(component, (((13329 as i32)) as u32), (((240 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    break '__kf_sw_3;
                },
            }
            if (((*(wcd939x)).adc_count) == ((0 as i32))) {
                snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
                snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((8 as i32)) as u32), (0 as u32));
                if ((((((*(((*((*(wcd939x)).mbhc)).wcd_mbhc).mbhc_cfg)).enable_usbc_analog) != 0) && ((!((((snd_soc_component_read(component, (((12297 as i32)) as u32))) & ((((192 as i32)) as u32)))) != 0))))) && ((((*(wcd939x)).adc_count) == ((0 as i32))))) {
                    wcd_usbss_audio_config(!((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)).is_null(), (0 as u32), (((1 as i32)) as u32));
                }
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 2526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_micb_external_event(mut dev: *mut device, mut micb_num: i32, mut req: bool) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut ret: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((micb_num) <= ((0 as i32)))) || (((micb_num) > ((4 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if req {
        wcd939x_wakeup(((wcd939x) as *mut core::ffi::c_void), ((1 as i32)) != 0);
        ret = wcd939x_micbias_control((*(wcd939x)).component, micb_num, (2 as i32), ((0 as i32)) != 0);
        wcd939x_wakeup(((wcd939x) as *mut core::ffi::c_void), ((0 as i32)) != 0);
    } else {
        wcd939x_wakeup(((wcd939x) as *mut core::ffi::c_void), ((1 as i32)) != 0);
        ret = wcd939x_micbias_control((*(wcd939x)).component, micb_num, (3 as i32), ((0 as i32)) != 0);
        wcd939x_wakeup(((wcd939x) as *mut core::ffi::c_void), ((0 as i32)) != 0);
    }
    return ret;
}

// source line 2554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_micbias_control(mut component: *mut snd_soc_component, mut micb_num: i32, mut req: i32, mut is_dapm: bool) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut micb_index: i32 = 0 as i32;
    let mut micb_reg: u16 = 0 as u16;
    let mut pre_off_event: i32 = 0 as i32;
    let mut post_off_event: i32 = 0 as i32;
    let mut post_on_event: i32 = 0 as i32;
    let mut post_dapm_off: i32 = 0 as i32;
    let mut post_dapm_on: i32 = 0 as i32;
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
    '__lbl_done: {
        wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
        micb_index = ((micb_num).wrapping_sub((1 as i32)));
        pre_off_event = (0 as i32);
        post_off_event = (0 as i32);
        post_on_event = (0 as i32);
        post_dapm_off = (0 as i32);
        post_dapm_on = (0 as i32);
        ret = (0 as i32);
        if ((((micb_index) < ((0 as i32)))) || (((micb_index) > ((3 as i32))))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_micbias_control\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid micbias index, micb_ind:%d\n\0".as_ptr()) as *const u8), ((b"wcd939x_micbias_control\0".as_ptr()) as *const u8), micb_index);
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv)) == (wcd939x)) {
            {
                if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"wcd939x_micbias_control\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: wcd939x private data is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_micbias_control\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        match ((micb_num) as i128) {
            1 => '__kf_sw_1: {
                micb_reg = (((12322 as i32)) as u16);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                micb_reg = (((12323 as i32)) as u16);
                pre_off_event = (1 as i32);
                post_off_event = (2 as i32);
                post_on_event = (4 as i32);
                post_dapm_on = (8 as i32);
                post_dapm_off = (6 as i32);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                micb_reg = (((12325 as i32)) as u16);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                micb_reg = (((12326 as i32)) as u16);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"wcd939x_micbias_control\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid micbias number: %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_micbias_control\0".as_ptr()) as *const u8), micb_num);
 };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            },
        }
        mutex_lock((((&raw mut (*(wcd939x)).micb_lock)) as *mut mutex));
        match ((req) as i128) {
            0 => '__kf_sw_2: {
                if (!((*(wcd939x)).dev_up)) {
                    {  };
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_done;
                }
                { let __lp = ((((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (((((*((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((1 as i32)))) && ((((*((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32))))) {
                    snd_soc_component_update_bits(component, ((micb_reg) as u32), (((192 as i32)) as u32), (((128 as i32)) as u32));
                }
                break '__kf_sw_2;
            },
            1 => '__kf_sw_2: {
                if (((*((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) > ((0 as i32))) {
                    { let __lp = ((((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                if (!((*(wcd939x)).dev_up)) {
                    {  };
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_done;
                }
                if (((((*((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32)))) && ((((*((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32))))) {
                    snd_soc_component_update_bits(component, ((micb_reg) as u32), (((192 as i32)) as u32), (0 as u32));
                }
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                if (!((*(wcd939x)).dev_up)) {
                    {  };
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_done;
                }
                { let __lp = ((((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (((*((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((1 as i32))) {
                    snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((13321 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((13320 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((13335 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((12396 as i32)) as u32), (((7 as i32)) as u32), (((1 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((12399 as i32)) as u32), (((7 as i32)) as u32), (((1 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((12402 as i32)) as u32), (((7 as i32)) as u32), (((1 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((12405 as i32)) as u32), (((7 as i32)) as u32), (((1 as i32)) as u32));
                    snd_soc_component_update_bits(component, ((micb_reg) as u32), (((192 as i32)) as u32), (((64 as i32)) as u32));
                    if (post_on_event) != 0 {
                        blocking_notifier_call_chain((((&raw mut (*((*(wcd939x)).mbhc)).notifier)) as *mut blocking_notifier_head), ((post_on_event) as u64), (((((&raw mut (*((*(wcd939x)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
                    }
                }
                if (((((((is_dapm) as i32)) != 0) && ((post_dapm_on) != 0))) && (!((*(wcd939x)).mbhc).is_null())) {
                    blocking_notifier_call_chain((((&raw mut (*((*(wcd939x)).mbhc)).notifier)) as *mut blocking_notifier_head), ((post_dapm_on) as u64), (((((&raw mut (*((*(wcd939x)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
                }
                break '__kf_sw_2;
            },
            3 => '__kf_sw_2: {
                if (((*((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) > ((0 as i32))) {
                    { let __lp = ((((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                if (!((*(wcd939x)).dev_up)) {
                    {  };
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_done;
                }
                if (((((*((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32)))) && ((((*((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) > ((0 as i32))))) {
                    snd_soc_component_update_bits(component, ((micb_reg) as u32), (((192 as i32)) as u32), (((128 as i32)) as u32));
                } else {
                    if (((((*((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32)))) && ((((*((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32))))) {
                        if (((pre_off_event) != 0) && (!((*(wcd939x)).mbhc).is_null())) {
                            blocking_notifier_call_chain((((&raw mut (*((*(wcd939x)).mbhc)).notifier)) as *mut blocking_notifier_head), ((pre_off_event) as u64), (((((&raw mut (*((*(wcd939x)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
                        }
                        snd_soc_component_update_bits(component, ((micb_reg) as u32), (((192 as i32)) as u32), (0 as u32));
                        if (((post_off_event) != 0) && (!((*(wcd939x)).mbhc).is_null())) {
                            blocking_notifier_call_chain((((&raw mut (*((*(wcd939x)).mbhc)).notifier)) as *mut blocking_notifier_head), ((post_off_event) as u64), (((((&raw mut (*((*(wcd939x)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
                        }
                    }
                }
                if (((((((is_dapm) as i32)) != 0) && ((post_dapm_off) != 0))) && (!((*(wcd939x)).mbhc).is_null())) {
                    blocking_notifier_call_chain((((&raw mut (*((*(wcd939x)).mbhc)).notifier)) as *mut blocking_notifier_head), ((post_dapm_off) as u64), (((((&raw mut (*((*(wcd939x)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
                }
                break '__kf_sw_2;
            },
            _ => {}
        }
        {  };
    } // label: done
    mutex_unlock((((&raw mut (*(wcd939x)).micb_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2720
unsafe extern "C" fn wcd939x_get_logical_addr(mut swr_dev: *mut swr_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut devnum: u8 = (0 as u8);
    let mut num_retry: i32 = (5 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
            ret = swr_get_logical_dev_num(swr_dev, (*(swr_dev)).addr, (((&raw mut (devnum))) as *mut u8));
        }
        if !((((ret) != 0) && (({ let __old = num_retry; let __nv = (__old).wrapping_sub(1); num_retry = __nv; __nv }) != 0))) { break '__kf_loop_1; }
    }
    if (ret) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_get_logical_addr\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(swr_dev)).dev)) as *mut device)) as *const device), ((b"%s get devnum %d for dev addr %llx failed\n\0".as_ptr()) as *const u8), ((b"wcd939x_get_logical_addr\0".as_ptr()) as *const u8), ((devnum) as i32), (*(swr_dev)).addr);
 };
        }
    }
    (*(swr_dev)).dev_num = devnum;
    return (0 as i32);
}

// source line 2741
unsafe extern "C" fn get_usbc_hs_status(mut component: *mut snd_soc_component, mut mbhc_cfg: *mut wcd_mbhc_config) -> bool {
    if ((*(mbhc_cfg)).enable_usbc_analog) != 0 {
        if (!((((snd_soc_component_read(component, (((12308 as i32)) as u32))) & ((((32 as i32)) as u32)))) != 0)) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2752
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_swr_dmic_register_notifier(mut component: *mut snd_soc_component, mut nblock: *mut notifier_block, mut enable: bool) -> i32 {
    let mut wcd939x_priv: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component)) == (component)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_swr_dmic_register_notifier\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd939x component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_swr_dmic_register_notifier\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    (*(wcd939x_priv)).notify_swr_dmic = enable;
    if enable {
        return blocking_notifier_chain_register((((&raw mut (*(wcd939x_priv)).notifier)) as *mut blocking_notifier_head), nblock);
    } else {
        return blocking_notifier_chain_unregister((((&raw mut (*(wcd939x_priv)).notifier)) as *mut blocking_notifier_head), nblock);
    }
    0 as i32
}

// source line 2773
unsafe extern "C" fn wcd939x_event_notify(mut block: *mut notifier_block, mut val: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event: u16 = ((((val) & ((((65535 as i32)) as u64)))) as u16);
    let mut ret: i32 = (0 as i32);
    let mut rx_clk_type: i32 = 0 as i32;
    let mut wcd939x: *mut wcd939x_priv = ((dev_get_drvdata(((((data) as *mut device)) as *const device))) as *mut wcd939x_priv);
    let mut component: *mut snd_soc_component = (*(wcd939x)).component;
    let mut mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    match ((((event) as i32)) as i128) {
        1 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                snd_soc_component_update_bits(component, (((12303 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
                set_bit((((9 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                clear_bit((0 as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                snd_soc_component_update_bits(component, (((12303 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
                set_bit((((10 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                clear_bit((((1 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                snd_soc_component_update_bits(component, (((12305 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
                set_bit((((11 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                clear_bit((((2 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                snd_soc_component_update_bits(component, (((12305 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
                set_bit((((12 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                clear_bit((((3 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((12297 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((12297 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((12298 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(wcd939x)).dev_up = ((0 as i32)) != 0;
            if (*(wcd939x)).notify_swr_dmic {
                blocking_notifier_call_chain((((&raw mut (*(wcd939x)).notifier)) as *mut blocking_notifier_head), (0 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            ((*((*(wcd939x)).mbhc)).wcd_mbhc).deinit_in_progress = ((1 as i32)) != 0;
            mbhc = (((&raw mut (*((*(wcd939x)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc);
            (*(wcd939x)).usbc_hs_status = get_usbc_hs_status(component, (*(mbhc)).mbhc_cfg);
            wcd939x_mbhc_ssr_down((*(wcd939x)).mbhc, component);
            wcd939x_reset_low((*(wcd939x)).dev);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            wcd939x_reset((*(wcd939x)).dev);
            usleep_range((((10000 as i32)) as u64), (((10010 as i32)) as u64));
            wcd939x_get_logical_addr((*(wcd939x)).tx_swr_dev);
            wcd939x_get_logical_addr((*(wcd939x)).rx_swr_dev);
            wcd939x_init_reg(component);
            regcache_mark_dirty((*(wcd939x)).regmap);
            regcache_sync((*(wcd939x)).regmap);
            mbhc = (((&raw mut (*((*(wcd939x)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc);
            ret = wcd939x_mbhc_post_ssr_init((*(wcd939x)).mbhc, component);
            if (ret) != 0 {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_event_notify\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc initialization failed\n\0".as_ptr()) as *const u8), ((b"wcd939x_event_notify\0".as_ptr()) as *const u8));
 };
                    }
                }
            } else {
                wcd939x_mbhc_hs_detect(component, (*(mbhc)).mbhc_cfg);
            }
            ((*((*(wcd939x)).mbhc)).wcd_mbhc).deinit_in_progress = ((0 as i32)) != 0;
            (*(wcd939x)).dev_up = ((1 as i32)) != 0;
            if (*(wcd939x)).notify_swr_dmic {
                blocking_notifier_call_chain((((&raw mut (*(wcd939x)).notifier)) as *mut blocking_notifier_head), (((1 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            if (*(wcd939x)).usbc_hs_status {
                { let mut __ms: u64 = (((500 as i32)) as u64);
'__kf_loop_102: while ({ let __old = __ms; let __nv = (__old).wrapping_sub(1); __ms = __nv; __old }) != 0 {
    udelay((((1000 as i32)) as u64));
}
 };
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((13319 as i32)) as u32), (((6 as i32)) as u32), ((((((val) >> (((16 as i32)) as u32))) << (((1 as i32)) as u32))) as u32));
            rx_clk_type = ((((val) >> (((16 as i32)) as u32))) as i32);
            match ((rx_clk_type) as i128) {
                1 => '__kf_sw_2: {
                    (*(wcd939x)).rx_clk_config = (((1 as i32)) as u8);
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    (*(wcd939x)).rx_clk_config = (((2 as i32)) as u8);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    (*(wcd939x)).rx_clk_config = (0 as u8);
                    break '__kf_sw_2;
                },
            }
            {  };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {  };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 2888
unsafe extern "C" fn __wcd939x_codec_enable_micbias(mut w: *mut snd_soc_dapm_widget, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut micb_num: i32 = 0 as i32;
    {  };
    if !(strnstr((*(w)).name, ((b"MIC BIAS1\0".as_ptr()) as *const u8), (10u64))).is_null() {
        micb_num = (1 as i32);
    } else {
        if !(strnstr((*(w)).name, ((b"MIC BIAS2\0".as_ptr()) as *const u8), (10u64))).is_null() {
            micb_num = (2 as i32);
        } else {
            if !(strnstr((*(w)).name, ((b"MIC BIAS3\0".as_ptr()) as *const u8), (10u64))).is_null() {
                micb_num = (3 as i32);
            } else {
                if !(strnstr((*(w)).name, ((b"MIC BIAS4\0".as_ptr()) as *const u8), (10u64))).is_null() {
                    micb_num = (4 as i32);
                } else {
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wcd939x_micbias_control(component, micb_num, (2 as i32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wcd939x_micbias_control(component, micb_num, (3 as i32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 2927
unsafe extern "C" fn wcd939x_codec_enable_micbias(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    return __wcd939x_codec_enable_micbias(w, event);
}

// source line 2934
unsafe extern "C" fn __wcd939x_codec_enable_micbias_pullup(mut w: *mut snd_soc_dapm_widget, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut micb_num: i32 = 0 as i32;
    {  };
    if !(strnstr((*(w)).name, ((b"VA MIC BIAS1\0".as_ptr()) as *const u8), (13u64))).is_null() {
        micb_num = (1 as i32);
    } else {
        if !(strnstr((*(w)).name, ((b"VA MIC BIAS2\0".as_ptr()) as *const u8), (13u64))).is_null() {
            micb_num = (2 as i32);
        } else {
            if !(strnstr((*(w)).name, ((b"VA MIC BIAS3\0".as_ptr()) as *const u8), (13u64))).is_null() {
                micb_num = (3 as i32);
            } else {
                if !(strnstr((*(w)).name, ((b"VA MIC BIAS4\0".as_ptr()) as *const u8), (13u64))).is_null() {
                    micb_num = (4 as i32);
                } else {
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wcd939x_micbias_control(component, micb_num, (0 as i32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wcd939x_micbias_control(component, micb_num, (1 as i32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 2973
unsafe extern "C" fn wcd939x_codec_enable_micbias_pullup(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    return __wcd939x_codec_enable_micbias_pullup(w, event);
}

// source line 2980
unsafe extern "C" fn wcd939x_wakeup(mut handle: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut r#priv: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut ret: i32 = (0 as i32);
    if (!(!(handle).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_wakeup\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: NULL handle\n\0".as_ptr()) as *const u8), ((b"wcd939x_wakeup\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((handle) as *mut wcd939x_priv);
    if (!(!((*(r#priv)).tx_swr_dev).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_wakeup\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: tx swr dev is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_wakeup\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(r#priv)).wakeup_lock)) as *mut mutex));
    if enable {
        ret = swr_device_wakeup_vote((*(r#priv)).tx_swr_dev);
    } else {
        ret = swr_device_wakeup_unvote((*(r#priv)).tx_swr_dev);
    }
    mutex_unlock((((&raw mut (*(r#priv)).wakeup_lock)) as *mut mutex));
    return ret;
}

// source line 3004
unsafe extern "C" fn wcd939x_codec_force_enable_micbias(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wcd939x_wakeup(((wcd939x) as *mut core::ffi::c_void), ((1 as i32)) != 0);
            ret = __wcd939x_codec_enable_micbias(w, (1 as i32));
            wcd939x_wakeup(((wcd939x) as *mut core::ffi::c_void), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wcd939x_wakeup(((wcd939x) as *mut core::ffi::c_void), ((1 as i32)) != 0);
            ret = __wcd939x_codec_enable_micbias(w, (8 as i32));
            wcd939x_wakeup(((wcd939x) as *mut core::ffi::c_void), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 3029
unsafe extern "C" fn wcd939x_enable_micbias(mut wcd939x: *mut wcd939x_priv, mut micb_num: i32, mut req: i32) -> i32 {
    let mut micb_index: i32 = ((micb_num).wrapping_sub((1 as i32)));
    let mut micb_reg: u16 = 0 as u16;
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv)) == (wcd939x)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_enable_micbias\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd939x private data is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_enable_micbias\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((micb_num) as i128) {
        1 => '__kf_sw_1: {
            micb_reg = (((12322 as i32)) as u16);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            micb_reg = (((12323 as i32)) as u16);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            micb_reg = (((12325 as i32)) as u16);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            micb_reg = (((12326 as i32)) as u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_enable_micbias\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid micbias number: %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_enable_micbias\0".as_ptr()) as *const u8), micb_num) };
}
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    (0 as i32);
    mutex_lock((((&raw mut (*(wcd939x)).micb_lock)) as *mut mutex));
    match ((req) as i128) {
        2 => '__kf_sw_2: {
            { let __lp = ((((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((1 as i32))) {
                regmap_update_bits((*(wcd939x)).regmap, (((13321 as i32)) as u32), (((224 as i32)) as u32), (((224 as i32)) as u32));
                regmap_update_bits((*(wcd939x)).regmap, (((13320 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
                regmap_update_bits((*(wcd939x)).regmap, (((13335 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                regmap_update_bits((*(wcd939x)).regmap, (((12396 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                regmap_update_bits((*(wcd939x)).regmap, (((12399 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                regmap_update_bits((*(wcd939x)).regmap, (((12402 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                regmap_update_bits((*(wcd939x)).regmap, (((12405 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                regmap_update_bits((*(wcd939x)).regmap, ((micb_reg) as u32), (((192 as i32)) as u32), (((64 as i32)) as u32));
                regmap_update_bits((*(wcd939x)).regmap, ((micb_reg) as u32), (((63 as i32)) as u32), (((16 as i32)) as u32));
            }
            break '__kf_sw_2;
        },
        0 => '__kf_sw_2: {
            { let __lp = ((((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((((*((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((1 as i32)))) && ((((*((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32))))) {
                regmap_update_bits((*(wcd939x)).regmap, ((micb_reg) as u32), (((192 as i32)) as u32), (((128 as i32)) as u32));
            }
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            if (((*((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) > ((0 as i32))) {
                { let __lp = ((((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            if (((((*((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32)))) && ((((*((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32))))) {
                regmap_update_bits((*(wcd939x)).regmap, ((micb_reg) as u32), (((192 as i32)) as u32), (0 as u32));
            }
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            if (((*((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) > ((0 as i32))) {
                { let __lp = ((((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            if (((((*((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32)))) && ((((*((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) > ((0 as i32))))) {
                regmap_update_bits((*(wcd939x)).regmap, ((micb_reg) as u32), (((192 as i32)) as u32), (((128 as i32)) as u32));
            } else {
                if (((((*((((&raw mut (*(wcd939x)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32)))) && ((((*((((&raw mut (*(wcd939x)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32))))) {
                    regmap_update_bits((*(wcd939x)).regmap, ((micb_reg) as u32), (((192 as i32)) as u32), (0 as u32));
                }
            }
            break '__kf_sw_2;
        },
        _ => {}
    }
    mutex_unlock((((&raw mut (*(wcd939x)).micb_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 3121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_codec_force_enable_micbias_v2(mut component: *mut snd_soc_component, mut event: i32, mut micb_num: i32) -> i32 {
    let mut wcd939x_priv: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut ret: i32 = 0 as i32;
    let mut micb_index: i32 = 0 as i32;
    '__lbl_done: {
        wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
        ret = (0 as i32);
        micb_index = ((micb_num).wrapping_sub((1 as i32)));
        if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component)) == (component)) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_codec_force_enable_micbias_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd939x component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_codec_force_enable_micbias_v2\0".as_ptr()) as *const u8)) };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((event) != ((1 as i32)))) && (((event) != ((8 as i32))))) {
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"wcd939x_codec_force_enable_micbias_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: invalid event: %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_codec_force_enable_micbias_v2\0".as_ptr()) as *const u8), event) };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((micb_num) < ((1 as i32)))) || (((micb_num) > ((4 as i32))))) {
            { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"wcd939x_codec_force_enable_micbias_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: invalid mic bias num: %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_codec_force_enable_micbias_v2\0".as_ptr()) as *const u8), micb_num) };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
        if (!((*(wcd939x_priv)).dev_up)) {
            if (((((*((((&raw mut (*(wcd939x_priv)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) > ((0 as i32)))) && (((event) == ((8 as i32))))) {
                { let __lp = ((((((&raw mut (*(wcd939x_priv)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_done;
            }
        }
        match ((event) as i128) {
            1 => '__kf_sw_1: {
                wcd939x_wakeup(((wcd939x_priv) as *mut core::ffi::c_void), ((1 as i32)) != 0);
                wcd939x_enable_micbias(wcd939x_priv, micb_num, (0 as i32));
                wcd939x_wakeup(((wcd939x_priv) as *mut core::ffi::c_void), ((0 as i32)) != 0);
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                wcd939x_wakeup(((wcd939x_priv) as *mut core::ffi::c_void), ((1 as i32)) != 0);
                wcd939x_enable_micbias(wcd939x_priv, micb_num, (1 as i32));
                wcd939x_wakeup(((wcd939x_priv) as *mut core::ffi::c_void), ((0 as i32)) != 0);
                break '__kf_sw_1;
            },
            _ => {}
        }
    } // label: done
    return ret;
    0 as i32
}

// source line 3170
#[inline(always)]
unsafe extern "C" fn wcd939x_tx_path_get(mut wname: *const u8, mut path_num: *mut u32) -> i32 {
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
        widget_name = kstrndup(wname, (((9 as i32)) as u64), (3264 as u32));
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
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_tx_path_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid widget name = %s\n\0".as_ptr()) as *const u8), ((b"wcd939x_tx_path_get\0".as_ptr()) as *const u8), widget_name) };
}
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        path_num_char = strpbrk(((path_name) as *const u8), ((b"0123\0".as_ptr()) as *const u8));
        if (!(!(path_num_char).is_null())) {
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"wcd939x_tx_path_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: tx path index not found\n\0".as_ptr()) as *const u8), ((b"wcd939x_tx_path_get\0".as_ptr()) as *const u8)) };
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
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"wcd939x_tx_path_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid tx path = %s\n\0".as_ptr()) as *const u8), ((b"wcd939x_tx_path_get\0".as_ptr()) as *const u8), w_name) };
}
 };
        }
    } // label: err
    kfree(((w_name) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3209
unsafe extern "C" fn wcd939x_tx_mode_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut ret: i32 = (0 as i32);
    let mut path: u32 = (0 as u32);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = wcd939x_tx_path_get((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((&raw mut (path))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset((path) as isize))) as i64);
    return (0 as i32);
}

// source line 3235
unsafe extern "C" fn wcd939x_tx_mode_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut mode_val: u32 = 0 as u32;
    let mut path: u32 = (0 as u32);
    let mut ret: i32 = (0 as i32);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = wcd939x_tx_path_get((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((&raw mut (path))) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    mode_val = (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if (((((*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset((path) as isize))) == ((((1 as i32)) as u32)))) && (((mode_val) != ((0 as u32))))) {
        {  };
        return (0 as i32);
    }
    {  };
    (*((((&raw mut (*(wcd939x)).tx_mode)) as *mut u32)).wrapping_offset((path) as isize)) = mode_val;
    return (0 as i32);
}

// source line 3271
unsafe extern "C" fn wcd939x_rx_hph_mode_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wcd939x)).hph_mode) as i64);
    return (0 as i32);
}

// source line 3281
unsafe extern "C" fn wcd939x_rx_hph_mode_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut mode_val: u32 = (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    {  };
    if (((*(wcd939x)).variant) == ((0 as i32))) {
        if ((((mode_val) == ((((1 as i32)) as u32)))) || (((mode_val) == ((((6 as i32)) as u32))))) {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_rx_hph_mode_put\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_info((((*(component)).dev) as *const device), ((b"%s:Invalid HPH Mode, default to CLS_H_ULP\n\0".as_ptr()) as *const u8), ((b"wcd939x_rx_hph_mode_put\0".as_ptr()) as *const u8));
 };
                }
            }
            mode_val = (((5 as i32)) as u32);
        }
    }
    if ((mode_val) == ((0 as u32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_rx_hph_mode_put\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_info((((*(component)).dev) as *const device), ((b"%s:Invalid HPH Mode, default to class_AB\n\0".as_ptr()) as *const u8), ((b"wcd939x_rx_hph_mode_put\0".as_ptr()) as *const u8));
 };
            }
        }
        mode_val = (((5 as i32)) as u32);
    }
    (*(wcd939x)).hph_mode = mode_val;
    return (0 as i32);
}

// source line 3311
unsafe extern "C" fn wcd939x_ear_pa_gain_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut ear_pa_gain: u8 = (0 as u8);
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    ear_pa_gain = ((snd_soc_component_read(component, (((12299 as i32)) as u32))) as u8);
    ear_pa_gain = ((((((((ear_pa_gain) as i32)) & ((124 as i32)))) >> (((2 as i32)) as u32))) as u8);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((ear_pa_gain) as i64);
    {  };
    return (0 as i32);
}

// source line 3331
unsafe extern "C" fn wcd939x_ear_pa_gain_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut ear_pa_gain: u8 = (0 as u8);
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    {  };
    ear_pa_gain = (((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) << (((2 as i32)) as u32))) as u8);
    snd_soc_component_update_bits(component, (((12299 as i32)) as u32), (((124 as i32)) as u32), ((ear_pa_gain) as u32));
    return (0 as i32);
}

// source line 3356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_codec_get_dev_num(mut component: *mut snd_soc_component) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (((!(!(wcd939x).is_null()))) || ((!(!((*(wcd939x)).rx_swr_dev).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_codec_get_dev_num\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd939x component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_codec_get_dev_num\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(wcd939x)).rx_swr_dev)).dev_num) as i32);
}

// source line 3373
unsafe extern "C" fn wcd939x_get_compander(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut hphr: bool = false;
    let mut mc: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    hphr = ((*(mc)).shift) != 0;
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((if (((hphr) as i32)) != 0 { (((*(wcd939x)).comp2_enable) as i32) } else { (((*(wcd939x)).comp1_enable) as i32) })) as i64);
    return (0 as i32);
}

// source line 3391
unsafe extern "C" fn wcd939x_set_compander(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    let mut hphr: bool = false;
    let mut mc: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    hphr = ((*(mc)).shift) != 0;
    if hphr {
        (*(wcd939x)).comp2_enable = (value) != 0;
    } else {
        (*(wcd939x)).comp1_enable = (value) != 0;
    }
    return (0 as i32);
}

// source line 3411
unsafe extern "C" fn wcd939x_codec_enable_vdd_buck(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    let mut pdata: *mut wcd939x_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    let mut ret: i32 = (0 as i32);
    pdata = ((dev_get_platdata((((*(wcd939x)).dev) as *const device))) as *mut wcd939x_pdata);
    if (!(!(pdata).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_codec_enable_vdd_buck\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: pdata is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_codec_enable_vdd_buck\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(msm_cdc_is_ondemand_supply((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-buck\0".as_ptr()) as *mut u8)))) {
        return (0 as i32);
    }
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                {  };
                clear_bit((((4 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
                return (0 as i32);
            }
            ret = msm_cdc_enable_ondemand_supply((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-buck\0".as_ptr()) as *mut u8));
            if ((ret) == (((22 as i32)).wrapping_neg())) {
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_codec_enable_vdd_buck\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: vdd buck is not enabled\n\0".as_ptr()) as *const u8), ((b"wcd939x_codec_enable_vdd_buck\0".as_ptr()) as *const u8));
 };
                    }
                }
                return ret;
            }
            clear_bit((((4 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            usleep_range((((200 as i32)) as u64), (((250 as i32)) as u64));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            set_bit((((4 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 3472
unsafe extern "C" fn wcd939x_ldoh_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wcd939x)).ldoh) as i64);
    return (0 as i32);
}

// source line 3484
unsafe extern "C" fn wcd939x_ldoh_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    (*(wcd939x)).ldoh = ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0;
    return (0 as i32);
}

// source line 3507
unsafe extern "C" fn wcd939x_tx_get_slave_ch_type_idx(mut wname: *const u8, mut ch_idx: *mut i32) {
    let mut ch_type: u8 = (0 as u8);
    if !(strnstr(wname, ((b"ADC1\0".as_ptr()) as *const u8), (5u64))).is_null() {
        ch_type = (((30 as i32)) as u8);
    } else {
        if !(strnstr(wname, ((b"ADC2\0".as_ptr()) as *const u8), (5u64))).is_null() {
            ch_type = (((31 as i32)) as u8);
        } else {
            if !(strnstr(wname, ((b"ADC3\0".as_ptr()) as *const u8), (5u64))).is_null() {
                ch_type = (((32 as i32)) as u8);
            } else {
                if !(strnstr(wname, ((b"ADC4\0".as_ptr()) as *const u8), (5u64))).is_null() {
                    ch_type = (((33 as i32)) as u8);
                } else {
                    if !(strnstr(wname, ((b"DMIC0\0".as_ptr()) as *const u8), (6u64))).is_null() {
                        ch_type = (((34 as i32)) as u8);
                    } else {
                        if !(strnstr(wname, ((b"DMIC1\0".as_ptr()) as *const u8), (6u64))).is_null() {
                            ch_type = (((35 as i32)) as u8);
                        } else {
                            if !(strnstr(wname, ((b"MBHC\0".as_ptr()) as *const u8), (5u64))).is_null() {
                                ch_type = (((29 as i32)) as u8);
                            } else {
                                if !(strnstr(wname, ((b"DMIC2\0".as_ptr()) as *const u8), (6u64))).is_null() {
                                    ch_type = (((36 as i32)) as u8);
                                } else {
                                    if !(strnstr(wname, ((b"DMIC3\0".as_ptr()) as *const u8), (6u64))).is_null() {
                                        ch_type = (((37 as i32)) as u8);
                                    } else {
                                        if !(strnstr(wname, ((b"DMIC4\0".as_ptr()) as *const u8), (6u64))).is_null() {
                                            ch_type = (((38 as i32)) as u8);
                                        } else {
                                            if !(strnstr(wname, ((b"DMIC5\0".as_ptr()) as *const u8), (6u64))).is_null() {
                                                ch_type = (((39 as i32)) as u8);
                                            } else {
                                                if !(strnstr(wname, ((b"DMIC6\0".as_ptr()) as *const u8), (6u64))).is_null() {
                                                    ch_type = (((40 as i32)) as u8);
                                                } else {
                                                    if !(strnstr(wname, ((b"DMIC7\0".as_ptr()) as *const u8), (6u64))).is_null() {
                                                        ch_type = (((41 as i32)) as u8);
                                                    } else {
                                                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_tx_get_slave_ch_type_idx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: port name: %s is not listed\n\0".as_ptr()) as *const u8), ((b"wcd939x_tx_get_slave_ch_type_idx\0".as_ptr()) as *const u8), wname) };
}
 };
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (ch_type) != 0 {
        (*(ch_idx)) = wcd939x_slave_get_slave_ch_val(((ch_type) as i32));
    } else {
        (*(ch_idx)) = ((22 as i32)).wrapping_neg();
    }
}

// source line 3546
unsafe extern "C" fn wcd939x_tx_master_ch_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut slave_ch_idx: i32 = ((22 as i32)).wrapping_neg();
    if ((component) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component))) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if ((wcd939x) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv))) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x_tx_get_slave_ch_type_idx((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((&raw mut (slave_ch_idx))) as *mut i32));
    if ((((slave_ch_idx) < ((0 as i32)))) || (((slave_ch_idx) >= ((13 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((wcd939x_slave_get_master_ch_val((((*((((&raw mut (*(wcd939x)).tx_master_ch_map)) as *mut u8)).wrapping_offset((slave_ch_idx) as isize))) as i32))) as i64);
    return (0 as i32);
}

// source line 3571
unsafe extern "C" fn wcd939x_tx_master_ch_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut slave_ch_idx: i32 = ((22 as i32)).wrapping_neg();
    let mut idx: i32 = (0 as i32);
    if ((component) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component))) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if ((wcd939x) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv))) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x_tx_get_slave_ch_type_idx((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((&raw mut (slave_ch_idx))) as *mut i32));
    if ((((slave_ch_idx) < ((0 as i32)))) || (((slave_ch_idx) >= ((13 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    {  };
    idx = (((*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    if ((((idx) < ((0 as i32)))) || (((((idx) as u64)) >= ((15 as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(wcd939x)).tx_master_ch_map)) as *mut u8)).wrapping_offset((slave_ch_idx) as isize)) = ((wcd939x_slave_get_master_ch(idx)) as u8);
    return (0 as i32);
}

// source line 3603
unsafe extern "C" fn wcd939x_bcs_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wcd939x)).bcs_dis) as i64);
    return (0 as i32);
}

// source line 3615
unsafe extern "C" fn wcd939x_bcs_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    (*(wcd939x)).bcs_dis = ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0;
    return (0 as i32);
}

// source line 4361
unsafe extern "C" fn wcd939x_version_read(mut entry: *mut snd_info_entry, mut file_private_data: *mut core::ffi::c_void, mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: i64) -> i64 {
    let mut r#priv: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut buffer: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: i32 = (0 as i32);
    r#priv = (((*(entry)).private_data) as *mut wcd939x_priv);
    if (!(!(r#priv).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_version_read\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd939x priv is null\n\0".as_ptr()) as *const u8), ((b"wcd939x_version_read\0".as_ptr()) as *const u8)) };
}
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match (((*(r#priv)).version) as i128) {
        0 | 1 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WCD939X_1_0\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WCD939X_2_0\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"VER_UNDEFINED\n\0".as_ptr()) as *const u8));
        },
    }
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, (((&raw mut (pos))) as *mut i64), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
}

// source line 4396
unsafe extern "C" fn wcd939x_variant_read(mut entry: *mut snd_info_entry, mut file_private_data: *mut core::ffi::c_void, mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: i64) -> i64 {
    let mut r#priv: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut buffer: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: i32 = (0 as i32);
    r#priv = (((*(entry)).private_data) as *mut wcd939x_priv);
    if (!(!(r#priv).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_variant_read\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd939x priv is null\n\0".as_ptr()) as *const u8), ((b"wcd939x_variant_read\0".as_ptr()) as *const u8)) };
}
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match (((*(r#priv)).variant) as i128) {
        0 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WCD9390\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WCD9395\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            len = snprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"VER_UNDEFINED\n\0".as_ptr()) as *const u8));
        },
    }
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, (((&raw mut (pos))) as *mut i64), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
}

// source line 4436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_get_codec_variant(mut component: *mut snd_soc_component) -> i32 {
    let mut r#priv: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(!(r#priv).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s:wcd939x not probed\n\0".as_ptr()) as *const u8), ((b"wcd939x_get_codec_variant\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    return (*(r#priv)).variant;
}

// source line 4464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_info_create_codec_entry(mut codec_root: *mut snd_info_entry, mut component: *mut snd_soc_component) -> i32 {
    let mut version_entry: *mut snd_info_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
    let mut variant_entry: *mut snd_info_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
    let mut r#priv: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    if (((!(!(codec_root).is_null()))) || ((!(!(component).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if !((*(r#priv)).entry).is_null() {
        {  };
        return (0 as i32);
    }
    card = (*(component)).card;
    (*(r#priv)).entry = snd_info_create_module_entry((*(codec_root)).module, ((b"wcd939x\0".as_ptr()) as *const u8), codec_root);
    if (!(!((*(r#priv)).entry).is_null())) {
        {  };
        return ((12 as i32)).wrapping_neg();
    }
    (*((*(r#priv)).entry)).mode = (((16749 as i32)) as u16);
    if ((snd_info_register((*(r#priv)).entry)) < ((0 as i32))) {
        snd_info_free_entry((*(r#priv)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    version_entry = snd_info_create_card_entry((*(card)).snd_card, ((b"version\0".as_ptr()) as *const u8), (*(r#priv)).entry);
    if (!(!(version_entry).is_null())) {
        {  };
        snd_info_free_entry((*(r#priv)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(version_entry)).private_data = ((r#priv) as *mut core::ffi::c_void);
    (*(version_entry)).size = (((32 as i32)) as i64);
    (*(version_entry)).content = (((1 as i32)) as u16);
    ((*(version_entry)).c).ops = (((((&raw mut (wcd939x_info_ops))) as *mut snd_info_entry_ops)) as *const snd_info_entry_ops);
    if ((snd_info_register(version_entry)) < ((0 as i32))) {
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(r#priv)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(r#priv)).version_entry = version_entry;
    variant_entry = snd_info_create_card_entry((*(card)).snd_card, ((b"variant\0".as_ptr()) as *const u8), (*(r#priv)).entry);
    if (!(!(variant_entry).is_null())) {
        {  };
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(r#priv)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(variant_entry)).private_data = ((r#priv) as *mut core::ffi::c_void);
    (*(variant_entry)).size = (((32 as i32)) as i64);
    (*(variant_entry)).content = (((1 as i32)) as u16);
    ((*(variant_entry)).c).ops = (((((&raw mut (wcd939x_variant_ops))) as *mut snd_info_entry_ops)) as *const snd_info_entry_ops);
    if ((snd_info_register(variant_entry)) < ((0 as i32))) {
        snd_info_free_entry(variant_entry);
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(r#priv)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(r#priv)).variant_entry = variant_entry;
    return (0 as i32);
}

// source line 4545
unsafe extern "C" fn wcd939x_set_micbias_data(mut wcd939x: *mut wcd939x_priv, mut pdata: *mut wcd939x_pdata) -> i32 {
    let mut vout_ctl_1: i32 = 0 as i32;
    let mut vout_ctl_2: i32 = 0 as i32;
    let mut vout_ctl_3: i32 = 0 as i32;
    let mut vout_ctl_4: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_done: {
        vout_ctl_1 = (0 as i32);
        vout_ctl_2 = (0 as i32);
        vout_ctl_3 = (0 as i32);
        vout_ctl_4 = (0 as i32);
        rc = (0 as i32);
        if (!(!(pdata).is_null())) {
            { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: NULL pdata\n\0".as_ptr()) as *const u8), ((b"wcd939x_set_micbias_data\0".as_ptr()) as *const u8));
 };
            return ((19 as i32)).wrapping_neg();
        }
        vout_ctl_1 = wcd939x_get_micb_vout_ctl_val(((*(pdata)).micbias).micb1_mv);
        vout_ctl_2 = wcd939x_get_micb_vout_ctl_val(((*(pdata)).micbias).micb2_mv);
        vout_ctl_3 = wcd939x_get_micb_vout_ctl_val(((*(pdata)).micbias).micb3_mv);
        vout_ctl_4 = wcd939x_get_micb_vout_ctl_val(((*(pdata)).micbias).micb4_mv);
        if ((((((((vout_ctl_1) < ((0 as i32)))) || (((vout_ctl_2) < ((0 as i32)))))) || (((vout_ctl_3) < ((0 as i32)))))) || (((vout_ctl_4) < ((0 as i32))))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        regmap_update_bits((*(wcd939x)).regmap, (((12322 as i32)) as u32), (((63 as i32)) as u32), ((vout_ctl_1) as u32));
        regmap_update_bits((*(wcd939x)).regmap, (((12323 as i32)) as u32), (((63 as i32)) as u32), ((vout_ctl_2) as u32));
        regmap_update_bits((*(wcd939x)).regmap, (((12325 as i32)) as u32), (((63 as i32)) as u32), ((vout_ctl_3) as u32));
        regmap_update_bits((*(wcd939x)).regmap, (((12326 as i32)) as u32), (((63 as i32)) as u32), ((vout_ctl_4) as u32));
    } // label: done
    return rc;
    0 as i32
}

// source line 4579
unsafe extern "C" fn regdump_read(mut map: *mut regmap, mut baseReg: i32, mut endReg: i32, mut user_buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut pos: u64 = (0 as u64);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reg_val: u32 = (0 as u32);
    let mut reg_len: u32 = (0 as u32);
    let mut reg_val_len: u32 = (0 as u32);
    let mut regdump_wr_len: u32 = (0 as u32);
    i = (((((*(ppos))) as i32)).wrapping_add(baseReg));
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    reg_len = ((scnprintf(buf, count, ((b"%x\0".as_ptr()) as *const u8), endReg)) as u32);
    reg_val_len = (((2 as i32)) as u32);
    regdump_wr_len = ((((reg_len).wrapping_add(reg_val_len))).wrapping_add((((3 as i32)) as u32)));
    regcache_cache_bypass(map, ((1 as i32)) != 0);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) >= ((0 as i32)))) && (((i) <= (endReg))))) { break '__kf_loop_1; }
            scnprintf((buf).wrapping_offset((pos) as isize), ((count).wrapping_sub(pos)), ((b"%.*x: \0".as_ptr()) as *const u8), reg_len, i);
            { let __old = pos; let __nv = __old.wrapping_add(((((reg_len).wrapping_add((((2 as i32)) as u32)))) as u64)); pos = __nv; __nv };
            ret = regmap_read(map, ((i) as u32), (((&raw mut (reg_val))) as *mut u32));
            if ((ret) == ((0 as i32))) {
                scnprintf((buf).wrapping_offset((pos) as isize), ((count).wrapping_sub(pos)), ((b"%.*x\0".as_ptr()) as *const u8), reg_val_len, reg_val);
            } else {
                memset((((buf).wrapping_offset((pos) as isize)) as *mut core::ffi::c_void), (88 as i32), ((reg_val_len) as u64));
            }
            { let __old = pos; let __nv = __old.wrapping_add(((reg_val_len) as u64)); pos = __nv; __nv };
            (*(buf).wrapping_offset(({ let __old = pos; let __nv = (__old).wrapping_add(1); pos = __nv; __old }) as isize)) = (((10 as i32)) as u8);
            { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as i64)); *__lp = __nv; __nv };
            if ((((pos).wrapping_add(((regdump_wr_len) as u64)))) >= (count)) {
                break '__kf_loop_1;
            }
        }
    }
    regcache_cache_bypass(map, ((0 as i32)) != 0);
    ret = ((pos) as i32);
    if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), pos)) != 0 {
        ret = ((14 as i32)).wrapping_neg();
    }
    kfree(((buf) as *const core::ffi::c_void));
    return ret;
}

// source line 4635
unsafe extern "C" fn wcd939x_proc_read(mut filep: *mut file, mut buf: *mut u8, mut size: u64, mut ppos: *mut i64) -> i64 {
    let mut ret: i64 = (0 as i64);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    if (((((((((!((size) != 0))) || ((!(!(filep).is_null()))))) || ((!(!(ppos).is_null()))))) || ((!(!(buf).is_null()))))) || ((((*(ppos))) < ((0 as i64))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    wcd939x = ((pde_data(((file_inode(((filep) as *const file))) as *const inode))) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ret = ((regdump_read((*(wcd939x)).regmap, (12287 as i32), (13734 as i32), buf, size, ppos)) as i64);
    return ret;
}

// source line 4655
unsafe extern "C" fn wcd939x_soc_codec_probe(mut component: *mut snd_soc_component) -> i32 {
    let mut wcd939x_proc_regdump_file: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut dapm: *mut snd_soc_dapm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_context);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        '__lbl_err_hwdep: {
            wcd939x_proc_regdump_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
            wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
            dapm = snd_soc_component_to_dapm(component);
            ret = ((22 as i32)).wrapping_neg();
            { {
}
_dev_info((((*(component)).dev) as *const device), ((b"%s()\n\0".as_ptr()) as *const u8), ((b"wcd939x_soc_codec_probe\0".as_ptr()) as *const u8));
 };
            wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
            if (!(!(wcd939x).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            (*(wcd939x)).component = component;
            snd_soc_component_init_regmap(component, (*(wcd939x)).regmap);
            devm_regmap_qti_debugfs_register((((&raw mut (*((*(wcd939x)).tx_swr_dev)).dev)) as *mut device), (*(wcd939x)).regmap);
            (*(wcd939x)).wcd939x_proc_entry = proc_mkdir(((b"wcd939x_reginfo\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
            if !((*(wcd939x)).wcd939x_proc_entry).is_null() {
                wcd939x_proc_regdump_file = proc_create_data(((b"wcd939x_regdump\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(wcd939x)).wcd939x_proc_entry, (((&raw const (wcd939x_proc_ops))) as *const proc_ops), ((wcd939x) as *mut core::ffi::c_void));
                if (!(!(wcd939x_proc_regdump_file).is_null())) {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: error creating proc reg read interface\n\0".as_ptr()) as *const u8), ((b"wcd939x_soc_codec_probe\0".as_ptr()) as *const u8));
 };
                    proc_remove((*(wcd939x)).wcd939x_proc_entry);
                    (*(wcd939x)).wcd939x_proc_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
                }
            } else {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: error creating proc dir interface\n\0".as_ptr()) as *const u8), ((b"wcd939x_soc_codec_probe\0".as_ptr()) as *const u8));
 };
            }
            (*(wcd939x)).variant = (5 as i32);
            (*(wcd939x)).in_2Vpk_mode = ((of_find_property((((*((*(wcd939x)).dev)).of_node) as *const device_node), ((b"qcom,hph-2p15v-mode\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut property)));
            (*(wcd939x)).fw_data = ((devm_kzalloc((*(component)).dev, (96u64), (3264 as u32))) as *mut fw_info);
            if (!(!((*(wcd939x)).fw_data).is_null())) {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"Failed to allocate fw_data\n\0".as_ptr()) as *const u8));
 };
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            set_bit((((2 as i32)) as i64), (((((&raw mut (*((*(wcd939x)).fw_data)).cal_bit)) as *mut u64)) as *mut u64));
            ret = wcd_cal_create_hwdep((((*(wcd939x)).fw_data) as *mut core::ffi::c_void), (1000 as i32), component);
            if ((ret) < ((0 as i32))) {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s hwdep failed %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_soc_codec_probe\0".as_ptr()) as *const u8), ret);
 };
                break '__lbl_err_hwdep;
            }
            ret = wcd939x_mbhc_init((((&raw mut (*(wcd939x)).mbhc)) as *mut *mut wcd939x_mbhc), component, (*(wcd939x)).fw_data);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: mbhc initialization failed\n\0".as_ptr()) as *const u8), ((b"wcd939x_soc_codec_probe\0".as_ptr()) as *const u8)) };
                break '__lbl_err_hwdep;
            }
            snd_soc_dapm_ignore_suspend(dapm, ((b"WCD939X_AIF Playback\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"WCD939X_AIF Capture\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC1\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC2\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC3\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC4\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC5\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"VA AMIC1\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"VA AMIC2\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"VA AMIC3\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"VA AMIC4\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"VA AMIC5\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"WCD_TX_OUTPUT\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"IN1_HPHL\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"IN2_HPHR\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"IN3_EAR\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"EAR\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"HPHL\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"HPHR\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"WCD_TX_DUMMY\0".as_ptr()) as *const u8));
            snd_soc_dapm_ignore_suspend(dapm, ((b"WCD_RX_DUMMY\0".as_ptr()) as *const u8));
            snd_soc_dapm_sync(dapm);
            wcd_cls_h_init((((&raw mut (*(wcd939x)).clsh_info)) as *mut wcd_clsh_cdc_info));
            wcd939x_init_reg(component);
            if (((*(wcd939x)).variant) == ((0 as i32))) {
                ret = snd_soc_component_add_controls(component, (((((&raw const (wcd9390_snd_controls))) as *const [snd_kcontrol_new; 6])) as *const snd_kcontrol_new), (((6 as u64)) as u32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Failed to add snd ctrls for variant: %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_soc_codec_probe\0".as_ptr()) as *const u8), (*(wcd939x)).variant);
 };
                    break '__lbl_err_hwdep;
                }
            }
            if (((*(wcd939x)).variant) == ((5 as i32))) {
                ret = snd_soc_component_add_controls(component, (((((&raw const (wcd9395_snd_controls))) as *const [snd_kcontrol_new; 5])) as *const snd_kcontrol_new), (((5 as u64)) as u32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Failed to add snd ctrls for variant: %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_soc_codec_probe\0".as_ptr()) as *const u8), (*(wcd939x)).variant);
 };
                    break '__lbl_err_hwdep;
                }
            }
            ((*(wcd939x)).nblock).notifier_call = Some(wcd939x_event_notify);
            if ((*(wcd939x)).register_notifier).is_some() {
                ret = (((*(wcd939x)).register_notifier).unwrap_unchecked())((*(wcd939x)).handle, (((&raw mut (*(wcd939x)).nblock)) as *mut notifier_block), ((1 as i32)) != 0);
                if (ret) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Failed to register notifier %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_soc_codec_probe\0".as_ptr()) as *const u8), ret);
 };
                    return ret;
                }
            }
            return ret;
        } // label: err_hwdep
        (*(wcd939x)).fw_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fw_info);
    } // label: err
    return ret;
    0 as i32
}

// source line 4788
unsafe extern "C" fn wcd939x_soc_codec_remove(mut component: *mut snd_soc_component) {
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: wcd939x is already NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_soc_codec_remove\0".as_ptr()) as *const u8));
 };
        return;
    }
    if !((*(wcd939x)).wcd939x_proc_entry).is_null() {
        proc_remove((*(wcd939x)).wcd939x_proc_entry);
    }
    if ((*(wcd939x)).register_notifier).is_some() {
        (((*(wcd939x)).register_notifier).unwrap_unchecked())((*(wcd939x)).handle, (((&raw mut (*(wcd939x)).nblock)) as *mut notifier_block), ((0 as i32)) != 0);
    }
}

// source line 4807
unsafe extern "C" fn wcd939x_soc_codec_suspend(mut component: *mut snd_soc_component) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        return (0 as i32);
    }
    (*(wcd939x)).dapm_bias_off = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 4817
unsafe extern "C" fn wcd939x_soc_codec_resume(mut component: *mut snd_soc_component) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        return (0 as i32);
    }
    (*(wcd939x)).dapm_bias_off = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 4842
unsafe extern "C" fn wcd_usbss_set_ovp_threshold(mut threshold: u32) {
    let mut ovp_regs: [[u32; 2]; 2] = { let mut __init: [[u32; 2]; 2] = core::mem::zeroed();
__init[0][0] = (((30 as i32)) as u32);
__init[0][1] = (0 as u32);
__init[1][0] = (((33 as i32)) as u32);
__init[1][1] = (0 as u32);
__init };
    let mut fsm_4p0_regs: [[u32; 2]; 1] = { let mut __init: [[u32; 2]; 1] = core::mem::zeroed();
__init[0][0] = (((99 as i32)) as u32);
__init[0][1] = (((119 as i32)) as u32);
__init };
    let mut fsm_4p2_regs: [[u32; 2]; 1] = { let mut __init: [[u32; 2]; 1] = core::mem::zeroed();
__init[0][0] = (((99 as i32)) as u32);
__init[0][1] = (((127 as i32)) as u32);
__init };
    if ((threshold) == ((((4 as i32)) as u32))) {
        wcd_usbss_register_update((((&raw mut (fsm_4p0_regs))) as *mut [u32; 2]), ((1 as i32)) != 0, (1 as u64));
    }
    wcd_usbss_register_update((((&raw mut (ovp_regs))) as *mut [u32; 2]), ((0 as i32)) != 0, (2 as u64));
    { let __lp = ((((((((((&raw mut (ovp_regs))) as *mut [u32; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((14 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((((((((((&raw mut (ovp_regs))) as *mut [u32; 2])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((threshold) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    { let __lp = ((((((((((&raw mut (ovp_regs))) as *mut [u32; 2])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((14 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((((((((((&raw mut (ovp_regs))) as *mut [u32; 2])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((threshold) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    wcd_usbss_register_update((((&raw mut (ovp_regs))) as *mut [u32; 2]), ((1 as i32)) != 0, (2 as u64));
    if ((threshold) == ((((6 as i32)) as u32))) {
        wcd_usbss_register_update((((&raw mut (fsm_4p2_regs))) as *mut [u32; 2]), ((1 as i32)) != 0, (1 as u64));
    }
}

// source line 4866
unsafe extern "C" fn wcd939x_reset(mut dev: *mut device) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut rc: i32 = (0 as i32);
    let mut value: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    wcd939x = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(wcd939x)).rst_np).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_reset\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: reset gpio device node not specified\n\0".as_ptr()) as *const u8), ((b"wcd939x_reset\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    value = msm_cdc_pinctrl_get_state((*(wcd939x)).rst_np);
    if ((value) > ((0 as i32))) {
        return (0 as i32);
    }
    wcd_usbss_set_ovp_threshold((((4 as i32)) as u32));
    rc = msm_cdc_pinctrl_select_sleep_state((*(wcd939x)).rst_np);
    if (rc) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_reset\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: wcd sleep state request fail!\n\0".as_ptr()) as *const u8), ((b"wcd939x_reset\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((517 as i32)).wrapping_neg();
    }
    usleep_range((((80 as i32)) as u64), (((85 as i32)) as u64));
    rc = msm_cdc_pinctrl_select_active_state((*(wcd939x)).rst_np);
    if (rc) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_reset\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: wcd active state request fail!\n\0".as_ptr()) as *const u8), ((b"wcd939x_reset\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((517 as i32)).wrapping_neg();
    }
    usleep_range((((80 as i32)) as u64), (((85 as i32)) as u64));
    wcd_usbss_set_ovp_threshold((((6 as i32)) as u32));
    return rc;
}

// source line 4920
unsafe extern "C" fn wcd939x_read_of_property_u32(mut dev: *mut device, mut name: *const u8, mut val: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), name, val);
    if (rc) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: Looking up %s property in node %s failed\n\0".as_ptr()) as *const u8), ((b"wcd939x_read_of_property_u32\0".as_ptr()) as *const u8), name, (*((*(dev)).of_node)).full_name);
 };
    }
    return rc;
}

// source line 4933
unsafe extern "C" fn wcd939x_read_of_property_s32(mut dev: *mut device, mut name: *const u8, mut val: *mut i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = of_property_read_s32((((*(dev)).of_node) as *const device_node), name, val);
    if (rc) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: Looking up %s property in node %s failed\n\0".as_ptr()) as *const u8), ((b"wcd939x_read_of_property_s32\0".as_ptr()) as *const u8), name, (*((*(dev)).of_node)).full_name);
 };
    }
    return rc;
}

// source line 4946
unsafe extern "C" fn wcd939x_dt_parse_micbias_info(mut dev: *mut device, mut mb: *mut wcd939x_micbias_setting) {
    let mut prop_val: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,cdc-micbias1-mv\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        rc = wcd939x_read_of_property_u32(dev, ((b"qcom,cdc-micbias1-mv\0".as_ptr()) as *const u8), (((&raw mut (prop_val))) as *mut u32));
        if (!((rc) != 0)) {
            (*(mb)).micb1_mv = prop_val;
        }
    } else {
        { {
}
_dev_info(((dev) as *const device), ((b"%s: Micbias1 DT property not found\n\0".as_ptr()) as *const u8), ((b"wcd939x_dt_parse_micbias_info\0".as_ptr()) as *const u8));
 };
    }
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,cdc-micbias2-mv\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        rc = wcd939x_read_of_property_u32(dev, ((b"qcom,cdc-micbias2-mv\0".as_ptr()) as *const u8), (((&raw mut (prop_val))) as *mut u32));
        if (!((rc) != 0)) {
            (*(mb)).micb2_mv = prop_val;
        }
    } else {
        { {
}
_dev_info(((dev) as *const device), ((b"%s: Micbias2 DT property not found\n\0".as_ptr()) as *const u8), ((b"wcd939x_dt_parse_micbias_info\0".as_ptr()) as *const u8));
 };
    }
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,cdc-micbias3-mv\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        rc = wcd939x_read_of_property_u32(dev, ((b"qcom,cdc-micbias3-mv\0".as_ptr()) as *const u8), (((&raw mut (prop_val))) as *mut u32));
        if (!((rc) != 0)) {
            (*(mb)).micb3_mv = prop_val;
        }
    } else {
        { {
}
_dev_info(((dev) as *const device), ((b"%s: Micbias3 DT property not found\n\0".as_ptr()) as *const u8), ((b"wcd939x_dt_parse_micbias_info\0".as_ptr()) as *const u8));
 };
    }
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,cdc-micbias4-mv\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        rc = wcd939x_read_of_property_u32(dev, ((b"qcom,cdc-micbias4-mv\0".as_ptr()) as *const u8), (((&raw mut (prop_val))) as *mut u32));
        if (!((rc) != 0)) {
            (*(mb)).micb4_mv = prop_val;
        }
    } else {
        { {
}
_dev_info(((dev) as *const device), ((b"%s: Micbias4 DT property not found\n\0".as_ptr()) as *const u8), ((b"wcd939x_dt_parse_micbias_info\0".as_ptr()) as *const u8));
 };
    }
}

// source line 5005
unsafe extern "C" fn fill_r_common_gnd_buffer(mut usbcss_hs: *mut wcd939x_usbcss_hs_params, mut val: u32) {
    let mut i: u64 = 0 as u64;
    {
        i = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u64)))) { break '__kf_loop_1; }
            (*((((&raw mut (((*(usbcss_hs)).gnd).r_cm_gnd_buffer).data)) as *mut u32)).wrapping_offset((i) as isize)) = val;
        }
    }
}

// source line 5013
unsafe extern "C" fn init_usbcss_hs_params(mut usbcss_hs: *mut wcd939x_usbcss_hs_params) {
    fill_r_common_gnd_buffer(usbcss_hs, (0 as u32));
    (((*(usbcss_hs)).gnd).sbu1).r_gnd_int_fet_mohms = (((183 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu2).r_gnd_int_fet_mohms = (((127 as i32)) as u32);
    (((*(usbcss_hs)).gnd).r_cm_gnd_buffer).write_index = (0 as u64);
    ((*(usbcss_hs)).gnd).rdson_mohms = (((500 as i32)) as u32);
    ((*(usbcss_hs)).gnd).rdson_3p6v_mohms = (((545 as i32)) as u32);
    ((*(usbcss_hs)).gnd).r_gnd_ext_fet_mohms = (0 as u32);
    ((*(usbcss_hs)).gnd).r_common_gnd_mohms = (0 as u32);
    ((*(usbcss_hs)).gnd).r_common_gnd_offset = (0 as i32);
    ((*(usbcss_hs)).gnd).r_common_gnd_margin = (((500 as i32)) as u32);
    ((*(usbcss_hs)).gnd).gnd_ext_fet_delta_mohms = (((45 as i32)) as u32);
    ((*(usbcss_hs)).gnd).gnd_ext_fet_min_mohms = (0 as u32);
    (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route1_mohms = (((5 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route1_mohms = (((5 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route2_mohms = (((330 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route2_mohms = (((330 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_tot_mohms = (0 as u32);
    (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_tot_mohms = (0 as u32);
    (((*(usbcss_hs)).gnd).sbu1).r_gnd_res_tot_mohms = (0 as u32);
    (((*(usbcss_hs)).gnd).sbu2).r_gnd_res_tot_mohms = (0 as u32);
    (((*(usbcss_hs)).aud).l).r_aud_int_fet_mohms = (((290 as i32)) as u32);
    (((*(usbcss_hs)).aud).r).r_aud_int_fet_mohms = (((290 as i32)) as u32);
    (((*(usbcss_hs)).aud).l).r_aud_ext_fet_mohms = (0 as u32);
    (((*(usbcss_hs)).aud).r).r_aud_ext_fet_mohms = (0 as u32);
    (((*(usbcss_hs)).aud).l).r_aud_res_tot_mohms = (0 as u32);
    (((*(usbcss_hs)).aud).r).r_aud_res_tot_mohms = (0 as u32);
    ((*(usbcss_hs)).aud).r_surge_mohms = (((229 as i32)) as u32);
    (((*(usbcss_hs)).aud).l).r_load_eff_mohms = (0 as u32);
    (((*(usbcss_hs)).aud).r).r_load_eff_mohms = (0 as u32);
    (((*(usbcss_hs)).aud).l).zval = (0 as u32);
    (((*(usbcss_hs)).aud).r).zval = (0 as u32);
    (*(usbcss_hs)).zdiffval = (0 as u32);
    (*(usbcss_hs)).diff_slope_factor_times_1000 = (((9898 as i32)) as u32);
    (*(usbcss_hs)).se_slope_factor_times_1000 = (((9906 as i32)) as u32);
    (((*(usbcss_hs)).aud).l).r1 = (((310 as i32)) as u32);
    (((*(usbcss_hs)).aud).r).r1 = (((310 as i32)) as u32);
    (((*(usbcss_hs)).aud).l).r3 = (((1 as i32)) as u32);
    (((*(usbcss_hs)).aud).r).r3 = (((1 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu1).r4 = (((530 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu2).r4 = (((530 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu1).r5 = (((5 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu2).r5 = (((5 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu1).r6 = (((1 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu2).r6 = (((1 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu1).r7 = (((5 as i32)) as u32);
    (((*(usbcss_hs)).gnd).sbu2).r7 = (((5 as i32)) as u32);
    ((*(usbcss_hs)).aud).k_aud_times_100 = (13 as i32);
    ((*(usbcss_hs)).aud).aud_tap_offset = (0 as i32);
    ((*(usbcss_hs)).xtalk).scale_l = (((31 as i32)) as u8);
    ((*(usbcss_hs)).xtalk).alpha_l = (0 as u8);
    ((*(usbcss_hs)).xtalk).scale_r = (((31 as i32)) as u8);
    ((*(usbcss_hs)).xtalk).alpha_r = (0 as u8);
    ((*(usbcss_hs)).xtalk).xtalk_config = (0 as u32);
}

// source line 5070
unsafe extern "C" fn parse_xtalk_param(mut dev: *mut device, mut default_val: u32, mut prop_val_p: *mut u32, mut prop: *mut u8) {
    let mut rc: i32 = (0 as i32);
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((prop) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        rc = wcd939x_read_of_property_u32(dev, ((prop) as *const u8), prop_val_p);
        if (((((!((rc) != 0))) && ((((*(prop_val_p))) <= ((((20000 as i32)) as u32)))))) && ((((*(prop_val_p))) > ((0 as u32))))) {
            return;
        }
        (*(prop_val_p)) = default_val;
        {  };
    } else {
        (*(prop_val_p)) = default_val;
        {  };
    }
}

// source line 5089
unsafe extern "C" fn wcd939x_dt_parse_usbcss_hs_info(mut dev: *mut device, mut usbcss_hs: *mut wcd939x_usbcss_hs_params) {
    let mut prop_val: u32 = (0 as u32);
    let mut r_common_gnd_mohms: u32 = (0 as u32);
    let mut prop_val_signed: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    init_usbcss_hs_params(usbcss_hs);
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,usbcss-hs-xtalk-config\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        rc = wcd939x_read_of_property_u32(dev, ((b"qcom,usbcss-hs-xtalk-config\0".as_ptr()) as *const u8), (((&raw mut (prop_val))) as *mut u32));
        if (((!((rc) != 0))) && (((((((prop_val) == ((0 as u32)))) || (((prop_val) == ((((1 as i32)) as u32)))))) || (((prop_val) == ((((2 as i32)) as u32))))))) {
            ((*(usbcss_hs)).xtalk).xtalk_config = prop_val;
        } else {
            {  };
        }
    } else {
        {  };
    }
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,usbcss-hs-lin-k-aud\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        rc = wcd939x_read_of_property_s32(dev, ((b"qcom,usbcss-hs-lin-k-aud\0".as_ptr()) as *const u8), (((&raw mut (prop_val_signed))) as *mut i32));
        if (((((!((rc) != 0))) && (((prop_val_signed) <= ((10000 as i32)))))) && (((prop_val_signed) >= (((90 as i32)).wrapping_neg())))) {
            ((*(usbcss_hs)).aud).k_aud_times_100 = prop_val_signed;
        } else {
            {  };
        }
    } else {
        {  };
    }
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,usbcss-hs-diff-slope\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        rc = wcd939x_read_of_property_u32(dev, ((b"qcom,usbcss-hs-diff-slope\0".as_ptr()) as *const u8), (((&raw mut (prop_val))) as *mut u32));
        if (((((!((rc) != 0))) && (((prop_val) <= ((((10000 as i32)) as u32)))))) && (((prop_val) >= ((((9800 as i32)) as u32))))) {
            (*(usbcss_hs)).diff_slope_factor_times_1000 = prop_val;
        } else {
            {  };
        }
    } else {
        {  };
    }
    parse_xtalk_param(dev, ((*(usbcss_hs)).gnd).rdson_mohms, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-rdson-6v\0".as_ptr()) as *mut u8));
    ((*(usbcss_hs)).gnd).rdson_mohms = prop_val;
    parse_xtalk_param(dev, ((*(usbcss_hs)).gnd).rdson_3p6v_mohms, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-rdson-3p6v\0".as_ptr()) as *mut u8));
    ((*(usbcss_hs)).gnd).rdson_3p6v_mohms = prop_val;
    ((*(usbcss_hs)).gnd).gnd_ext_fet_delta_mohms = ((((((((*(usbcss_hs)).gnd).rdson_3p6v_mohms).wrapping_sub(((*(usbcss_hs)).gnd).rdson_mohms))) as i32)) as u32);
    parse_xtalk_param(dev, ((*(usbcss_hs)).gnd).r_common_gnd_margin, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-rcom-margin\0".as_ptr()) as *mut u8));
    ((*(usbcss_hs)).gnd).r_common_gnd_margin = prop_val;
    parse_xtalk_param(dev, (((*(usbcss_hs)).aud).l).r1, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-r1-l\0".as_ptr()) as *mut u8));
    (((*(usbcss_hs)).aud).l).r1 = prop_val;
    parse_xtalk_param(dev, (((*(usbcss_hs)).aud).r).r1, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-r1-r\0".as_ptr()) as *mut u8));
    (((*(usbcss_hs)).aud).r).r1 = prop_val;
    parse_xtalk_param(dev, (((*(usbcss_hs)).aud).l).r3, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-r3-l\0".as_ptr()) as *mut u8));
    (((*(usbcss_hs)).aud).l).r3 = prop_val;
    parse_xtalk_param(dev, (((*(usbcss_hs)).aud).r).r3, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-r3-r\0".as_ptr()) as *mut u8));
    (((*(usbcss_hs)).aud).r).r3 = prop_val;
    parse_xtalk_param(dev, (((*(usbcss_hs)).gnd).sbu1).r4, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-r4-sbu1\0".as_ptr()) as *mut u8));
    (((*(usbcss_hs)).gnd).sbu1).r4 = prop_val;
    parse_xtalk_param(dev, (((*(usbcss_hs)).gnd).sbu2).r4, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-r4-sbu2\0".as_ptr()) as *mut u8));
    (((*(usbcss_hs)).gnd).sbu2).r4 = prop_val;
    if ((((*(usbcss_hs)).xtalk).xtalk_config) == ((((2 as i32)) as u32))) {
        parse_xtalk_param(dev, (((*(usbcss_hs)).gnd).sbu1).r5, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-r5-sbu1\0".as_ptr()) as *mut u8));
        (((*(usbcss_hs)).gnd).sbu1).r5 = prop_val;
        parse_xtalk_param(dev, (((*(usbcss_hs)).gnd).sbu2).r5, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-r5-sbu2\0".as_ptr()) as *mut u8));
        (((*(usbcss_hs)).gnd).sbu2).r5 = prop_val;
        (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route1_mohms = (((((*(usbcss_hs)).gnd).sbu1).r5).wrapping_add((((*(usbcss_hs)).gnd).sbu1).r4));
        (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route1_mohms = (((((*(usbcss_hs)).gnd).sbu2).r5).wrapping_add((((*(usbcss_hs)).gnd).sbu2).r4));
        (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route2_mohms = (((125 as i32)) as u32);
        (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route2_mohms = (((125 as i32)) as u32);
    } else {
        if ((((*(usbcss_hs)).xtalk).xtalk_config) == ((((1 as i32)) as u32))) {
            parse_xtalk_param(dev, (((*(usbcss_hs)).gnd).sbu1).r6, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-r6-sbu1\0".as_ptr()) as *mut u8));
            (((*(usbcss_hs)).gnd).sbu1).r6 = prop_val;
            parse_xtalk_param(dev, (((*(usbcss_hs)).gnd).sbu2).r6, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-r6-sbu2\0".as_ptr()) as *mut u8));
            (((*(usbcss_hs)).gnd).sbu2).r6 = prop_val;
            (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route2_mohms = (((((*(usbcss_hs)).gnd).sbu1).r6).wrapping_add((((*(usbcss_hs)).gnd).sbu1).r4));
            (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route2_mohms = (((((*(usbcss_hs)).gnd).sbu2).r6).wrapping_add((((*(usbcss_hs)).gnd).sbu2).r4));
            parse_xtalk_param(dev, (((*(usbcss_hs)).gnd).sbu1).r7, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-r7-sbu1\0".as_ptr()) as *mut u8));
            (((*(usbcss_hs)).gnd).sbu1).r7 = prop_val;
            (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route1_mohms = prop_val;
            parse_xtalk_param(dev, (((*(usbcss_hs)).gnd).sbu2).r7, (((&raw mut (prop_val))) as *mut u32), ((b"qcom,usbcss-hs-r7-sbu2\0".as_ptr()) as *mut u8));
            (((*(usbcss_hs)).gnd).sbu2).r7 = prop_val;
            (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route1_mohms = prop_val;
        }
    }
    (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_tot_mohms = (((((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route1_mohms).wrapping_add((((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route2_mohms));
    (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_tot_mohms = (((((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route1_mohms).wrapping_add((((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route2_mohms));
    (((*(usbcss_hs)).gnd).sbu1).r_gnd_res_tot_mohms = get_r_gnd_res_tot_mohms((((*(usbcss_hs)).gnd).sbu1).r_gnd_int_fet_mohms, ((*(usbcss_hs)).gnd).r_gnd_ext_fet_mohms, (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_tot_mohms);
    (((*(usbcss_hs)).gnd).sbu2).r_gnd_res_tot_mohms = get_r_gnd_res_tot_mohms((((*(usbcss_hs)).gnd).sbu2).r_gnd_int_fet_mohms, ((*(usbcss_hs)).gnd).r_gnd_ext_fet_mohms, (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_tot_mohms);
    (((*(usbcss_hs)).aud).l).r_aud_res_tot_mohms = get_r_aud_res_tot_mohms((((*(usbcss_hs)).aud).l).r_aud_int_fet_mohms, (((*(usbcss_hs)).aud).l).r_aud_ext_fet_mohms, (((*(usbcss_hs)).aud).l).r3);
    (((*(usbcss_hs)).aud).r).r_aud_res_tot_mohms = get_r_aud_res_tot_mohms((((*(usbcss_hs)).aud).r).r_aud_int_fet_mohms, (((*(usbcss_hs)).aud).r).r_aud_ext_fet_mohms, (((*(usbcss_hs)).aud).r).r3);
    r_common_gnd_mohms = ((((*(usbcss_hs)).gnd).rdson_mohms).wrapping_add({ let __a: u32 = (((((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route2_mohms).wrapping_add((((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route2_mohms)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    fill_r_common_gnd_buffer(usbcss_hs, r_common_gnd_mohms);
    if ((((*(usbcss_hs)).gnd).rdson_3p6v_mohms) < ((((200 as i32)) as u32))) {
        ((*(usbcss_hs)).gnd).gnd_ext_fet_min_mohms = (0 as u32);
    } else {
        if ((((((*(usbcss_hs)).gnd).rdson_3p6v_mohms).wrapping_sub((((200 as i32)) as u32)))) < ((((200 as i32)) as u32))) {
            ((*(usbcss_hs)).gnd).gnd_ext_fet_min_mohms = ((((*(usbcss_hs)).gnd).rdson_3p6v_mohms).wrapping_sub((((200 as i32)) as u32)));
        } else {
            ((*(usbcss_hs)).gnd).gnd_ext_fet_min_mohms = (((200 as i32)) as u32);
        }
    }
}

// source line 5259
unsafe extern "C" fn wcd939x_reset_low(mut dev: *mut device) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut rc: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    wcd939x = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(wcd939x)).rst_np).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_reset_low\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: reset gpio device node not specified\n\0".as_ptr()) as *const u8), ((b"wcd939x_reset_low\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    wcd_usbss_set_ovp_threshold((((4 as i32)) as u32));
    rc = msm_cdc_pinctrl_select_sleep_state((*(wcd939x)).rst_np);
    if (rc) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_reset_low\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: wcd sleep state request fail!\n\0".as_ptr()) as *const u8), ((b"wcd939x_reset_low\0".as_ptr()) as *const u8));
 };
            }
        }
        return rc;
    }
    usleep_range((((20 as i32)) as u64), (((30 as i32)) as u64));
    return rc;
}

// source line 5294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_populate_dt_data(mut dev: *mut device) -> *mut wcd939x_pdata {
    let mut pdata: *mut wcd939x_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    pdata = ((devm_kzalloc(dev, (296u64), (3264 as u32))) as *mut wcd939x_pdata);
    if (!(!(pdata).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    }
    (*(pdata)).rst_np = of_parse_phandle((((*(dev)).of_node) as *const device_node), ((b"qcom,wcd-rst-gpio-node\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!((*(pdata)).rst_np).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_populate_dt_data\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: Looking up %s property in node %s failed\n\0".as_ptr()) as *const u8), ((b"wcd939x_populate_dt_data\0".as_ptr()) as *const u8), ((b"qcom,wcd-rst-gpio-node\0".as_ptr()) as *mut u8), (*((*(dev)).of_node)).full_name);
 };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    }
    msm_cdc_get_power_supplies(dev, (((&raw mut (*(pdata)).regulator)) as *mut *mut cdc_regulator), (((&raw mut (*(pdata)).num_supplies)) as *mut i32));
    if (((!(!((*(pdata)).regulator).is_null()))) || ((((*(pdata)).num_supplies) <= ((0 as i32))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_populate_dt_data\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: no power supplies defined for codec\n\0".as_ptr()) as *const u8), ((b"wcd939x_populate_dt_data\0".as_ptr()) as *const u8));
 };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    }
    (*(pdata)).rx_slave = of_parse_phandle((((*(dev)).of_node) as *const device_node), ((b"qcom,rx-slave\0".as_ptr()) as *const u8), (0 as i32));
    (*(pdata)).tx_slave = of_parse_phandle((((*(dev)).of_node) as *const device_node), ((b"qcom,tx-slave\0".as_ptr()) as *const u8), (0 as i32));
    wcd939x_dt_parse_micbias_info(dev, (((&raw mut (*(pdata)).micbias)) as *mut wcd939x_micbias_setting));
    wcd939x_dt_parse_usbcss_hs_info(dev, (((&raw mut (*(pdata)).usbcss_hs)) as *mut wcd939x_usbcss_hs_params));
    return pdata;
}

// source line 5331
unsafe extern "C" fn wcd939x_wd_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_wd_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Watchdog interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wcd939x_wd_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 5375
unsafe extern "C" fn version_to_str(mut version: u32) -> *const u8 {
    match ((version) as i128) {
        0 => '__kf_sw_1: {
            return ((b"WCD939X_1_0\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"WCD939X_1_1\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"WCD939X_2_0\0".as_ptr()) as *const u8);
        },
        _ => {}
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
}

// source line 5388
unsafe extern "C" fn wcd939x_update_regmap_cache(mut wcd939x: *mut wcd939x_priv) {
    if (((*(wcd939x)).version) == ((0 as u32))) {
        return;
    }
    if (((*(wcd939x)).version) >= ((((1 as i32)) as u32))) {
        {
            let mut i: i32 = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
                regmap_write((*(wcd939x)).regmap, ((*((((&raw const (reg_def_1_1))) as *const reg_default)).wrapping_offset((i) as isize))).reg, ((*((((&raw const (reg_def_1_1))) as *const reg_default)).wrapping_offset((i) as isize))).def);
            }
        }
    }
    if (((*(wcd939x)).version) == ((((2 as i32)) as u32))) {
        {
            let mut i: i32 = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((((i) as u64)) < ((1 as u64)))) { break '__kf_loop_2; }
                regmap_write((*(wcd939x)).regmap, ((*((((&raw const (reg_def_2_0))) as *const reg_default)).wrapping_offset((i) as isize))).reg, ((*((((&raw const (reg_def_2_0))) as *const reg_default)).wrapping_offset((i) as isize))).def);
            }
        }
    }
}

// source line 5404
unsafe extern "C" fn wcd939x_handle_swrslv_reset(mut handle: *mut core::ffi::c_void) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = ((handle) as *mut wcd939x_priv);
    let mut sts1: u32 = (0 as u32);
    let mut sts2: u32 = (0 as u32);
    let mut sts3: u32 = (0 as u32);
    if (!(!(wcd939x).is_null())) {
        { {
}
_printk(((b"\x013%s: slave device is not available\n\0".as_ptr()) as *const u8), ((b"wcd939x_handle_swrslv_reset\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    regmap_read((*(wcd939x)).regmap, (((13422 as i32)) as u32), (((&raw mut (sts1))) as *mut u32));
    regmap_read((*(wcd939x)).regmap, (((13423 as i32)) as u32), (((&raw mut (sts2))) as *mut u32));
    regmap_read((*(wcd939x)).regmap, (((13424 as i32)) as u32), (((&raw mut (sts3))) as *mut u32));
    (0 as i32);
    regmap_write((*(wcd939x)).regmap, (((13425 as i32)) as u32), (0 as u32));
    regmap_write((*(wcd939x)).regmap, (((13426 as i32)) as u32), (0 as u32));
    regmap_write((*(wcd939x)).regmap, (((13427 as i32)) as u32), (0 as u32));
    return (0 as i32);
}

// source line 5427
unsafe extern "C" fn wcd939x_bind(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut val: i32 = 0 as i32;
    let mut pdata: *mut wcd939x_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut id1: u8 = 0 as u8;
    let mut status1: u8 = 0 as u8;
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
    static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_err: {
        '__lbl_err_irq: {
            ret = (0 as i32);
            i = (0 as i32);
            val = (0 as i32);
            pdata = ((dev_get_platdata(((dev) as *const device))) as *mut wcd939x_pdata);
            wcd939x = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd939x_priv);
            id1 = (0 as u8);
            status1 = (0 as u8);
            usleep_range((((5000 as i32)) as u64), (((5010 as i32)) as u64));
            ret = component_bind_all(dev, ((wcd939x) as *mut core::ffi::c_void));
            if (ret) != 0 {
                {
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_bind\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: Slave bind failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_bind\0".as_ptr()) as *const u8), ret);
 };
                    }
                }
                return ret;
            }
            (*(wcd939x)).rx_swr_dev = get_matching_swr_slave_device((*(pdata)).rx_slave);
            if (!(!((*(wcd939x)).rx_swr_dev).is_null())) {
                {
                    if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"wcd939x_bind\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: Could not find RX swr slave device\n\0".as_ptr()) as *const u8), ((b"wcd939x_bind\0".as_ptr()) as *const u8));
 };
                    }
                }
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            (*(wcd939x)).tx_swr_dev = get_matching_swr_slave_device((*(pdata)).tx_slave);
            if (!(!((*(wcd939x)).tx_swr_dev).is_null())) {
                {
                    if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"wcd939x_bind\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: Could not find TX swr slave device\n\0".as_ptr()) as *const u8), ((b"wcd939x_bind\0".as_ptr()) as *const u8));
 };
                    }
                }
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            swr_init_port_params((*(wcd939x)).tx_swr_dev, (((4 as i32)) as u32), (((&raw mut (*(wcd939x)).swr_tx_port_params)) as *mut swr_dev_frame_config));
            swr_read((*(wcd939x)).tx_swr_dev, (*((*(wcd939x)).tx_swr_dev)).dev_num, (((13314 as i32)) as u16), (((((&raw mut (id1))) as *mut u8)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
            swr_read((*(wcd939x)).tx_swr_dev, (*((*(wcd939x)).tx_swr_dev)).dev_num, (((12527 as i32)) as u16), (((((&raw mut (status1))) as *mut u8)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
            if ((((id1) as i32)) == ((0 as i32))) {
                (*(wcd939x)).version = (((if (((((status1) as i32)) & ((3 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
            } else {
                if ((((id1) as i32)) == ((1 as i32))) {
                    (*(wcd939x)).version = (((2 as i32)) as u32);
                }
            }
            wcd939x_version = (((*(wcd939x)).version) as i32);
            { {
}
_dev_info(((dev) as *const device), ((b"%s: wcd9395 version: %s\n\0".as_ptr()) as *const u8), ((b"wcd939x_bind\0".as_ptr()) as *const u8), version_to_str((*(wcd939x)).version));
 };
            (wcd939x_regmap_config).readable_reg = Some(wcd939x_readable_register);
            (*(wcd939x)).regmap = __devm_regmap_init_swr((*(wcd939x)).tx_swr_dev, (((((&raw mut (wcd939x_regmap_config))) as *mut regmap_config)) as *const regmap_config), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
            if (!(!((*(wcd939x)).regmap).is_null())) {
                {
                    if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"wcd939x_bind\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: Regmap init failed\n\0".as_ptr()) as *const u8), ((b"wcd939x_bind\0".as_ptr()) as *const u8));
 };
                    }
                }
                break '__lbl_err;
            }
            regmap_read((*(wcd939x)).regmap, (((13505 as i32)) as u32), (((((&raw mut (val))) as *mut i32)) as *mut u32));
            if ((((wcd939x_version) == ((2 as i32)))) && (((val) < ((3 as i32))))) {
                wcd_usbss_update_default_trim();
            }
            wcd939x_update_regmap_cache(wcd939x);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((wcd939x_regmap_irq_chip).num_regs))) { break '__kf_loop_1; }
                    regmap_write((*(wcd939x)).regmap, (((((13428 as i32)).wrapping_add(i))) as u32), (0 as u32));
                }
            }
            (wcd939x_regmap_irq_chip).irq_drv_data = ((wcd939x) as *mut core::ffi::c_void);
            ((*(wcd939x)).irq_info).wcd_regmap_irq_chip = (((&raw mut (wcd939x_regmap_irq_chip))) as *mut regmap_irq_chip);
            ((*(wcd939x)).irq_info).codec_name = ((b"WCD939X\0".as_ptr()) as *mut u8);
            ((*(wcd939x)).irq_info).regmap = (*(wcd939x)).regmap;
            ((*(wcd939x)).irq_info).dev = dev;
            ret = wcd_irq_init((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (((&raw mut (*(wcd939x)).virq)) as *mut *mut irq_domain));
            if (ret) != 0 {
                {
                    if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"wcd939x_bind\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: IRQ init failed: %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_bind\0".as_ptr()) as *const u8), ret);
 };
                    }
                }
                break '__lbl_err;
            }
            (*((*(wcd939x)).tx_swr_dev)).slave_irq = (*(wcd939x)).virq;
            ret = wcd939x_set_micbias_data(wcd939x, pdata);
            if ((ret) < ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"wcd939x_bind\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: bad micbias pdata\n\0".as_ptr()) as *const u8), ((b"wcd939x_bind\0".as_ptr()) as *const u8));
 };
                    }
                }
                break '__lbl_err_irq;
            }
            wcd_request_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (12 as i32), ((b"HPHR PDM WD INT\0".as_ptr()) as *const u8), Some(wcd939x_wd_handle_irq), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            wcd_request_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (11 as i32), ((b"HPHL PDM WD INT\0".as_ptr()) as *const u8), Some(wcd939x_wd_handle_irq), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            wcd_request_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (13 as i32), ((b"EAR PDM WD INT\0".as_ptr()) as *const u8), Some(wcd939x_wd_handle_irq), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            wcd_disable_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (12 as i32));
            wcd_disable_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (11 as i32));
            wcd_disable_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (13 as i32));
            ret = snd_soc_register_component(dev, (((((&raw mut (soc_codec_dev_wcd939x))) as *mut snd_soc_component_driver)) as *const snd_soc_component_driver), (((&raw mut (wcd939x_dai))) as *mut snd_soc_dai_driver), (((1 as u64)) as i32));
            if (ret) != 0 {
                {
                    if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"wcd939x_bind\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: Codec registration failed\n\0".as_ptr()) as *const u8), ((b"wcd939x_bind\0".as_ptr()) as *const u8));
 };
                    }
                }
                break '__lbl_err_irq;
            }
            (*(wcd939x)).dev_up = ((1 as i32)) != 0;
            if (wcd939x_slave_register_notify((*(wcd939x)).tx_swr_dev, Some(wcd939x_handle_swrslv_reset), ((wcd939x) as *mut core::ffi::c_void))) != 0 {
                {  };
            }
            ret = wcd_init_mb_regulator(dev);
            if ((ret) < ((0 as i32))) {
                { {
}
_dev_err(((dev) as *const device), ((b"Initialize wcd mb regulator failed, rc = %d\n\0".as_ptr()) as *const u8), ret);
 };
                ret = (0 as i32);
            }
            return ret;
        } // label: err_irq
        wcd_irq_exit((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (*(wcd939x)).virq);
    } // label: err
    component_unbind_all(dev, ((wcd939x) as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 5564
unsafe extern "C" fn wcd939x_unbind(mut dev: *mut device) {
    let mut wcd939x: *mut wcd939x_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd939x_priv);
    wcd_free_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (12 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (11 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (13 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_irq_exit((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), (*(wcd939x)).virq);
    snd_soc_unregister_component_by_driver(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
    component_unbind_all(dev, ((wcd939x) as *mut core::ffi::c_void));
}

// source line 5586
unsafe extern "C" fn wcd939x_compare_of(mut dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    return (((((*(dev)).of_node) == (((data) as *mut device_node)))) as i32);
}

// source line 5591
unsafe extern "C" fn wcd939x_release_of(mut dev: *mut device, mut data: *mut core::ffi::c_void) {
    of_node_put(((data) as *mut device_node));
}

// source line 5596
unsafe extern "C" fn wcd939x_add_slave_components(mut dev: *mut device, mut matchptr: *mut *mut component_match) -> i32 {
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rx_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut tx_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    np = (*(dev)).of_node;
    rx_node = of_parse_phandle(((np) as *const device_node), ((b"qcom,rx-slave\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(rx_node).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_add_slave_components\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: Rx-slave node not defined\n\0".as_ptr()) as *const u8), ((b"wcd939x_add_slave_components\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    of_node_get(rx_node);
    component_match_add_release(dev, matchptr, Some(wcd939x_release_of), Some(wcd939x_compare_of), ((rx_node) as *mut core::ffi::c_void));
    tx_node = of_parse_phandle(((np) as *const device_node), ((b"qcom,tx-slave\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(tx_node).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_add_slave_components\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: Tx-slave node not defined\n\0".as_ptr()) as *const u8), ((b"wcd939x_add_slave_components\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((19 as i32)).wrapping_neg();
    }
    of_node_get(tx_node);
    component_match_add_release(dev, matchptr, Some(wcd939x_release_of), Some(wcd939x_compare_of), ((tx_node) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 5627
unsafe extern "C" fn wcd939x_probe(mut pdev: *mut platform_device) -> i32 {
    let mut r#match: *mut component_match = (core::ptr::null_mut::<core::ffi::c_void>() as *mut component_match);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut pdata: *mut wcd939x_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    let mut plat_data: *mut wcd_ctrl_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_ctrl_platform_data);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ret: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_static_supplies: {
        '__lbl_err_supplies: {
            '__lbl_err_lock_init: {
                r#match = (core::ptr::null_mut::<core::ffi::c_void>() as *mut component_match);
                wcd939x = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
                pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
                plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_ctrl_platform_data);
                dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                wcd939x = ((devm_kzalloc(dev, (3240u64), (3264 as u32))) as *mut wcd939x_priv);
                if (!(!(wcd939x).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                dev_set_drvdata(dev, ((wcd939x) as *mut core::ffi::c_void));
                (*(wcd939x)).dev = dev;
                pdata = wcd939x_populate_dt_data(dev);
                if (!(!(pdata).is_null())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: Fail to obtain platform data\n\0".as_ptr()) as *const u8), ((b"wcd939x_probe\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                (*(dev)).platform_data = ((pdata) as *mut core::ffi::c_void);
                (*(wcd939x)).rst_np = (*(pdata)).rst_np;
                ret = msm_cdc_init_supplies(dev, (((&raw mut (*(wcd939x)).supplies)) as *mut *mut regulator_bulk_data), (*(pdata)).regulator, (*(pdata)).num_supplies);
                if (!(!((*(wcd939x)).supplies).is_null())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: Cannot init wcd supplies\n\0".as_ptr()) as *const u8), ((b"wcd939x_probe\0".as_ptr()) as *const u8));
 };
                    return ret;
                }
                plat_data = ((dev_get_platdata((((*(dev)).parent) as *const device))) as *mut wcd_ctrl_platform_data);
                if (!(!(plat_data).is_null())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: platform data from parent is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_probe\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                (*(wcd939x)).handle = (*(plat_data)).handle;
                if (!(!((*(wcd939x)).handle).is_null())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: handle is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_probe\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                (*(wcd939x)).update_wcd_event = (*(plat_data)).update_wcd_event;
                if (!(((*(wcd939x)).update_wcd_event).is_some())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: update_wcd_event api is null!\n\0".as_ptr()) as *const u8), ((b"wcd939x_probe\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                (*(wcd939x)).register_notifier = (*(plat_data)).register_notifier;
                if (!(((*(wcd939x)).register_notifier).is_some())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: register_notifier api is null!\n\0".as_ptr()) as *const u8), ((b"wcd939x_probe\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                ret = msm_cdc_enable_static_supplies((((&raw mut (*(pdev)).dev)) as *mut device), (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies);
                if (ret) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: wcd static supply enable failed!\n\0".as_ptr()) as *const u8), ((b"wcd939x_probe\0".as_ptr()) as *const u8));
 };
                    return ret;
                }
                if msm_cdc_is_ondemand_supply((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-px\0".as_ptr()) as *mut u8)) {
                    ret = msm_cdc_enable_ondemand_supply((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-px\0".as_ptr()) as *mut u8));
                    if (ret) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s: vdd px supply enable failed!\n\0".as_ptr()) as *const u8), ((b"wcd939x_probe\0".as_ptr()) as *const u8));
 };
                        break '__lbl_err_static_supplies;
                    }
                }
                ret = wcd939x_parse_port_mapping(dev, ((b"qcom,rx_swr_ch_map\0".as_ptr()) as *mut u8), (((1 as i32)) as u8));
                { let __old = ret; let __nv = (__old | (wcd939x_parse_port_mapping(dev, ((b"qcom,tx_swr_ch_map\0".as_ptr()) as *mut u8), (0 as u8)))); ret = __nv; __nv };
                if (ret) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"Failed to read port mapping\n\0".as_ptr()) as *const u8));
 };
                    break '__lbl_err_supplies;
                }
                ret = wcd939x_parse_port_params(dev, ((b"qcom,swr-tx-port-params\0".as_ptr()) as *mut u8), (0 as u8));
                if (ret) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"Failed to read port params\n\0".as_ptr()) as *const u8));
 };
                    break '__lbl_err_supplies;
                }
                {
                    __mutex_init((((&raw mut (*(wcd939x)).wakeup_lock)) as *mut mutex), ((b"&wcd939x->wakeup_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                {
                    __mutex_init((((&raw mut (*(wcd939x)).micb_lock)) as *mut mutex), ((b"&wcd939x->micb_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                }
                ret = wcd939x_add_slave_components(dev, (((&raw mut (r#match))) as *mut *mut component_match));
                if (ret) != 0 {
                    break '__lbl_err_lock_init;
                }
                ret = wcd939x_reset(dev);
                if ((ret) == (((517 as i32)).wrapping_neg())) {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: wcd reset failed!\n\0".as_ptr()) as *const u8), ((b"wcd939x_probe\0".as_ptr()) as *const u8));
 };
                    break '__lbl_err_lock_init;
                }
                (*(wcd939x)).wakeup = Some(wcd939x_wakeup);
                return component_master_add_with_match(dev, (((&raw const (wcd939x_comp_ops))) as *const component_master_ops), r#match);
            } // label: err_lock_init
            mutex_destroy((((&raw mut (*(wcd939x)).micb_lock)) as *mut mutex));
            mutex_destroy((((&raw mut (*(wcd939x)).wakeup_lock)) as *mut mutex));
        } // label: err_supplies
        if msm_cdc_is_ondemand_supply((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-px\0".as_ptr()) as *mut u8)) {
            msm_cdc_disable_ondemand_supply((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-px\0".as_ptr()) as *mut u8));
        }
    } // label: err_static_supplies
    msm_cdc_release_supplies((((&raw mut (*(pdev)).dev)) as *mut device), (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies);
    (*(pdata)).regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdc_regulator);
    (*(pdata)).num_supplies = (0 as i32);
    return ret;
    0 as i32
}

// source line 5758
unsafe extern "C" fn wcd939x_remove(mut pdev: *mut platform_device) {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    wcd939x = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut wcd939x_priv);
    component_master_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (wcd939x_comp_ops))) as *const component_master_ops));
    mutex_destroy((((&raw mut (*(wcd939x)).micb_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(wcd939x)).wakeup_lock)) as *mut mutex));
    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 5771
unsafe extern "C" fn wcd939x_suspend(mut dev: *mut device) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut ret: i32 = (0 as i32);
    let mut pdata: *mut wcd939x_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    wcd939x = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    pdata = ((dev_get_platdata((((*(wcd939x)).dev) as *const device))) as *mut wcd939x_pdata);
    if (!(!(pdata).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_suspend\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: pdata is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_suspend\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ret = msm_cdc_disable_ondemand_supply((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-buck\0".as_ptr()) as *mut u8));
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_suspend\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: vdd buck is not disabled\n\0".as_ptr()) as *const u8), ((b"wcd939x_suspend\0".as_ptr()) as *const u8));
 };
                }
            }
            return (0 as i32);
        }
        clear_bit((((4 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
    }
    if ((((((*(wcd939x)).dapm_bias_off) as i32)) != 0) || (((!((*(wcd939x)).component).is_null()) && (((snd_soc_dapm_get_bias_level(snd_soc_component_to_dapm((*(wcd939x)).component))) == ((0 as u32))))))) {
        msm_cdc_set_supplies_lpm_mode((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((1 as i32)) != 0);
        set_bit((((8 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
        if msm_cdc_is_ondemand_supply((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-px\0".as_ptr()) as *mut u8)) {
            if (((((msm_cdc_supply_supports_retention_mode((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-px\0".as_ptr()) as *mut u8))) as i32)) != 0) && ((((msm_cdc_check_supply_vote((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-px\0".as_ptr()) as *mut u8))) as i32)) != 0)) {
                ret = msm_cdc_disable_ondemand_supply((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-px\0".as_ptr()) as *mut u8));
                if (ret) != 0 {
                    {  };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 5835
unsafe extern "C" fn wcd939x_resume(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut pdata: *mut wcd939x_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    wcd939x = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    pdata = ((dev_get_platdata((((*(wcd939x)).dev) as *const device))) as *mut wcd939x_pdata);
    if (!(!(pdata).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_resume\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: pdata is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_resume\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if msm_cdc_is_ondemand_supply((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-px\0".as_ptr()) as *mut u8)) {
        if (((((msm_cdc_supply_supports_retention_mode((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-px\0".as_ptr()) as *mut u8))) as i32)) != 0) && ((!(msm_cdc_check_supply_vote((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-px\0".as_ptr()) as *mut u8)))))) {
            ret = msm_cdc_enable_ondemand_supply((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-px\0".as_ptr()) as *mut u8));
            if (ret) != 0 {
                {  };
            }
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        msm_cdc_set_supplies_lpm_mode((*(wcd939x)).dev, (*(wcd939x)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((0 as i32)) != 0);
        clear_bit((((8 as i32)) as i64), (((((&raw mut (*(wcd939x)).status_mask)) as *mut u64)) as *mut u64));
    }
    return (0 as i32);
}

// source line 92
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn wcd939x_codec_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (wcd939x_codec_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"wcd939x_dlkm\0".as_ptr()) as *const u8));
}

// source line 100
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn wcd939x_codec_driver_exit() {
    platform_driver_unregister((((&raw mut (wcd939x_codec_driver))) as *mut platform_driver));
}

