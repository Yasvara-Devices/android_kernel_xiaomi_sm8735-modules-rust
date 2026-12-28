// ===========================================================================
// LAYER 1: Module Core Logic — wcd9378
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcd9378/wcd9378.c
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
    pub static analog_gain: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((4 as i32)) as u32);
__init[1] = (((8u64)) as u32);
__init[2] = (0 as u32);
__init[3] = (((3000 as i32)) as u32);
__init } };
    pub static sys_usage: [i32; 13] = unsafe { { let mut __init: [i32; 13] = core::mem::zeroed();
__init[0] = (3221 as i32);
__init[1] = (4775 as i32);
__init[2] = (3225 as i32);
__init[3] = (6827 as i32);
__init[4] = (2196 as i32);
__init[5] = (4518 as i32);
__init[6] = (2200 as i32);
__init[7] = (4523 as i32);
__init[8] = (4714 as i32);
__init[9] = (4459 as i32);
__init[10] = (7335 as i32);
__init[11] = (4501 as i32);
__init[12] = (4758 as i32);
__init } };
    pub static wcd9378_regmap_irqs: [regmap_irq; 21] = unsafe { { let mut __init: [regmap_irq; 21] = core::mem::zeroed();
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
__init[11].mask = (((8 as i32)) as u32);
__init[12].reg_offset = (((1 as i32)) as u32);
__init[12].mask = (((16 as i32)) as u32);
__init[13].reg_offset = (((1 as i32)) as u32);
__init[13].mask = (((32 as i32)) as u32);
__init[14].reg_offset = (((1 as i32)) as u32);
__init[14].mask = (((64 as i32)) as u32);
__init[15].reg_offset = (((1 as i32)) as u32);
__init[15].mask = (((128 as i32)) as u32);
__init[16].reg_offset = (((2 as i32)) as u32);
__init[16].mask = (((1 as i32)) as u32);
__init[17].reg_offset = (((2 as i32)) as u32);
__init[17].mask = (((2 as i32)) as u32);
__init[18].reg_offset = (((2 as i32)) as u32);
__init[18].mask = (((4 as i32)) as u32);
__init[19].reg_offset = (((2 as i32)) as u32);
__init[19].mask = (((8 as i32)) as u32);
__init[20].reg_offset = (((2 as i32)) as u32);
__init[20].mask = (((64 as i32)) as u32);
__init } };
    pub static mut wcd9378_regmap_irq_chip: regmap_irq_chip = unsafe { { let mut __init: regmap_irq_chip = core::mem::zeroed();
__init.name = ((b"wcd9378\0".as_ptr()) as *const u8);
__init.irqs = (((&raw const (wcd9378_regmap_irqs))) as *const regmap_irq);
__init.num_irqs = (((21 as u64)) as i32);
__init.num_regs = (3 as i32);
__init.status_base = (((88 as i32)) as u32);
__init.unmask_base = (((92 as i32)) as u32);
__init.ack_base = (((88 as i32)) as u32);
regmap_irq_chip::__bf_set_use_ack(&raw mut __init, (((1 as i32)) as u32));
regmap_irq_chip::__bf_set_runtime_pm(&raw mut __init, (0 as u32));
__init.handle_post_irq = Some(wcd9378_handle_post_irq);
__init.irq_drv_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut loopback_mode_text: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"NO_LP\0".as_ptr()) as *const u8);
__init[1] = ((b"SWR_LP1\0".as_ptr()) as *const u8);
__init[2] = ((b"SWR_LP2\0".as_ptr()) as *const u8);
__init[3] = ((b"SWR_LP3\0".as_ptr()) as *const u8);
__init } };
    pub static loopback_mode_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((4 as u64)) as u32);
__init.texts = (((&raw mut (loopback_mode_text))) as *const *const u8);
__init } };
    pub static mut aux_dsm_text: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"TX2->AUX\0".as_ptr()) as *const u8);
__init[1] = ((b"TX3->AUX\0".as_ptr()) as *const u8);
__init[2] = ((b"TX0->AUX\0".as_ptr()) as *const u8);
__init[3] = ((b"TX1->AUX\0".as_ptr()) as *const u8);
__init } };
    pub static aux_dsm_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((4 as u64)) as u32);
__init.texts = (((&raw mut (aux_dsm_text))) as *const *const u8);
__init } };
    pub static mut hph_dsm_text: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"HPH_DSM_IN0\0".as_ptr()) as *const u8);
__init[1] = ((b"HPH_DSM_IN1\0".as_ptr()) as *const u8);
__init[2] = ((b"HPH_DSM_IN2\0".as_ptr()) as *const u8);
__init[3] = ((b"HPH_DSM_IN3\0".as_ptr()) as *const u8);
__init } };
    pub static hph_dsm_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((4 as u64)) as u32);
__init.texts = (((&raw mut (hph_dsm_text))) as *const *const u8);
__init } };
    pub static mut tx_mode_mux_text: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"ADC_INVALID\0".as_ptr()) as *const u8);
__init[1] = ((b"ADC_HIFI\0".as_ptr()) as *const u8);
__init[2] = ((b"ADC_NORMAL\0".as_ptr()) as *const u8);
__init[3] = ((b"ADC_LP\0".as_ptr()) as *const u8);
__init } };
    pub static tx_mode_mux_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((4 as u64)) as u32);
__init.texts = (((&raw mut (tx_mode_mux_text))) as *const *const u8);
__init } };
    pub static mut rx2_mode_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"HP\0".as_ptr()) as *const u8);
__init[1] = ((b"NORMAL\0".as_ptr()) as *const u8);
__init } };
    pub static rx2_mode_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (rx2_mode_text))) as *const *const u8);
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
    pub static mut ear_pa_gain_text: [*const u8; 17] = unsafe { { let mut __init: [*const u8; 17] = core::mem::zeroed();
__init[0] = ((b"GAIN_6DB\0".as_ptr()) as *const u8);
__init[1] = ((b"GAIN_4P5DB\0".as_ptr()) as *const u8);
__init[2] = ((b"GAIN_3DB\0".as_ptr()) as *const u8);
__init[3] = ((b"GAIN_1P5DB\0".as_ptr()) as *const u8);
__init[4] = ((b"GAIN_0DB\0".as_ptr()) as *const u8);
__init[5] = ((b"GAIN_M1P5DB\0".as_ptr()) as *const u8);
__init[6] = ((b"GAIN_M3DB\0".as_ptr()) as *const u8);
__init[7] = ((b"GAIN_M4P5DB\0".as_ptr()) as *const u8);
__init[8] = ((b"GAIN_M6DB\0".as_ptr()) as *const u8);
__init[9] = ((b"GAIN_M7P5DB\0".as_ptr()) as *const u8);
__init[10] = ((b"GAIN_M9DB\0".as_ptr()) as *const u8);
__init[11] = ((b"GAIN_M10P5DB\0".as_ptr()) as *const u8);
__init[12] = ((b"GAIN_M12DB\0".as_ptr()) as *const u8);
__init[13] = ((b"GAIN_M13P5DB\0".as_ptr()) as *const u8);
__init[14] = ((b"GAIN_M15DB\0".as_ptr()) as *const u8);
__init[15] = ((b"GAIN_M16P5DB\0".as_ptr()) as *const u8);
__init[16] = ((b"GAIN_M18DB\0".as_ptr()) as *const u8);
__init } };
    pub static ear_pa_gain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((17 as u64)) as u32);
__init.texts = (((&raw mut (ear_pa_gain_text))) as *const *const u8);
__init } };
    pub static mut aux_pa_gain_text: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"GAIN_6DB\0".as_ptr()) as *const u8);
__init[1] = ((b"GAIN_4P5DB\0".as_ptr()) as *const u8);
__init[2] = ((b"GAIN_3DB\0".as_ptr()) as *const u8);
__init[3] = ((b"GAIN_1P5DB\0".as_ptr()) as *const u8);
__init[4] = ((b"GAIN_0DB\0".as_ptr()) as *const u8);
__init[5] = ((b"GAIN_M1P5DB\0".as_ptr()) as *const u8);
__init[6] = ((b"GAIN_M3DB\0".as_ptr()) as *const u8);
__init[7] = ((b"GAIN_M4P5DB\0".as_ptr()) as *const u8);
__init[8] = ((b"GAIN_M6DB\0".as_ptr()) as *const u8);
__init } };
    pub static aux_pa_gain_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((9 as u64)) as u32);
__init.texts = (((&raw mut (aux_pa_gain_text))) as *const *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut tx_master_ch_text: [*const u8; 14] = unsafe { { let mut __init: [*const u8; 14] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"SWRM_TX1_CH1\0".as_ptr()) as *const u8);
__init[2] = ((b"SWRM_TX1_CH2\0".as_ptr()) as *const u8);
__init[3] = ((b"SWRM_TX1_CH3\0".as_ptr()) as *const u8);
__init[4] = ((b"SWRM_TX1_CH4\0".as_ptr()) as *const u8);
__init[5] = ((b"SWRM_TX2_CH1\0".as_ptr()) as *const u8);
__init[6] = ((b"SWRM_TX2_CH2\0".as_ptr()) as *const u8);
__init[7] = ((b"SWRM_TX2_CH3\0".as_ptr()) as *const u8);
__init[8] = ((b"SWRM_TX2_CH4\0".as_ptr()) as *const u8);
__init[9] = ((b"SWRM_TX3_CH1\0".as_ptr()) as *const u8);
__init[10] = ((b"SWRM_TX3_CH2\0".as_ptr()) as *const u8);
__init[11] = ((b"SWRM_TX3_CH3\0".as_ptr()) as *const u8);
__init[12] = ((b"SWRM_TX3_CH4\0".as_ptr()) as *const u8);
__init[13] = ((b"SWRM_PCM_IN\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    pub static tx_master_ch_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((14 as u64)) as u32);
__init.texts = (((&raw mut (tx_master_ch_text))) as *const *const u8);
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
__init.max = (20 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_4: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1075314702 as i32);
__init.rreg = (1075314702 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (20 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_5: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1075314703 as i32);
__init.rreg = (1075314703 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (20 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_6: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1075314704 as i32);
__init.rreg = (1075314704 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (20 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static wcd9378_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 27]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 27]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"HPHL_COMP Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(wcd9378_get_compander);
(*__p)[0].put = Some(wcd9378_set_compander);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"HPHR_COMP Switch\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(wcd9378_get_compander);
(*__p)[1].put = Some(wcd9378_set_compander);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"ADC2_BCS Disable\0".as_ptr()) as *const u8);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(wcd9378_bcs_get);
(*__p)[2].put = Some(wcd9378_bcs_put);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"LOOPBACK Mode\0".as_ptr()) as *const u8);
(*__p)[3].info = Some(snd_soc_info_enum_double);
(*__p)[3].get = Some(wcd9378_loopback_mode_get);
(*__p)[3].put = Some(wcd9378_loopback_mode_put);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (loopback_mode_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"AUX_LB_IN SEL\0".as_ptr()) as *const u8);
(*__p)[4].info = Some(snd_soc_info_enum_double);
(*__p)[4].get = Some(wcd9378_aux_dsm_get);
(*__p)[4].put = Some(wcd9378_aux_dsm_put);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (aux_dsm_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"HPH_LB_IN SEL\0".as_ptr()) as *const u8);
(*__p)[5].info = Some(snd_soc_info_enum_double);
(*__p)[5].get = Some(wcd9378_hph_dsm_get);
(*__p)[5].put = Some(wcd9378_hph_dsm_put);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (hph_dsm_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"TX0 MODE\0".as_ptr()) as *const u8);
(*__p)[6].info = Some(snd_soc_info_enum_double);
(*__p)[6].get = Some(wcd9378_tx_mode_get);
(*__p)[6].put = Some(wcd9378_tx_mode_put);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"TX1 MODE\0".as_ptr()) as *const u8);
(*__p)[7].info = Some(snd_soc_info_enum_double);
(*__p)[7].get = Some(wcd9378_tx_mode_get);
(*__p)[7].put = Some(wcd9378_tx_mode_put);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[8].iface = (2 as i32);
(*__p)[8].name = ((b"TX2 MODE\0".as_ptr()) as *const u8);
(*__p)[8].info = Some(snd_soc_info_enum_double);
(*__p)[8].get = Some(wcd9378_tx_mode_get);
(*__p)[8].put = Some(wcd9378_tx_mode_put);
*((&raw mut (*__p)[8].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[9].iface = (2 as i32);
(*__p)[9].name = ((b"RX2 Mode\0".as_ptr()) as *const u8);
(*__p)[9].info = Some(snd_soc_info_enum_double);
(*__p)[9].get = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
(*__p)[9].put = Some(wcd9378_rx2_mode_put);
*((&raw mut (*__p)[9].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx2_mode_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[10].iface = (2 as i32);
(*__p)[10].name = ((b"RX HPH Mode\0".as_ptr()) as *const u8);
(*__p)[10].info = Some(snd_soc_info_enum_double);
(*__p)[10].get = Some(wcd9378_rx_hph_mode_get);
(*__p)[10].put = Some(wcd9378_rx_hph_mode_put);
*((&raw mut (*__p)[10].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_hph_mode_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[11].iface = (2 as i32);
(*__p)[11].name = ((b"HPH Volume\0".as_ptr()) as *const u8);
(*__p)[11].info = Some(snd_soc_info_volsw);
(*__p)[11].get = Some(wcd9378_hph_get_gain);
(*__p)[11].put = Some(wcd9378_hph_put_gain);
*((&raw mut (*__p)[11].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_3))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[12].iface = (2 as i32);
(*__p)[12].name = ((b"EAR_PA Gain\0".as_ptr()) as *const u8);
(*__p)[12].info = Some(snd_soc_info_enum_double);
(*__p)[12].get = Some(wcd9378_ear_pa_gain_get);
(*__p)[12].put = Some(wcd9378_ear_pa_gain_put);
*((&raw mut (*__p)[12].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (ear_pa_gain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[13].iface = (2 as i32);
(*__p)[13].name = ((b"AUX_PA Gain\0".as_ptr()) as *const u8);
(*__p)[13].info = Some(snd_soc_info_enum_double);
(*__p)[13].get = Some(wcd9378_aux_pa_gain_get);
(*__p)[13].put = Some(wcd9378_aux_pa_gain_put);
*((&raw mut (*__p)[13].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (aux_pa_gain_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[14].iface = (2 as i32);
(*__p)[14].name = ((b"ADC1 Volume\0".as_ptr()) as *const u8);
(*__p)[14].access = (((19 as i32)) as u32);
(*__p)[14].tlv.p = (((&raw const (analog_gain))) as *const u32);
(*__p)[14].info = Some(snd_soc_info_volsw);
(*__p)[14].get = Some(snd_soc_get_volsw);
(*__p)[14].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[14].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_4))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[15].iface = (2 as i32);
(*__p)[15].name = ((b"ADC2 Volume\0".as_ptr()) as *const u8);
(*__p)[15].access = (((19 as i32)) as u32);
(*__p)[15].tlv.p = (((&raw const (analog_gain))) as *const u32);
(*__p)[15].info = Some(snd_soc_info_volsw);
(*__p)[15].get = Some(snd_soc_get_volsw);
(*__p)[15].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[15].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_5))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[16].iface = (2 as i32);
(*__p)[16].name = ((b"ADC3 Volume\0".as_ptr()) as *const u8);
(*__p)[16].access = (((19 as i32)) as u32);
(*__p)[16].tlv.p = (((&raw const (analog_gain))) as *const u32);
(*__p)[16].info = Some(snd_soc_info_volsw);
(*__p)[16].get = Some(snd_soc_get_volsw);
(*__p)[16].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[16].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_6))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[17].iface = (2 as i32);
(*__p)[17].name = ((b"ADC1 ChMap\0".as_ptr()) as *const u8);
(*__p)[17].info = Some(snd_soc_info_enum_double);
(*__p)[17].get = Some(wcd9378_tx_master_ch_get);
(*__p)[17].put = Some(wcd9378_tx_master_ch_put);
*((&raw mut (*__p)[17].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[18].iface = (2 as i32);
(*__p)[18].name = ((b"ADC2 ChMap\0".as_ptr()) as *const u8);
(*__p)[18].info = Some(snd_soc_info_enum_double);
(*__p)[18].get = Some(wcd9378_tx_master_ch_get);
(*__p)[18].put = Some(wcd9378_tx_master_ch_put);
*((&raw mut (*__p)[18].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[19].iface = (2 as i32);
(*__p)[19].name = ((b"ADC3 ChMap\0".as_ptr()) as *const u8);
(*__p)[19].info = Some(snd_soc_info_enum_double);
(*__p)[19].get = Some(wcd9378_tx_master_ch_get);
(*__p)[19].put = Some(wcd9378_tx_master_ch_put);
*((&raw mut (*__p)[19].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[20].iface = (2 as i32);
(*__p)[20].name = ((b"DMIC0 ChMap\0".as_ptr()) as *const u8);
(*__p)[20].info = Some(snd_soc_info_enum_double);
(*__p)[20].get = Some(wcd9378_tx_master_ch_get);
(*__p)[20].put = Some(wcd9378_tx_master_ch_put);
*((&raw mut (*__p)[20].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[21].iface = (2 as i32);
(*__p)[21].name = ((b"DMIC1 ChMap\0".as_ptr()) as *const u8);
(*__p)[21].info = Some(snd_soc_info_enum_double);
(*__p)[21].get = Some(wcd9378_tx_master_ch_get);
(*__p)[21].put = Some(wcd9378_tx_master_ch_put);
*((&raw mut (*__p)[21].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[22].iface = (2 as i32);
(*__p)[22].name = ((b"MBHC ChMap\0".as_ptr()) as *const u8);
(*__p)[22].info = Some(snd_soc_info_enum_double);
(*__p)[22].get = Some(wcd9378_tx_master_ch_get);
(*__p)[22].put = Some(wcd9378_tx_master_ch_put);
*((&raw mut (*__p)[22].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[23].iface = (2 as i32);
(*__p)[23].name = ((b"DMIC2 ChMap\0".as_ptr()) as *const u8);
(*__p)[23].info = Some(snd_soc_info_enum_double);
(*__p)[23].get = Some(wcd9378_tx_master_ch_get);
(*__p)[23].put = Some(wcd9378_tx_master_ch_put);
*((&raw mut (*__p)[23].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[24].iface = (2 as i32);
(*__p)[24].name = ((b"DMIC3 ChMap\0".as_ptr()) as *const u8);
(*__p)[24].info = Some(snd_soc_info_enum_double);
(*__p)[24].get = Some(wcd9378_tx_master_ch_get);
(*__p)[24].put = Some(wcd9378_tx_master_ch_put);
*((&raw mut (*__p)[24].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[25].iface = (2 as i32);
(*__p)[25].name = ((b"DMIC4 ChMap\0".as_ptr()) as *const u8);
(*__p)[25].info = Some(snd_soc_info_enum_double);
(*__p)[25].get = Some(wcd9378_tx_master_ch_get);
(*__p)[25].put = Some(wcd9378_tx_master_ch_put);
*((&raw mut (*__p)[25].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[26].iface = (2 as i32);
(*__p)[26].name = ((b"DMIC5 ChMap\0".as_ptr()) as *const u8);
(*__p)[26].info = Some(snd_soc_info_enum_double);
(*__p)[26].get = Some(wcd9378_tx_master_ch_get);
(*__p)[26].put = Some(wcd9378_tx_master_ch_put);
*((&raw mut (*__p)[26].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (tx_master_ch_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_7: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_7))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static amic2_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_8))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_9: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_9))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static amic4_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_10))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_11: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_11))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static va_amic2_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_12))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_13: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_13))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static va_amic4_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_14))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static dmic1_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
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
    pub static dmic2_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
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
    pub static dmic3_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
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
    pub static dmic4_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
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
    pub static dmic5_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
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
    pub static dmic6_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_20))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut adc1_mux_text: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"CH1_AMIC_DISABLE\0".as_ptr()) as *const u8);
__init[1] = ((b"CH1_AMIC1\0".as_ptr()) as *const u8);
__init[2] = ((b"CH1_AMIC2\0".as_ptr()) as *const u8);
__init[3] = ((b"CH1_AMIC3\0".as_ptr()) as *const u8);
__init[4] = ((b"CH1_AMIC4\0".as_ptr()) as *const u8);
__init } };
    pub static mut adc2_mux_text: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"CH2_AMIC_DISABLE\0".as_ptr()) as *const u8);
__init[1] = ((b"CH2_AMIC1\0".as_ptr()) as *const u8);
__init[2] = ((b"CH2_AMIC2\0".as_ptr()) as *const u8);
__init[3] = ((b"CH2_AMIC3\0".as_ptr()) as *const u8);
__init[4] = ((b"CH2_AMIC4\0".as_ptr()) as *const u8);
__init } };
    pub static mut adc3_mux_text: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"CH3_AMIC_DISABLE\0".as_ptr()) as *const u8);
__init[1] = ((b"CH3_AMIC1\0".as_ptr()) as *const u8);
__init[2] = ((b"CH3_AMIC3\0".as_ptr()) as *const u8);
__init[3] = ((b"CH3_AMIC4\0".as_ptr()) as *const u8);
__init } };
    pub static mut ear_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"RX0\0".as_ptr()) as *const u8);
__init[1] = ((b"RX2\0".as_ptr()) as *const u8);
__init } };
    pub static mut aux_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"RX1\0".as_ptr()) as *const u8);
__init[1] = ((b"RX2\0".as_ptr()) as *const u8);
__init } };
    pub static adc1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1075314990 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((5 as u64)) as u32);
__init.texts = (((&raw mut (adc1_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static adc2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1075314990 as i32);
__init.shift_l = (((3 as i32)) as u8);
__init.shift_r = (((3 as i32)) as u8);
__init.items = (((5 as u64)) as u32);
__init.texts = (((&raw mut (adc2_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static adc3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1075314991 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((4 as u64)) as u32);
__init.texts = (((&raw mut (adc3_mux_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static ear_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1075315791 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (ear_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static aux_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (1075315791 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (aux_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static tx_adc1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"ADC1 MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (adc1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_adc2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"ADC2 MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (adc2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static tx_adc3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"ADC3 MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (adc3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static ear_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"EAR Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (ear_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static aux_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"AUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (aux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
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
    pub static dac1_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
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
    pub static dac2_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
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
    pub static ear_mixer_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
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
    pub static aux_mixer_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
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
    pub static hphl_rdac_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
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
    pub static hphr_rdac_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"Switch\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_26))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static wcd9378_dapm_widgets: [snd_soc_dapm_widget; 76] = unsafe { { let mut __init: [snd_soc_dapm_widget; 76] = core::mem::zeroed();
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
__init[4].name = ((b"VA AMIC1\0".as_ptr()) as *const u8);
__init[4].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[4].num_kcontrols = (0 as i32);
__init[4].reg = ((1 as i32)).wrapping_neg();
__init[5].id = (0 as u32);
__init[5].name = ((b"VA AMIC2\0".as_ptr()) as *const u8);
__init[5].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[5].num_kcontrols = (0 as i32);
__init[5].reg = ((1 as i32)).wrapping_neg();
__init[6].id = (0 as u32);
__init[6].name = ((b"VA AMIC3\0".as_ptr()) as *const u8);
__init[6].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[6].num_kcontrols = (0 as i32);
__init[6].reg = ((1 as i32)).wrapping_neg();
__init[7].id = (0 as u32);
__init[7].name = ((b"VA AMIC4\0".as_ptr()) as *const u8);
__init[7].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[7].num_kcontrols = (0 as i32);
__init[7].reg = ((1 as i32)).wrapping_neg();
__init[8].id = (0 as u32);
__init[8].name = ((b"IN1_HPHL\0".as_ptr()) as *const u8);
__init[8].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[8].num_kcontrols = (0 as i32);
__init[8].reg = ((1 as i32)).wrapping_neg();
__init[9].id = (0 as u32);
__init[9].name = ((b"IN2_HPHR\0".as_ptr()) as *const u8);
__init[9].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[9].num_kcontrols = (0 as i32);
__init[9].reg = ((1 as i32)).wrapping_neg();
__init[10].id = (0 as u32);
__init[10].name = ((b"IN3_AUX\0".as_ptr()) as *const u8);
__init[10].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[10].num_kcontrols = (0 as i32);
__init[10].reg = ((1 as i32)).wrapping_neg();
__init[11].id = (((5 as i32)) as u32);
__init[11].name = ((b"TX0 SEQUENCER\0".as_ptr()) as *const u8);
__init[11].reg = ((1 as i32)).wrapping_neg();
__init[11].mask = (((1 as i32)) as u32);
__init[11].shift = (((30 as i32)) as u8);
__init[11].on_val = (((1 as i32)) as u32);
__init[11].off_val = (0 as u32);
__init[11].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[11].num_kcontrols = (0 as i32);
__init[11].event = Some(wcd9378_tx_sequencer_enable);
__init[11].event_flags = (((9 as i32)) as u16);
__init[12].id = (((5 as i32)) as u32);
__init[12].name = ((b"TX1 SEQUENCER\0".as_ptr()) as *const u8);
__init[12].reg = ((1 as i32)).wrapping_neg();
__init[12].mask = (((1 as i32)) as u32);
__init[12].shift = (((31 as i32)) as u8);
__init[12].on_val = (((1 as i32)) as u32);
__init[12].off_val = (0 as u32);
__init[12].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[12].num_kcontrols = (0 as i32);
__init[12].event = Some(wcd9378_tx_sequencer_enable);
__init[12].event_flags = (((9 as i32)) as u16);
__init[13].id = (((5 as i32)) as u32);
__init[13].name = ((b"TX2 SEQUENCER\0".as_ptr()) as *const u8);
__init[13].reg = ((1 as i32)).wrapping_neg();
__init[13].mask = (((1 as i32)) as u32);
__init[13].shift = (((32 as i32)) as u8);
__init[13].on_val = (((1 as i32)) as u32);
__init[13].off_val = (0 as u32);
__init[13].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[13].num_kcontrols = (0 as i32);
__init[13].event = Some(wcd9378_tx_sequencer_enable);
__init[13].event_flags = (((9 as i32)) as u16);
__init[14].id = (((2 as i32)) as u32);
__init[14].name = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[14].reg = ((1 as i32)).wrapping_neg();
__init[14].mask = (((1 as i32)) as u32);
__init[14].shift = (0 as u8);
__init[14].on_val = (((1 as i32)) as u32);
__init[14].off_val = (0 as u32);
__init[14].kcontrol_news = (((((&raw const (tx_adc1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[14].num_kcontrols = (1 as i32);
__init[15].id = (((2 as i32)) as u32);
__init[15].name = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[15].reg = ((1 as i32)).wrapping_neg();
__init[15].mask = (((1 as i32)) as u32);
__init[15].shift = (0 as u8);
__init[15].on_val = (((1 as i32)) as u32);
__init[15].off_val = (0 as u32);
__init[15].kcontrol_news = (((((&raw const (tx_adc2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[15].num_kcontrols = (1 as i32);
__init[16].id = (((2 as i32)) as u32);
__init[16].name = ((b"ADC3 MUX\0".as_ptr()) as *const u8);
__init[16].reg = ((1 as i32)).wrapping_neg();
__init[16].mask = (((1 as i32)) as u32);
__init[16].shift = (0 as u8);
__init[16].on_val = (((1 as i32)) as u32);
__init[16].off_val = (0 as u32);
__init[16].kcontrol_news = (((((&raw const (tx_adc3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[16].num_kcontrols = (1 as i32);
__init[17].id = (((9 as i32)) as u32);
__init[17].name = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[17].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[17].reg = ((1 as i32)).wrapping_neg();
__init[17].mask = (((1 as i32)) as u32);
__init[17].shift = (0 as u8);
__init[17].on_val = (((1 as i32)) as u32);
__init[17].off_val = (0 as u32);
__init[17].event = Some(wcd9378_codec_enable_dmic);
__init[17].event_flags = (((9 as i32)) as u16);
__init[18].id = (((9 as i32)) as u32);
__init[18].name = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[18].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[18].reg = ((1 as i32)).wrapping_neg();
__init[18].mask = (((1 as i32)) as u32);
__init[18].shift = (((1 as i32)) as u8);
__init[18].on_val = (((1 as i32)) as u32);
__init[18].off_val = (0 as u32);
__init[18].event = Some(wcd9378_codec_enable_dmic);
__init[18].event_flags = (((9 as i32)) as u16);
__init[19].id = (((9 as i32)) as u32);
__init[19].name = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[19].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[19].reg = ((1 as i32)).wrapping_neg();
__init[19].mask = (((1 as i32)) as u32);
__init[19].shift = (((2 as i32)) as u8);
__init[19].on_val = (((1 as i32)) as u32);
__init[19].off_val = (0 as u32);
__init[19].event = Some(wcd9378_codec_enable_dmic);
__init[19].event_flags = (((9 as i32)) as u16);
__init[20].id = (((9 as i32)) as u32);
__init[20].name = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[20].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[20].reg = ((1 as i32)).wrapping_neg();
__init[20].mask = (((1 as i32)) as u32);
__init[20].shift = (((3 as i32)) as u8);
__init[20].on_val = (((1 as i32)) as u32);
__init[20].off_val = (0 as u32);
__init[20].event = Some(wcd9378_codec_enable_dmic);
__init[20].event_flags = (((9 as i32)) as u16);
__init[21].id = (((9 as i32)) as u32);
__init[21].name = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[21].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[21].reg = ((1 as i32)).wrapping_neg();
__init[21].mask = (((1 as i32)) as u32);
__init[21].shift = (((4 as i32)) as u8);
__init[21].on_val = (((1 as i32)) as u32);
__init[21].off_val = (0 as u32);
__init[21].event = Some(wcd9378_codec_enable_dmic);
__init[21].event_flags = (((9 as i32)) as u16);
__init[22].id = (((9 as i32)) as u32);
__init[22].name = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[22].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[22].reg = ((1 as i32)).wrapping_neg();
__init[22].mask = (((1 as i32)) as u32);
__init[22].shift = (((5 as i32)) as u8);
__init[22].on_val = (((1 as i32)) as u32);
__init[22].off_val = (0 as u32);
__init[22].event = Some(wcd9378_codec_enable_dmic);
__init[22].event_flags = (((9 as i32)) as u16);
__init[23].id = (((10 as i32)) as u32);
__init[23].name = ((b"RDAC1\0".as_ptr()) as *const u8);
__init[23].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[23].reg = ((1 as i32)).wrapping_neg();
__init[23].mask = (((1 as i32)) as u32);
__init[23].shift = (0 as u8);
__init[23].on_val = (((1 as i32)) as u32);
__init[23].off_val = (0 as u32);
__init[23].event = Some(wcd9378_codec_hphl_dac_event);
__init[23].event_flags = (((9 as i32)) as u16);
__init[24].id = (((10 as i32)) as u32);
__init[24].name = ((b"RDAC2\0".as_ptr()) as *const u8);
__init[24].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[24].reg = ((1 as i32)).wrapping_neg();
__init[24].mask = (((1 as i32)) as u32);
__init[24].shift = (0 as u8);
__init[24].on_val = (((1 as i32)) as u32);
__init[24].off_val = (0 as u32);
__init[24].event = Some(wcd9378_codec_hphr_dac_event);
__init[24].event_flags = (((9 as i32)) as u16);
__init[25].id = (((5 as i32)) as u32);
__init[25].name = ((b"HPH SEQUENCER\0".as_ptr()) as *const u8);
__init[25].reg = ((1 as i32)).wrapping_neg();
__init[25].mask = (((1 as i32)) as u32);
__init[25].shift = (0 as u8);
__init[25].on_val = (((1 as i32)) as u32);
__init[25].off_val = (0 as u32);
__init[25].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[25].num_kcontrols = (0 as i32);
__init[25].event = Some(wcd9378_hph_sequencer_enable);
__init[25].event_flags = (((9 as i32)) as u16);
__init[26].id = (((7 as i32)) as u32);
__init[26].name = ((b"HPHL PGA\0".as_ptr()) as *const u8);
__init[26].reg = ((1 as i32)).wrapping_neg();
__init[26].mask = (((1 as i32)) as u32);
__init[26].shift = (0 as u8);
__init[26].on_val = (((1 as i32)) as u32);
__init[26].off_val = (0 as u32);
__init[26].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[26].num_kcontrols = (0 as i32);
__init[26].event = Some(wcd9378_codec_enable_hphl_pa);
__init[26].event_flags = (((9 as i32)) as u16);
__init[27].id = (((7 as i32)) as u32);
__init[27].name = ((b"HPHR PGA\0".as_ptr()) as *const u8);
__init[27].reg = ((1 as i32)).wrapping_neg();
__init[27].mask = (((1 as i32)) as u32);
__init[27].shift = (0 as u8);
__init[27].on_val = (((1 as i32)) as u32);
__init[27].off_val = (0 as u32);
__init[27].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[27].num_kcontrols = (0 as i32);
__init[27].event = Some(wcd9378_codec_enable_hphr_pa);
__init[27].event_flags = (((9 as i32)) as u16);
__init[28].id = (((5 as i32)) as u32);
__init[28].name = ((b"SA SEQUENCER\0".as_ptr()) as *const u8);
__init[28].reg = ((1 as i32)).wrapping_neg();
__init[28].mask = (((1 as i32)) as u32);
__init[28].shift = (0 as u8);
__init[28].on_val = (((1 as i32)) as u32);
__init[28].off_val = (0 as u32);
__init[28].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[28].num_kcontrols = (0 as i32);
__init[28].event = Some(wcd9378_sa_sequencer_enable);
__init[28].event_flags = (((9 as i32)) as u16);
__init[29].id = (((10 as i32)) as u32);
__init[29].name = ((b"EAR_RDAC\0".as_ptr()) as *const u8);
__init[29].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[29].reg = ((1 as i32)).wrapping_neg();
__init[29].mask = (((1 as i32)) as u32);
__init[29].shift = (0 as u8);
__init[29].on_val = (((1 as i32)) as u32);
__init[29].off_val = (0 as u32);
__init[29].event = Some(wcd9378_codec_ear_dac_event);
__init[29].event_flags = (((9 as i32)) as u16);
__init[30].id = (((10 as i32)) as u32);
__init[30].name = ((b"AUX_RDAC\0".as_ptr()) as *const u8);
__init[30].sname = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[30].reg = ((1 as i32)).wrapping_neg();
__init[30].mask = (((1 as i32)) as u32);
__init[30].shift = (0 as u8);
__init[30].on_val = (((1 as i32)) as u32);
__init[30].off_val = (0 as u32);
__init[30].event = Some(wcd9378_codec_aux_dac_event);
__init[30].event_flags = (((9 as i32)) as u16);
__init[31].id = (((7 as i32)) as u32);
__init[31].name = ((b"EAR PGA\0".as_ptr()) as *const u8);
__init[31].reg = ((1 as i32)).wrapping_neg();
__init[31].mask = (((1 as i32)) as u32);
__init[31].shift = (0 as u8);
__init[31].on_val = (((1 as i32)) as u32);
__init[31].off_val = (0 as u32);
__init[31].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[31].num_kcontrols = (0 as i32);
__init[31].event = Some(wcd9378_codec_enable_ear_pa);
__init[31].event_flags = (((9 as i32)) as u16);
__init[32].id = (((7 as i32)) as u32);
__init[32].name = ((b"AUX PGA\0".as_ptr()) as *const u8);
__init[32].reg = ((1 as i32)).wrapping_neg();
__init[32].mask = (((1 as i32)) as u32);
__init[32].shift = (0 as u8);
__init[32].on_val = (((1 as i32)) as u32);
__init[32].off_val = (0 as u32);
__init[32].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[32].num_kcontrols = (0 as i32);
__init[32].event = Some(wcd9378_codec_enable_aux_pa);
__init[32].event_flags = (((9 as i32)) as u16);
__init[33].id = (((20 as i32)) as u32);
__init[33].name = ((b"VDD_BUCK\0".as_ptr()) as *const u8);
__init[33].reg = ((1 as i32)).wrapping_neg();
__init[33].mask = (((1 as i32)) as u32);
__init[33].shift = (0 as u8);
__init[33].on_val = (((1 as i32)) as u32);
__init[33].off_val = (0 as u32);
__init[33].event = Some(wcd9378_codec_enable_vdd_buck);
__init[33].event_flags = (((9 as i32)) as u16);
__init[34].id = (((20 as i32)) as u32);
__init[34].name = ((b"CLS_H_PORT\0".as_ptr()) as *const u8);
__init[34].reg = ((1 as i32)).wrapping_neg();
__init[34].mask = (((1 as i32)) as u32);
__init[34].shift = (0 as u8);
__init[34].on_val = (((1 as i32)) as u32);
__init[34].off_val = (0 as u32);
__init[34].event = Some(wcd9378_enable_clsh);
__init[34].event_flags = (((9 as i32)) as u16);
__init[34].subseq = (1 as i32);
__init[35].id = (((5 as i32)) as u32);
__init[35].name = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[35].reg = ((1 as i32)).wrapping_neg();
__init[35].mask = (((1 as i32)) as u32);
__init[35].shift = (0 as u8);
__init[35].on_val = (((1 as i32)) as u32);
__init[35].off_val = (0 as u32);
__init[35].kcontrol_news = (((((&raw const (amic1_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[35].num_kcontrols = (((1 as u64)) as i32);
__init[35].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[35].event_flags = (((9 as i32)) as u16);
__init[36].id = (((5 as i32)) as u32);
__init[36].name = ((b"AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[36].reg = ((1 as i32)).wrapping_neg();
__init[36].mask = (((1 as i32)) as u32);
__init[36].shift = (0 as u8);
__init[36].on_val = (((1 as i32)) as u32);
__init[36].off_val = (0 as u32);
__init[36].kcontrol_news = (((((&raw const (amic2_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[36].num_kcontrols = (((1 as u64)) as i32);
__init[36].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[36].event_flags = (((9 as i32)) as u16);
__init[37].id = (((5 as i32)) as u32);
__init[37].name = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[37].reg = ((1 as i32)).wrapping_neg();
__init[37].mask = (((1 as i32)) as u32);
__init[37].shift = (0 as u8);
__init[37].on_val = (((1 as i32)) as u32);
__init[37].off_val = (0 as u32);
__init[37].kcontrol_news = (((((&raw const (amic3_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[37].num_kcontrols = (((1 as u64)) as i32);
__init[37].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[37].event_flags = (((9 as i32)) as u16);
__init[38].id = (((5 as i32)) as u32);
__init[38].name = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[38].reg = ((1 as i32)).wrapping_neg();
__init[38].mask = (((1 as i32)) as u32);
__init[38].shift = (0 as u8);
__init[38].on_val = (((1 as i32)) as u32);
__init[38].off_val = (0 as u32);
__init[38].kcontrol_news = (((((&raw const (amic4_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[38].num_kcontrols = (((1 as u64)) as i32);
__init[38].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[38].event_flags = (((9 as i32)) as u16);
__init[39].id = (((5 as i32)) as u32);
__init[39].name = ((b"VA_AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[39].reg = ((1 as i32)).wrapping_neg();
__init[39].mask = (((1 as i32)) as u32);
__init[39].shift = (0 as u8);
__init[39].on_val = (((1 as i32)) as u32);
__init[39].off_val = (0 as u32);
__init[39].kcontrol_news = (((((&raw const (va_amic1_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[39].num_kcontrols = (((1 as u64)) as i32);
__init[39].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[39].event_flags = (((9 as i32)) as u16);
__init[40].id = (((5 as i32)) as u32);
__init[40].name = ((b"VA_AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[40].reg = ((1 as i32)).wrapping_neg();
__init[40].mask = (((1 as i32)) as u32);
__init[40].shift = (0 as u8);
__init[40].on_val = (((1 as i32)) as u32);
__init[40].off_val = (0 as u32);
__init[40].kcontrol_news = (((((&raw const (va_amic2_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[40].num_kcontrols = (((1 as u64)) as i32);
__init[40].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[40].event_flags = (((9 as i32)) as u16);
__init[41].id = (((5 as i32)) as u32);
__init[41].name = ((b"VA_AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[41].reg = ((1 as i32)).wrapping_neg();
__init[41].mask = (((1 as i32)) as u32);
__init[41].shift = (0 as u8);
__init[41].on_val = (((1 as i32)) as u32);
__init[41].off_val = (0 as u32);
__init[41].kcontrol_news = (((((&raw const (va_amic3_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[41].num_kcontrols = (((1 as u64)) as i32);
__init[41].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[41].event_flags = (((9 as i32)) as u16);
__init[42].id = (((5 as i32)) as u32);
__init[42].name = ((b"VA_AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[42].reg = ((1 as i32)).wrapping_neg();
__init[42].mask = (((1 as i32)) as u32);
__init[42].shift = (0 as u8);
__init[42].on_val = (((1 as i32)) as u32);
__init[42].off_val = (0 as u32);
__init[42].kcontrol_news = (((((&raw const (va_amic4_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[42].num_kcontrols = (((1 as u64)) as i32);
__init[42].event = (Option::<unsafe extern "C" fn(*mut snd_soc_dapm_widget, *mut snd_kcontrol, i32) -> i32>::None);
__init[42].event_flags = (((9 as i32)) as u16);
__init[43].id = (((5 as i32)) as u32);
__init[43].name = ((b"DMIC1_MIXER\0".as_ptr()) as *const u8);
__init[43].reg = ((1 as i32)).wrapping_neg();
__init[43].mask = (((1 as i32)) as u32);
__init[43].shift = (((35 as i32)) as u8);
__init[43].on_val = (((1 as i32)) as u32);
__init[43].off_val = (0 as u32);
__init[43].kcontrol_news = (((((&raw const (dmic1_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[43].num_kcontrols = (((1 as u64)) as i32);
__init[43].event = Some(wcd9378_tx_swr_ctrl);
__init[43].event_flags = (((9 as i32)) as u16);
__init[44].id = (((5 as i32)) as u32);
__init[44].name = ((b"DMIC2_MIXER\0".as_ptr()) as *const u8);
__init[44].reg = ((1 as i32)).wrapping_neg();
__init[44].mask = (((1 as i32)) as u32);
__init[44].shift = (((36 as i32)) as u8);
__init[44].on_val = (((1 as i32)) as u32);
__init[44].off_val = (0 as u32);
__init[44].kcontrol_news = (((((&raw const (dmic2_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[44].num_kcontrols = (((1 as u64)) as i32);
__init[44].event = Some(wcd9378_tx_swr_ctrl);
__init[44].event_flags = (((9 as i32)) as u16);
__init[45].id = (((5 as i32)) as u32);
__init[45].name = ((b"DMIC3_MIXER\0".as_ptr()) as *const u8);
__init[45].reg = ((1 as i32)).wrapping_neg();
__init[45].mask = (((1 as i32)) as u32);
__init[45].shift = (((37 as i32)) as u8);
__init[45].on_val = (((1 as i32)) as u32);
__init[45].off_val = (0 as u32);
__init[45].kcontrol_news = (((((&raw const (dmic3_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[45].num_kcontrols = (((1 as u64)) as i32);
__init[45].event = Some(wcd9378_tx_swr_ctrl);
__init[45].event_flags = (((9 as i32)) as u16);
__init[46].id = (((5 as i32)) as u32);
__init[46].name = ((b"DMIC4_MIXER\0".as_ptr()) as *const u8);
__init[46].reg = ((1 as i32)).wrapping_neg();
__init[46].mask = (((1 as i32)) as u32);
__init[46].shift = (((38 as i32)) as u8);
__init[46].on_val = (((1 as i32)) as u32);
__init[46].off_val = (0 as u32);
__init[46].kcontrol_news = (((((&raw const (dmic4_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[46].num_kcontrols = (((1 as u64)) as i32);
__init[46].event = Some(wcd9378_tx_swr_ctrl);
__init[46].event_flags = (((9 as i32)) as u16);
__init[47].id = (((5 as i32)) as u32);
__init[47].name = ((b"DMIC5_MIXER\0".as_ptr()) as *const u8);
__init[47].reg = ((1 as i32)).wrapping_neg();
__init[47].mask = (((1 as i32)) as u32);
__init[47].shift = (((39 as i32)) as u8);
__init[47].on_val = (((1 as i32)) as u32);
__init[47].off_val = (0 as u32);
__init[47].kcontrol_news = (((((&raw const (dmic5_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[47].num_kcontrols = (((1 as u64)) as i32);
__init[47].event = Some(wcd9378_tx_swr_ctrl);
__init[47].event_flags = (((9 as i32)) as u16);
__init[48].id = (((5 as i32)) as u32);
__init[48].name = ((b"DMIC6_MIXER\0".as_ptr()) as *const u8);
__init[48].reg = ((1 as i32)).wrapping_neg();
__init[48].mask = (((1 as i32)) as u32);
__init[48].shift = (((40 as i32)) as u8);
__init[48].on_val = (((1 as i32)) as u32);
__init[48].off_val = (0 as u32);
__init[48].kcontrol_news = (((((&raw const (dmic6_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[48].num_kcontrols = (((1 as u64)) as i32);
__init[48].event = Some(wcd9378_tx_swr_ctrl);
__init[48].event_flags = (((9 as i32)) as u16);
__init[49].id = (((20 as i32)) as u32);
__init[49].name = ((b"MIC BIAS1\0".as_ptr()) as *const u8);
__init[49].reg = ((1 as i32)).wrapping_neg();
__init[49].mask = (((1 as i32)) as u32);
__init[49].shift = (0 as u8);
__init[49].on_val = (((1 as i32)) as u32);
__init[49].off_val = (0 as u32);
__init[49].event = Some(wcd9378_codec_enable_micbias);
__init[49].event_flags = (((11 as i32)) as u16);
__init[50].id = (((20 as i32)) as u32);
__init[50].name = ((b"MIC BIAS2\0".as_ptr()) as *const u8);
__init[50].reg = ((1 as i32)).wrapping_neg();
__init[50].mask = (((1 as i32)) as u32);
__init[50].shift = (0 as u8);
__init[50].on_val = (((1 as i32)) as u32);
__init[50].off_val = (0 as u32);
__init[50].event = Some(wcd9378_codec_enable_micbias);
__init[50].event_flags = (((11 as i32)) as u16);
__init[51].id = (((20 as i32)) as u32);
__init[51].name = ((b"MIC BIAS3\0".as_ptr()) as *const u8);
__init[51].reg = ((1 as i32)).wrapping_neg();
__init[51].mask = (((1 as i32)) as u32);
__init[51].shift = (0 as u8);
__init[51].on_val = (((1 as i32)) as u32);
__init[51].off_val = (0 as u32);
__init[51].event = Some(wcd9378_codec_enable_micbias);
__init[51].event_flags = (((11 as i32)) as u16);
__init[52].id = (((20 as i32)) as u32);
__init[52].name = ((b"VA MIC BIAS1\0".as_ptr()) as *const u8);
__init[52].reg = ((1 as i32)).wrapping_neg();
__init[52].mask = (((1 as i32)) as u32);
__init[52].shift = (0 as u8);
__init[52].on_val = (((1 as i32)) as u32);
__init[52].off_val = (0 as u32);
__init[52].event = Some(wcd9378_codec_enable_micbias_pullup);
__init[52].event_flags = (((11 as i32)) as u16);
__init[53].id = (((20 as i32)) as u32);
__init[53].name = ((b"VA MIC BIAS2\0".as_ptr()) as *const u8);
__init[53].reg = ((1 as i32)).wrapping_neg();
__init[53].mask = (((1 as i32)) as u32);
__init[53].shift = (0 as u8);
__init[53].on_val = (((1 as i32)) as u32);
__init[53].off_val = (0 as u32);
__init[53].event = Some(wcd9378_codec_enable_micbias_pullup);
__init[53].event_flags = (((11 as i32)) as u16);
__init[54].id = (((20 as i32)) as u32);
__init[54].name = ((b"VA MIC BIAS3\0".as_ptr()) as *const u8);
__init[54].reg = ((1 as i32)).wrapping_neg();
__init[54].mask = (((1 as i32)) as u32);
__init[54].shift = (0 as u8);
__init[54].on_val = (((1 as i32)) as u32);
__init[54].off_val = (0 as u32);
__init[54].event = Some(wcd9378_codec_enable_micbias_pullup);
__init[54].event_flags = (((11 as i32)) as u16);
__init[55].id = (((2 as i32)) as u32);
__init[55].name = ((b"EAR_MUX\0".as_ptr()) as *const u8);
__init[55].reg = ((1 as i32)).wrapping_neg();
__init[55].mask = (((1 as i32)) as u32);
__init[55].shift = (0 as u8);
__init[55].on_val = (((1 as i32)) as u32);
__init[55].off_val = (0 as u32);
__init[55].kcontrol_news = (((((&raw const (ear_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[55].num_kcontrols = (1 as i32);
__init[56].id = (((2 as i32)) as u32);
__init[56].name = ((b"AUX_MUX\0".as_ptr()) as *const u8);
__init[56].reg = ((1 as i32)).wrapping_neg();
__init[56].mask = (((1 as i32)) as u32);
__init[56].shift = (0 as u8);
__init[56].on_val = (((1 as i32)) as u32);
__init[56].off_val = (0 as u32);
__init[56].kcontrol_news = (((((&raw const (aux_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[56].num_kcontrols = (1 as i32);
__init[57].id = (((5 as i32)) as u32);
__init[57].name = ((b"EAR_MIXER\0".as_ptr()) as *const u8);
__init[57].reg = ((1 as i32)).wrapping_neg();
__init[57].mask = (((1 as i32)) as u32);
__init[57].shift = (0 as u8);
__init[57].on_val = (((1 as i32)) as u32);
__init[57].off_val = (0 as u32);
__init[57].kcontrol_news = (((((&raw const (ear_mixer_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[57].num_kcontrols = (((1 as u64)) as i32);
__init[58].id = (((5 as i32)) as u32);
__init[58].name = ((b"AUX_MIXER\0".as_ptr()) as *const u8);
__init[58].reg = ((1 as i32)).wrapping_neg();
__init[58].mask = (((1 as i32)) as u32);
__init[58].shift = (0 as u8);
__init[58].on_val = (((1 as i32)) as u32);
__init[58].off_val = (0 as u32);
__init[58].kcontrol_news = (((((&raw const (aux_mixer_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[58].num_kcontrols = (((1 as u64)) as i32);
__init[59].id = (((5 as i32)) as u32);
__init[59].name = ((b"DAC1\0".as_ptr()) as *const u8);
__init[59].reg = ((1 as i32)).wrapping_neg();
__init[59].mask = (((1 as i32)) as u32);
__init[59].shift = (0 as u8);
__init[59].on_val = (((1 as i32)) as u32);
__init[59].off_val = (0 as u32);
__init[59].kcontrol_news = (((((&raw const (dac1_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[59].num_kcontrols = (((1 as u64)) as i32);
__init[60].id = (((5 as i32)) as u32);
__init[60].name = ((b"DAC2\0".as_ptr()) as *const u8);
__init[60].reg = ((1 as i32)).wrapping_neg();
__init[60].mask = (((1 as i32)) as u32);
__init[60].shift = (0 as u8);
__init[60].on_val = (((1 as i32)) as u32);
__init[60].off_val = (0 as u32);
__init[60].kcontrol_news = (((((&raw const (dac2_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[60].num_kcontrols = (((1 as u64)) as i32);
__init[61].id = (((5 as i32)) as u32);
__init[61].name = ((b"HPHL_RDAC\0".as_ptr()) as *const u8);
__init[61].reg = ((1 as i32)).wrapping_neg();
__init[61].mask = (((1 as i32)) as u32);
__init[61].shift = (0 as u8);
__init[61].on_val = (((1 as i32)) as u32);
__init[61].off_val = (0 as u32);
__init[61].kcontrol_news = (((((&raw const (hphl_rdac_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[61].num_kcontrols = (((1 as u64)) as i32);
__init[62].id = (((5 as i32)) as u32);
__init[62].name = ((b"HPHR_RDAC\0".as_ptr()) as *const u8);
__init[62].reg = ((1 as i32)).wrapping_neg();
__init[62].mask = (((1 as i32)) as u32);
__init[62].shift = (0 as u8);
__init[62].on_val = (((1 as i32)) as u32);
__init[62].off_val = (0 as u32);
__init[62].kcontrol_news = (((((&raw const (hphr_rdac_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[62].num_kcontrols = (((1 as u64)) as i32);
__init[63].id = (((1 as i32)) as u32);
__init[63].name = ((b"ADC1_OUTPUT\0".as_ptr()) as *const u8);
__init[63].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[63].num_kcontrols = (0 as i32);
__init[63].reg = ((1 as i32)).wrapping_neg();
__init[64].id = (((1 as i32)) as u32);
__init[64].name = ((b"ADC2_OUTPUT\0".as_ptr()) as *const u8);
__init[64].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[64].num_kcontrols = (0 as i32);
__init[64].reg = ((1 as i32)).wrapping_neg();
__init[65].id = (((1 as i32)) as u32);
__init[65].name = ((b"ADC3_OUTPUT\0".as_ptr()) as *const u8);
__init[65].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[65].num_kcontrols = (0 as i32);
__init[65].reg = ((1 as i32)).wrapping_neg();
__init[66].id = (((1 as i32)) as u32);
__init[66].name = ((b"DMIC1_OUTPUT\0".as_ptr()) as *const u8);
__init[66].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[66].num_kcontrols = (0 as i32);
__init[66].reg = ((1 as i32)).wrapping_neg();
__init[67].id = (((1 as i32)) as u32);
__init[67].name = ((b"DMIC2_OUTPUT\0".as_ptr()) as *const u8);
__init[67].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[67].num_kcontrols = (0 as i32);
__init[67].reg = ((1 as i32)).wrapping_neg();
__init[68].id = (((1 as i32)) as u32);
__init[68].name = ((b"DMIC3_OUTPUT\0".as_ptr()) as *const u8);
__init[68].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[68].num_kcontrols = (0 as i32);
__init[68].reg = ((1 as i32)).wrapping_neg();
__init[69].id = (((1 as i32)) as u32);
__init[69].name = ((b"DMIC4_OUTPUT\0".as_ptr()) as *const u8);
__init[69].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[69].num_kcontrols = (0 as i32);
__init[69].reg = ((1 as i32)).wrapping_neg();
__init[70].id = (((1 as i32)) as u32);
__init[70].name = ((b"DMIC5_OUTPUT\0".as_ptr()) as *const u8);
__init[70].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[70].num_kcontrols = (0 as i32);
__init[70].reg = ((1 as i32)).wrapping_neg();
__init[71].id = (((1 as i32)) as u32);
__init[71].name = ((b"DMIC6_OUTPUT\0".as_ptr()) as *const u8);
__init[71].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[71].num_kcontrols = (0 as i32);
__init[71].reg = ((1 as i32)).wrapping_neg();
__init[72].id = (((1 as i32)) as u32);
__init[72].name = ((b"EAR\0".as_ptr()) as *const u8);
__init[72].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[72].num_kcontrols = (0 as i32);
__init[72].reg = ((1 as i32)).wrapping_neg();
__init[73].id = (((1 as i32)) as u32);
__init[73].name = ((b"AUX\0".as_ptr()) as *const u8);
__init[73].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[73].num_kcontrols = (0 as i32);
__init[73].reg = ((1 as i32)).wrapping_neg();
__init[74].id = (((1 as i32)) as u32);
__init[74].name = ((b"HPHL\0".as_ptr()) as *const u8);
__init[74].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[74].num_kcontrols = (0 as i32);
__init[74].reg = ((1 as i32)).wrapping_neg();
__init[75].id = (((1 as i32)) as u32);
__init[75].name = ((b"HPHR\0".as_ptr()) as *const u8);
__init[75].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[75].num_kcontrols = (0 as i32);
__init[75].reg = ((1 as i32)).wrapping_neg();
__init } };
    pub static wcd9378_audio_map: [snd_soc_dapm_route; 72] = unsafe { { let mut __init: [snd_soc_dapm_route; 72] = core::mem::zeroed();
__init[0].sink = ((b"ADC1_OUTPUT\0".as_ptr()) as *const u8);
__init[0].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[0].source = ((b"TX0 SEQUENCER\0".as_ptr()) as *const u8);
__init[1].sink = ((b"TX0 SEQUENCER\0".as_ptr()) as *const u8);
__init[1].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[1].source = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[2].sink = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[2].control = ((b"CH1_AMIC1\0".as_ptr()) as *const u8);
__init[2].source = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[3].sink = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[3].control = ((b"CH1_AMIC2\0".as_ptr()) as *const u8);
__init[3].source = ((b"AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[4].sink = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[4].control = ((b"CH1_AMIC3\0".as_ptr()) as *const u8);
__init[4].source = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[5].sink = ((b"ADC1 MUX\0".as_ptr()) as *const u8);
__init[5].control = ((b"CH1_AMIC4\0".as_ptr()) as *const u8);
__init[5].source = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[6].sink = ((b"ADC2_OUTPUT\0".as_ptr()) as *const u8);
__init[6].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[6].source = ((b"TX1 SEQUENCER\0".as_ptr()) as *const u8);
__init[7].sink = ((b"TX1 SEQUENCER\0".as_ptr()) as *const u8);
__init[7].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[7].source = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[8].sink = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[8].control = ((b"CH2_AMIC1\0".as_ptr()) as *const u8);
__init[8].source = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[9].sink = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[9].control = ((b"CH2_AMIC2\0".as_ptr()) as *const u8);
__init[9].source = ((b"AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[10].sink = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[10].control = ((b"CH2_AMIC3\0".as_ptr()) as *const u8);
__init[10].source = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[11].sink = ((b"ADC2 MUX\0".as_ptr()) as *const u8);
__init[11].control = ((b"CH2_AMIC4\0".as_ptr()) as *const u8);
__init[11].source = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[12].sink = ((b"ADC3_OUTPUT\0".as_ptr()) as *const u8);
__init[12].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[12].source = ((b"TX2 SEQUENCER\0".as_ptr()) as *const u8);
__init[13].sink = ((b"TX2 SEQUENCER\0".as_ptr()) as *const u8);
__init[13].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[13].source = ((b"ADC3 MUX\0".as_ptr()) as *const u8);
__init[14].sink = ((b"ADC3 MUX\0".as_ptr()) as *const u8);
__init[14].control = ((b"CH3_AMIC1\0".as_ptr()) as *const u8);
__init[14].source = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[15].sink = ((b"ADC3 MUX\0".as_ptr()) as *const u8);
__init[15].control = ((b"CH3_AMIC3\0".as_ptr()) as *const u8);
__init[15].source = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[16].sink = ((b"ADC3 MUX\0".as_ptr()) as *const u8);
__init[16].control = ((b"CH3_AMIC4\0".as_ptr()) as *const u8);
__init[16].source = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[17].sink = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[17].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[17].source = ((b"AMIC1\0".as_ptr()) as *const u8);
__init[18].sink = ((b"AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[18].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[18].source = ((b"VA_AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[19].sink = ((b"VA_AMIC1_MIXER\0".as_ptr()) as *const u8);
__init[19].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[19].source = ((b"VA AMIC1\0".as_ptr()) as *const u8);
__init[20].sink = ((b"AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[20].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[20].source = ((b"AMIC2\0".as_ptr()) as *const u8);
__init[21].sink = ((b"AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[21].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[21].source = ((b"VA_AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[22].sink = ((b"VA_AMIC2_MIXER\0".as_ptr()) as *const u8);
__init[22].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[22].source = ((b"VA AMIC2\0".as_ptr()) as *const u8);
__init[23].sink = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[23].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[23].source = ((b"AMIC3\0".as_ptr()) as *const u8);
__init[24].sink = ((b"AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[24].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[24].source = ((b"VA_AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[25].sink = ((b"VA_AMIC3_MIXER\0".as_ptr()) as *const u8);
__init[25].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[25].source = ((b"VA AMIC3\0".as_ptr()) as *const u8);
__init[26].sink = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[26].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[26].source = ((b"AMIC4\0".as_ptr()) as *const u8);
__init[27].sink = ((b"AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[27].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[27].source = ((b"VA_AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[28].sink = ((b"VA_AMIC4_MIXER\0".as_ptr()) as *const u8);
__init[28].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[28].source = ((b"VA AMIC4\0".as_ptr()) as *const u8);
__init[29].sink = ((b"DMIC1_OUTPUT\0".as_ptr()) as *const u8);
__init[29].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[29].source = ((b"DMIC1_MIXER\0".as_ptr()) as *const u8);
__init[30].sink = ((b"DMIC1_MIXER\0".as_ptr()) as *const u8);
__init[30].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[30].source = ((b"DMIC1\0".as_ptr()) as *const u8);
__init[31].sink = ((b"DMIC2_OUTPUT\0".as_ptr()) as *const u8);
__init[31].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[31].source = ((b"DMIC2_MIXER\0".as_ptr()) as *const u8);
__init[32].sink = ((b"DMIC2_MIXER\0".as_ptr()) as *const u8);
__init[32].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[32].source = ((b"DMIC2\0".as_ptr()) as *const u8);
__init[33].sink = ((b"DMIC3_OUTPUT\0".as_ptr()) as *const u8);
__init[33].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[33].source = ((b"DMIC3_MIXER\0".as_ptr()) as *const u8);
__init[34].sink = ((b"DMIC3_MIXER\0".as_ptr()) as *const u8);
__init[34].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[34].source = ((b"DMIC3\0".as_ptr()) as *const u8);
__init[35].sink = ((b"DMIC4_OUTPUT\0".as_ptr()) as *const u8);
__init[35].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[35].source = ((b"DMIC4_MIXER\0".as_ptr()) as *const u8);
__init[36].sink = ((b"DMIC4_MIXER\0".as_ptr()) as *const u8);
__init[36].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[36].source = ((b"DMIC4\0".as_ptr()) as *const u8);
__init[37].sink = ((b"DMIC5_OUTPUT\0".as_ptr()) as *const u8);
__init[37].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[37].source = ((b"DMIC5_MIXER\0".as_ptr()) as *const u8);
__init[38].sink = ((b"DMIC5_MIXER\0".as_ptr()) as *const u8);
__init[38].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[38].source = ((b"DMIC5\0".as_ptr()) as *const u8);
__init[39].sink = ((b"DMIC6_OUTPUT\0".as_ptr()) as *const u8);
__init[39].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[39].source = ((b"DMIC6_MIXER\0".as_ptr()) as *const u8);
__init[40].sink = ((b"DMIC6_MIXER\0".as_ptr()) as *const u8);
__init[40].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[40].source = ((b"DMIC6\0".as_ptr()) as *const u8);
__init[41].sink = ((b"IN1_HPHL\0".as_ptr()) as *const u8);
__init[41].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[41].source = ((b"VDD_BUCK\0".as_ptr()) as *const u8);
__init[42].sink = ((b"IN1_HPHL\0".as_ptr()) as *const u8);
__init[42].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[42].source = ((b"CLS_H_PORT\0".as_ptr()) as *const u8);
__init[43].sink = ((b"HPH SEQUENCER\0".as_ptr()) as *const u8);
__init[43].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[43].source = ((b"IN1_HPHL\0".as_ptr()) as *const u8);
__init[44].sink = ((b"RDAC1\0".as_ptr()) as *const u8);
__init[44].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[44].source = ((b"HPH SEQUENCER\0".as_ptr()) as *const u8);
__init[45].sink = ((b"HPHL_RDAC\0".as_ptr()) as *const u8);
__init[45].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[45].source = ((b"RDAC1\0".as_ptr()) as *const u8);
__init[46].sink = ((b"HPHL PGA\0".as_ptr()) as *const u8);
__init[46].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[46].source = ((b"HPHL_RDAC\0".as_ptr()) as *const u8);
__init[47].sink = ((b"HPHL\0".as_ptr()) as *const u8);
__init[47].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[47].source = ((b"HPHL PGA\0".as_ptr()) as *const u8);
__init[48].sink = ((b"IN2_HPHR\0".as_ptr()) as *const u8);
__init[48].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[48].source = ((b"VDD_BUCK\0".as_ptr()) as *const u8);
__init[49].sink = ((b"IN2_HPHR\0".as_ptr()) as *const u8);
__init[49].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[49].source = ((b"CLS_H_PORT\0".as_ptr()) as *const u8);
__init[50].sink = ((b"HPH SEQUENCER\0".as_ptr()) as *const u8);
__init[50].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[50].source = ((b"IN2_HPHR\0".as_ptr()) as *const u8);
__init[51].sink = ((b"RDAC2\0".as_ptr()) as *const u8);
__init[51].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[51].source = ((b"HPH SEQUENCER\0".as_ptr()) as *const u8);
__init[52].sink = ((b"HPHR_RDAC\0".as_ptr()) as *const u8);
__init[52].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[52].source = ((b"RDAC2\0".as_ptr()) as *const u8);
__init[53].sink = ((b"HPHR PGA\0".as_ptr()) as *const u8);
__init[53].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[53].source = ((b"HPHR_RDAC\0".as_ptr()) as *const u8);
__init[54].sink = ((b"HPHR\0".as_ptr()) as *const u8);
__init[54].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[54].source = ((b"HPHR PGA\0".as_ptr()) as *const u8);
__init[55].sink = ((b"IN3_AUX\0".as_ptr()) as *const u8);
__init[55].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[55].source = ((b"VDD_BUCK\0".as_ptr()) as *const u8);
__init[56].sink = ((b"EAR_MUX\0".as_ptr()) as *const u8);
__init[56].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[56].source = ((b"IN1_HPHL\0".as_ptr()) as *const u8);
__init[57].sink = ((b"EAR_MUX\0".as_ptr()) as *const u8);
__init[57].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[57].source = ((b"IN3_AUX\0".as_ptr()) as *const u8);
__init[58].sink = ((b"DAC1\0".as_ptr()) as *const u8);
__init[58].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[58].source = ((b"EAR_MUX\0".as_ptr()) as *const u8);
__init[59].sink = ((b"EAR_RDAC\0".as_ptr()) as *const u8);
__init[59].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[59].source = ((b"DAC1\0".as_ptr()) as *const u8);
__init[60].sink = ((b"SA SEQUENCER\0".as_ptr()) as *const u8);
__init[60].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[60].source = ((b"EAR_RDAC\0".as_ptr()) as *const u8);
__init[61].sink = ((b"EAR_MIXER\0".as_ptr()) as *const u8);
__init[61].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[61].source = ((b"SA SEQUENCER\0".as_ptr()) as *const u8);
__init[62].sink = ((b"EAR PGA\0".as_ptr()) as *const u8);
__init[62].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[62].source = ((b"EAR_MIXER\0".as_ptr()) as *const u8);
__init[63].sink = ((b"EAR\0".as_ptr()) as *const u8);
__init[63].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[63].source = ((b"EAR PGA\0".as_ptr()) as *const u8);
__init[64].sink = ((b"AUX_MUX\0".as_ptr()) as *const u8);
__init[64].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[64].source = ((b"IN2_HPHR\0".as_ptr()) as *const u8);
__init[65].sink = ((b"AUX_MUX\0".as_ptr()) as *const u8);
__init[65].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[65].source = ((b"IN3_AUX\0".as_ptr()) as *const u8);
__init[66].sink = ((b"DAC2\0".as_ptr()) as *const u8);
__init[66].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[66].source = ((b"AUX_MUX\0".as_ptr()) as *const u8);
__init[67].sink = ((b"AUX_RDAC\0".as_ptr()) as *const u8);
__init[67].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[67].source = ((b"DAC2\0".as_ptr()) as *const u8);
__init[68].sink = ((b"SA SEQUENCER\0".as_ptr()) as *const u8);
__init[68].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[68].source = ((b"AUX_RDAC\0".as_ptr()) as *const u8);
__init[69].sink = ((b"AUX_MIXER\0".as_ptr()) as *const u8);
__init[69].control = ((b"Switch\0".as_ptr()) as *const u8);
__init[69].source = ((b"SA SEQUENCER\0".as_ptr()) as *const u8);
__init[70].sink = ((b"AUX PGA\0".as_ptr()) as *const u8);
__init[70].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[70].source = ((b"AUX_MIXER\0".as_ptr()) as *const u8);
__init[71].sink = ((b"AUX\0".as_ptr()) as *const u8);
__init[71].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[71].source = ((b"AUX PGA\0".as_ptr()) as *const u8);
__init } };
    pub static mut wcd9378_info_ops: snd_info_entry_ops = unsafe { { let mut __init: snd_info_entry_ops = core::mem::zeroed();
__init.read = Some(wcd9378_version_read);
__init } };
    pub static mut wcd9378_ecid_ops: snd_info_entry_ops = unsafe { { let mut __init: snd_info_entry_ops = core::mem::zeroed();
__init.read = Some(wcd9378_ecid_read);
__init } };
    pub static soc_codec_dev_wcd9378: snd_soc_component_driver = unsafe { { let mut __init: snd_soc_component_driver = core::mem::zeroed();
__init.name = ((b"wcd9378_codec\0".as_ptr()) as *const u8);
__init.probe = Some(wcd9378_soc_codec_probe);
__init.remove = Some(wcd9378_soc_codec_remove);
__init.controls = (((((&raw const (wcd9378_snd_controls))) as *const [snd_kcontrol_new; 27])) as *const snd_kcontrol_new);
__init.num_controls = (((27 as u64)) as u32);
__init.dapm_widgets = (((&raw const (wcd9378_dapm_widgets))) as *const snd_soc_dapm_widget);
__init.num_dapm_widgets = (((76 as u64)) as u32);
__init.dapm_routes = (((&raw const (wcd9378_audio_map))) as *const snd_soc_dapm_route);
__init.num_dapm_routes = (((72 as u64)) as u32);
__init.suspend = Some(wcd9378_soc_codec_suspend);
__init.resume = Some(wcd9378_soc_codec_resume);
__init } };
    pub static mut wcd9378_dai: [snd_soc_dai_driver; 1] = unsafe { { let mut __init: [snd_soc_dai_driver; 1] = core::mem::zeroed();
__init[0].name = ((b"wcd9378_cdc\0".as_ptr()) as *const u8);
__init[0].playback.stream_name = ((b"WCD9378_AIF Playback\0".as_ptr()) as *const u8);
__init[0].playback.rates = (32490 as u32);
__init[0].playback.formats = (4294968388 as u64);
__init[0].playback.rate_max = (((384000 as i32)) as u32);
__init[0].playback.rate_min = (((8000 as i32)) as u32);
__init[0].playback.channels_min = (((1 as i32)) as u32);
__init[0].playback.channels_max = (((4 as i32)) as u32);
__init[0].capture.stream_name = ((b"WCD9378_AIF Capture\0".as_ptr()) as *const u8);
__init[0].capture.rates = (32490 as u32);
__init[0].capture.formats = (4294968388 as u64);
__init[0].capture.rate_max = (((384000 as i32)) as u32);
__init[0].capture.rate_min = (((8000 as i32)) as u32);
__init[0].capture.channels_min = (((1 as i32)) as u32);
__init[0].capture.channels_max = (((4 as i32)) as u32);
__init } };
    pub static wcd9378_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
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
__init[0].compatible[10] = 55u8;
__init[0].compatible[11] = 56u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 99u8;
__init[0].compatible[14] = 111u8;
__init[0].compatible[15] = 100u8;
__init[0].compatible[16] = 101u8;
__init[0].compatible[17] = 99u8;
__init[0].data = ((b"wcd9378\0".as_ptr()) as *const core::ffi::c_void);
__init } };
    pub static wcd9378_comp_ops: component_master_ops = unsafe { { let mut __init: component_master_ops = core::mem::zeroed();
__init.bind = Some(wcd9378_bind);
__init.unbind = Some(wcd9378_unbind);
__init } };
    pub static wcd9378_dev_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend_late = Some(wcd9378_suspend);
__init.resume_early = Some(wcd9378_resume);
__init } };
    pub static mut wcd9378_codec_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(wcd9378_probe);
__init.remove = Some(wcd9378_remove);
__init.driver.name = ((b"wcd9378_codec\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (wcd9378_dt_match))) as *const of_device_id);
__init.driver.pm = (((&raw const (wcd9378_dev_pm_ops))) as *const dev_pm_ops);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::analog_gain;
use __globals::sys_usage;
use __globals::wcd9378_regmap_irqs;
use __globals::wcd9378_regmap_irq_chip;
use __globals::loopback_mode_text;
use __globals::loopback_mode_enum;
use __globals::aux_dsm_text;
use __globals::aux_dsm_enum;
use __globals::hph_dsm_text;
use __globals::hph_dsm_enum;
use __globals::tx_mode_mux_text;
use __globals::tx_mode_mux_enum;
use __globals::rx2_mode_text;
use __globals::rx2_mode_enum;
use __globals::rx_hph_mode_mux_text;
use __globals::rx_hph_mode_mux_enum;
use __globals::ear_pa_gain_text;
use __globals::ear_pa_gain_enum;
use __globals::aux_pa_gain_text;
use __globals::aux_pa_gain_enum;
pub use __globals::tx_master_ch_text;
pub use __globals::tx_master_ch_enum;
use __globals::__kforge_cl_0;
use __globals::__kforge_cl_1;
use __globals::__kforge_cl_2;
use __globals::__kforge_cl_3;
use __globals::__kforge_cl_4;
use __globals::__kforge_cl_5;
use __globals::__kforge_cl_6;
use __globals::wcd9378_snd_controls;
use __globals::__kforge_cl_7;
use __globals::amic1_switch;
use __globals::__kforge_cl_8;
use __globals::amic2_switch;
use __globals::__kforge_cl_9;
use __globals::amic3_switch;
use __globals::__kforge_cl_10;
use __globals::amic4_switch;
use __globals::__kforge_cl_11;
use __globals::va_amic1_switch;
use __globals::__kforge_cl_12;
use __globals::va_amic2_switch;
use __globals::__kforge_cl_13;
use __globals::va_amic3_switch;
use __globals::__kforge_cl_14;
use __globals::va_amic4_switch;
use __globals::__kforge_cl_15;
use __globals::dmic1_switch;
use __globals::__kforge_cl_16;
use __globals::dmic2_switch;
use __globals::__kforge_cl_17;
use __globals::dmic3_switch;
use __globals::__kforge_cl_18;
use __globals::dmic4_switch;
use __globals::__kforge_cl_19;
use __globals::dmic5_switch;
use __globals::__kforge_cl_20;
use __globals::dmic6_switch;
use __globals::adc1_mux_text;
use __globals::adc2_mux_text;
use __globals::adc3_mux_text;
use __globals::ear_mux_text;
use __globals::aux_mux_text;
use __globals::adc1_enum;
use __globals::adc2_enum;
use __globals::adc3_enum;
use __globals::ear_enum;
use __globals::aux_enum;
use __globals::tx_adc1_mux;
use __globals::tx_adc2_mux;
use __globals::tx_adc3_mux;
use __globals::ear_mux;
use __globals::aux_mux;
use __globals::__kforge_cl_21;
use __globals::dac1_switch;
use __globals::__kforge_cl_22;
use __globals::dac2_switch;
use __globals::__kforge_cl_23;
use __globals::ear_mixer_switch;
use __globals::__kforge_cl_24;
use __globals::aux_mixer_switch;
use __globals::__kforge_cl_25;
use __globals::hphl_rdac_switch;
use __globals::__kforge_cl_26;
use __globals::hphr_rdac_switch;
use __globals::wcd9378_dapm_widgets;
use __globals::wcd9378_audio_map;
use __globals::wcd9378_info_ops;
use __globals::wcd9378_ecid_ops;
use __globals::soc_codec_dev_wcd9378;
use __globals::wcd9378_dai;
use __globals::wcd9378_dt_match;
use __globals::wcd9378_comp_ops;
use __globals::wcd9378_dev_pm_ops;
use __globals::wcd9378_codec_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, wcd9378_codec_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, wcd9378_codec_driver_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd9378_get_micb_vout_ctl_val: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd9378_get_micb_vout_ctl_val ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd9378_mbhc_micb_adjust_voltage: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd9378_mbhc_micb_adjust_voltage ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd9378_soc_get_mbhc: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd9378_soc_get_mbhc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd9378_micbias_control: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd9378_micbias_control ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd9378_swr_dmic_register_notifier: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd9378_swr_dmic_register_notifier ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd9378_codec_get_dev_num: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd9378_codec_get_dev_num ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd9378_info_create_codec_entry: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd9378_info_create_codec_entry ; .previous");

// source line 232
unsafe extern "C" fn wcd9378_handle_post_irq(mut data: *mut core::ffi::c_void) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = ((data) as *mut wcd9378_priv);
    let mut sts1: u32 = (0 as u32);
    let mut sts2: u32 = (0 as u32);
    let mut sts3: u32 = (0 as u32);
    regmap_write((*(wcd9378)).regmap, (((88 as i32)) as u32), (((255 as i32)) as u32));
    regmap_write((*(wcd9378)).regmap, (((89 as i32)) as u32), (((255 as i32)) as u32));
    regmap_write((*(wcd9378)).regmap, (((90 as i32)) as u32), (((255 as i32)) as u32));
    regmap_read((*(wcd9378)).regmap, (((88 as i32)) as u32), (((&raw mut (sts1))) as *mut u32));
    regmap_read((*(wcd9378)).regmap, (((89 as i32)) as u32), (((&raw mut (sts2))) as *mut u32));
    regmap_read((*(wcd9378)).regmap, (((90 as i32)) as u32), (((&raw mut (sts3))) as *mut u32));
    (*((*(wcd9378)).tx_swr_dev)).slave_irq_pending = ((if (((((sts1) != 0) || ((sts2) != 0))) || ((sts3) != 0)) { (1 as i32) } else { (0 as i32) })) != 0;
    return (1 as i32);
}

// source line 265
unsafe extern "C" fn wcd9378_init_reg(mut component: *mut snd_soc_component) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut val: u32 = (0 as u32);
    val = snd_soc_component_read(component, (((1075315904 as i32)) as u32));
    if (!((val) != 0)) {
        snd_soc_component_update_bits(component, (((1075314776 as i32)) as u32), (((3 as i32)) as u32), (((3 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((1075314776 as i32)) as u32), (((3 as i32)) as u32), (((1 as i32)) as u32));
    }
    snd_soc_component_update_bits(component, (((1075314947 as i32)) as u32), (((14 as i32)) as u32), (((14 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075314947 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
    snd_soc_component_update_bits(component, (((1075314947 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
    usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
    snd_soc_component_update_bits(component, (((1075314729 as i32)) as u32), (((240 as i32)) as u32), (((176 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075314689 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075314689 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
    usleep_range((((10000 as i32)) as u64), (((10010 as i32)) as u64));
    snd_soc_component_update_bits(component, (((1075314689 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
    snd_soc_component_update_bits(component, (((1075315735 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075314811 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075315813 as i32)) as u32), (((24 as i32)) as u32), (((16 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075315814 as i32)) as u32), (((24 as i32)) as u32), (((16 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075314796 as i32)) as u32), (((7 as i32)) as u32), (((1 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075314799 as i32)) as u32), (((7 as i32)) as u32), (((1 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075314802 as i32)) as u32), (((7 as i32)) as u32), (((1 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075314995 as i32)) as u32), (((15 as i32)) as u32), (((4 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075314998 as i32)) as u32), (((15 as i32)) as u32), (((4 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075314994 as i32)) as u32), (((240 as i32)) as u32), (((80 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075315984 as i32)) as u32), (((7 as i32)) as u32), (((5 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075315993 as i32)) as u32), (((7 as i32)) as u32), (((5 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075315995 as i32)) as u32), (((7 as i32)) as u32), (((6 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075315045 as i32)) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075316144 as i32)) as u32), (((3 as i32)) as u32), (((1 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075316145 as i32)) as u32), (((3 as i32)) as u32), (((2 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075316146 as i32)) as u32), (((3 as i32)) as u32), (((3 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075315969 as i32)) as u32), (((15 as i32)) as u32), (0 as u32));
    (*(wcd9378)).sys_usage = (0 as u32);
    wcd9378_class_load(component);
    return (0 as i32);
}

// source line 377
unsafe extern "C" fn wcd9378_set_port_params(mut component: *mut snd_soc_component, mut slv_prt_type: u8, mut port_id: *mut u8, mut num_ch: *mut u8, mut ch_mask: *mut u8, mut ch_rate: *mut u32, mut port_type: *mut u8, mut path: u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut num_ports: u8 = 0 as u8;
    let mut map: *mut [[codec_port_info; 8]; 8] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[codec_port_info; 8]; 8]);
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    '__lbl_found: {
        num_ports = (0 as u8);
        wcd9378 = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
        match ((((path) as i32)) as i128) {
            1 => '__kf_sw_1: {
                map = (((&raw mut (*(wcd9378)).rx_port_mapping)) as *mut [[codec_port_info; 8]; 8]);
                num_ports = (*(wcd9378)).num_rx_ports;
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                map = (((&raw mut (*(wcd9378)).tx_port_mapping)) as *mut [[codec_port_info; 8]; 8]);
                num_ports = (*(wcd9378)).num_tx_ports;
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s Invalid path selected %u\n\0".as_ptr()) as *const u8), ((b"wcd9378_set_port_params\0".as_ptr()) as *const u8), ((path) as i32));
 };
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
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s Failed to find slave port for type %u\n\0".as_ptr()) as *const u8), ((b"wcd9378_set_port_params\0".as_ptr()) as *const u8), ((slv_prt_type) as i32));
 };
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

// source line 423
unsafe extern "C" fn wcd9378_parse_port_params(mut dev: *mut device, mut prop: *mut u8, mut path: u8) -> i32 {
    let mut dt_array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut map_size: u32 = 0 as u32;
    let mut max_uc: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut cnt: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut map: *mut [[swr_port_params; 4]; 4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [[swr_port_params; 4]; 4]);
    let mut map_uc: *mut [swr_dev_frame_config; 4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [swr_dev_frame_config; 4]);
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_port_map: {
        '__lbl_err_alloc: {
            '__lbl_err_pdata_fail: {
                ret = (0 as i32);
                cnt = (0 as u32);
                wcd9378 = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd9378_priv);
                match ((((path) as i32)) as i128) {
                    0 => '__kf_sw_1: {
                        map = (((&raw mut (*(wcd9378)).tx_port_params)) as *mut [[swr_port_params; 4]; 4]);
                        map_uc = (((&raw mut (*(wcd9378)).swr_tx_port_params)) as *mut [swr_dev_frame_config; 4]);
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
_dev_err(((dev) as *const device), ((b"%s: port params not provided for all usecases\n\0".as_ptr()) as *const u8), ((b"wcd9378_parse_port_params\0".as_ptr()) as *const u8));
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
_dev_err(((dev) as *const device), ((b"%s: Failed to read  port mapping from prop %s\n\0".as_ptr()) as *const u8), ((b"wcd9378_parse_port_params\0".as_ptr()) as *const u8), prop);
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

// source line 491
unsafe extern "C" fn wcd9378_parse_port_mapping(mut dev: *mut device, mut prop: *mut u8, mut path: u8) -> i32 {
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
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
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
                wcd9378 = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd9378_priv);
                match ((((path) as i32)) as i128) {
                    1 => '__kf_sw_1: {
                        map = (((&raw mut (*(wcd9378)).rx_port_mapping)) as *mut [[codec_port_info; 8]; 8]);
                        num_ports = (((&raw mut (*(wcd9378)).num_rx_ports)) as *mut u8);
                        break '__kf_sw_1;
                    },
                    0 => '__kf_sw_1: {
                        map = (((&raw mut (*(wcd9378)).tx_port_mapping)) as *mut [[codec_port_info; 8]; 8]);
                        num_ports = (((&raw mut (*(wcd9378)).num_tx_ports)) as *mut u8);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s Invalid path selected %u\n\0".as_ptr()) as *const u8), ((b"wcd9378_parse_port_mapping\0".as_ptr()) as *const u8), ((path) as i32));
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
_dev_err(((dev) as *const device), ((b"%s: Failed to read  port mapping from prop %s\n\0".as_ptr()) as *const u8), ((b"wcd9378_parse_port_mapping\0".as_ptr()) as *const u8), prop);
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
_dev_err(((dev) as *const device), ((b"%s: Invalid port or channel number\n\0".as_ptr()) as *const u8), ((b"wcd9378_parse_port_mapping\0".as_ptr()) as *const u8));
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

// source line 575
unsafe extern "C" fn wcd9378_tx_connect_port(mut component: *mut snd_soc_component, mut slv_port_type: u8, mut clk_rate: i32, mut enable: u8) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut port_id: u8 = 0 as u8;
    let mut num_ch: u8 = 0 as u8;
    let mut ch_mask: u8 = 0 as u8;
    let mut ch_type: u8 = (0 as u8);
    let mut ch_rate: u32 = 0 as u32;
    let mut slave_ch_idx: i32 = 0 as i32;
    let mut num_port: u8 = (((1 as i32)) as u8);
    let mut ret: i32 = (0 as i32);
    ret = wcd9378_set_port_params(component, slv_port_type, (((&raw mut (port_id))) as *mut u8), (((&raw mut (num_ch))) as *mut u8), (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (ch_rate))) as *mut u32), (((&raw mut (ch_type))) as *mut u8), (0 as u8));
    if (ret) != 0 {
        return ret;
    }
    if (clk_rate) != 0 {
        ch_rate = ((clk_rate) as u32);
    }
    slave_ch_idx = wcd9378_slave_get_slave_ch_val(((slv_port_type) as i32));
    if ((slave_ch_idx) != (((22 as i32)).wrapping_neg())) {
        ch_type = (*((((&raw mut (*(wcd9378)).tx_master_ch_map)) as *mut u8)).wrapping_offset((slave_ch_idx) as isize));
    }
    {  };
    if (enable) != 0 {
        ret = swr_connect_port((*(wcd9378)).tx_swr_dev, (((&raw mut (port_id))) as *mut u8), num_port, (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (ch_rate))) as *mut u32), (((&raw mut (num_ch))) as *mut u8), (((&raw mut (ch_type))) as *mut u8));
    } else {
        ret = swr_disconnect_port((*(wcd9378)).tx_swr_dev, (((&raw mut (port_id))) as *mut u8), num_port, (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (ch_type))) as *mut u8));
    }
    return ret;
}

// source line 614
unsafe extern "C" fn wcd9378_rx_connect_port(mut component: *mut snd_soc_component, mut slv_port_type: u8, mut enable: u8) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut port_id: u8 = 0 as u8;
    let mut num_ch: u8 = 0 as u8;
    let mut ch_mask: u8 = 0 as u8;
    let mut port_type: u8 = 0 as u8;
    let mut ch_rate: u32 = 0 as u32;
    let mut num_port: u8 = (((1 as i32)) as u8);
    let mut ret: i32 = (0 as i32);
    ret = wcd9378_set_port_params(component, slv_port_type, (((&raw mut (port_id))) as *mut u8), (((&raw mut (num_ch))) as *mut u8), (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (ch_rate))) as *mut u32), (((&raw mut (port_type))) as *mut u8), (((1 as i32)) as u8));
    if (ret) != 0 {
        return ret;
    }
    if (enable) != 0 {
        ret = swr_connect_port((*(wcd9378)).rx_swr_dev, (((&raw mut (port_id))) as *mut u8), num_port, (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (ch_rate))) as *mut u32), (((&raw mut (num_ch))) as *mut u8), (((&raw mut (port_type))) as *mut u8));
    } else {
        ret = swr_disconnect_port((*(wcd9378)).rx_swr_dev, (((&raw mut (port_id))) as *mut u8), num_port, (((&raw mut (ch_mask))) as *mut u8), (((&raw mut (port_type))) as *mut u8));
    }
    return ret;
}

// source line 641
unsafe extern "C" fn wcd9378_enable_clsh(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut mode: i32 = (((*(wcd9378)).hph_mode) as i32);
    let mut ret: i32 = (0 as i32);
    {  };
    if ((((((((mode) == ((4 as i32)))) || (((mode) == ((5 as i32)))))) || (((mode) == ((1 as i32)))))) || (((mode) == ((2 as i32))))) {
        wcd9378_rx_connect_port(component, (((18 as i32)) as u8), ((((event) & ((3 as i32)))) as u8));
    }
    if (((event) & ((12 as i32)))) != 0 {
        ret = swr_slvdev_datapath_control((*(wcd9378)).rx_swr_dev, (*((*(wcd9378)).rx_swr_dev)).dev_num, ((0 as i32)) != 0);
    }
    return ret;
}

// source line 667
unsafe extern "C" fn wcd9378_codec_enable_dmic(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut dmic_clk_reg: u32 = 0 as u32;
    let mut dmic_clk_en_reg: u32 = 0 as u32;
    let mut dmic_clk_cnt: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut dmic_ctl_shift: u8 = (0 as u8);
    let mut dmic_clk_shift: u8 = (0 as u8);
    let mut dmic_clk_mask: u8 = (0 as u8);
    let mut dmic2_left_en: u32 = (0 as u32);
    let mut ret: i32 = (0 as i32);
    {  };
    let __kf_sw_s_1: usize = match (((((*(w)).shift) as i32)) as i128) {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        5 => 5,
        _ => 6,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 1 {
            dmic_clk_cnt = (((&raw mut (*(wcd9378)).dmic_0_1_clk_cnt)) as *mut i32);
            dmic_clk_reg = (((1075315810 as i32)) as u32);
            dmic_clk_en_reg = (((1075315804 as i32)) as u32);
            dmic_clk_mask = (((15 as i32)) as u8);
            dmic_clk_shift = (0 as u8);
            dmic_ctl_shift = (0 as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            dmic2_left_en = (((1075315805 as i32)) as u32);
        }
        if __kf_sw_s_1 <= 3 {
            dmic_clk_cnt = (((&raw mut (*(wcd9378)).dmic_2_3_clk_cnt)) as *mut i32);
            dmic_clk_reg = (((1075315810 as i32)) as u32);
            dmic_clk_en_reg = (((1075315805 as i32)) as u32);
            dmic_clk_mask = (((240 as i32)) as u8);
            dmic_clk_shift = (((4 as i32)) as u8);
            dmic_ctl_shift = (((1 as i32)) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            dmic_clk_cnt = (((&raw mut (*(wcd9378)).dmic_4_5_clk_cnt)) as *mut i32);
            dmic_clk_reg = (((1075315811 as i32)) as u32);
            dmic_clk_en_reg = (((1075315806 as i32)) as u32);
            dmic_clk_mask = (((15 as i32)) as u8);
            dmic_clk_shift = (0 as u8);
            dmic_ctl_shift = (((2 as i32)) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 6 {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd9378_codec_enable_dmic\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid DMIC Selection\n\0".as_ptr()) as *const u8), ((b"wcd9378_codec_enable_dmic\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_2: {
            snd_soc_component_update_bits(component, (((1075315802 as i32)) as u32), (((((1 as i32)) << ((((dmic_ctl_shift) as i32)) as u32))) as u32), (0 as u32));
            usleep_range((((250 as i32)) as u64), (((260 as i32)) as u64));
            if (dmic2_left_en) != 0 {
                snd_soc_component_update_bits(component, dmic2_left_en, (((128 as i32)) as u32), (((128 as i32)) as u32));
            }
            snd_soc_component_update_bits(component, dmic_clk_reg, ((dmic_clk_mask) as u32), (((((3 as i32)) << ((((dmic_clk_shift) as i32)) as u32))) as u32));
            snd_soc_component_update_bits(component, dmic_clk_en_reg, (((8 as i32)) as u32), (((8 as i32)) as u32));
            snd_soc_component_update_bits(component, (((1075315803 as i32)) as u32), (((6 as i32)) as u32), (((6 as i32)) as u32));
            ret = swr_slvdev_datapath_control((*(wcd9378)).tx_swr_dev, (*((*(wcd9378)).tx_swr_dev)).dev_num, ((1 as i32)) != 0);
            break '__kf_sw_2;
        },
        8 => '__kf_sw_2: {
            wcd9378_tx_connect_port(component, (((((34 as i32)).wrapping_add((((*(w)).shift) as i32)))) as u8), (0 as i32), (0 as u8));
            snd_soc_component_update_bits(component, (((1075315802 as i32)) as u32), (((((1 as i32)) << ((((dmic_ctl_shift) as i32)) as u32))) as u32), (((((1 as i32)) << ((((dmic_ctl_shift) as i32)) as u32))) as u32));
            if (dmic2_left_en) != 0 {
                snd_soc_component_update_bits(component, dmic2_left_en, (((128 as i32)) as u32), (0 as u32));
            }
            snd_soc_component_update_bits(component, dmic_clk_en_reg, (((8 as i32)) as u32), (0 as u32));
            break '__kf_sw_2;
        },
        _ => {}
    }
    return ret;
}

// source line 769
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9378_get_micb_vout_ctl_val(mut micb_mv: u32) -> i32 {
    if ((((micb_mv) < ((((1000 as i32)) as u32)))) || (((micb_mv) > ((((2850 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013%s: unsupported micbias voltage\n\0".as_ptr()) as *const u8), ((b"wcd9378_get_micb_vout_ctl_val\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (({ let __a: u32 = ((micb_mv).wrapping_sub((((1000 as i32)) as u32))); let __b: u32 = (((50 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
}

// source line 789
unsafe extern "C" fn wcd9378_micb_table_value_set(mut component: *mut snd_soc_component, mut micb_mv: u32, mut micb_num: i32) -> i32 {
    let mut vcout_ctl: i32 = 0 as i32;
    match ((micb_mv) as i128) {
        2200 => '__kf_sw_1: {
            return (240 as i32);
        },
        2700 => '__kf_sw_1: {
            return (241 as i32);
        },
        2800 => '__kf_sw_1: {
            return (242 as i32);
        },
        _ => '__kf_sw_1: {
            vcout_ctl = wcd9378_get_micb_vout_ctl_val(micb_mv);
            if ((micb_num) == ((1 as i32))) {
                snd_soc_component_update_bits(component, (((1075316131 as i32)) as u32), (((255 as i32)) as u32), ((vcout_ctl) as u32));
                return (243 as i32);
            } else {
                if ((micb_num) == ((2 as i32))) {
                    snd_soc_component_update_bits(component, (((1075316132 as i32)) as u32), (((255 as i32)) as u32), ((vcout_ctl) as u32));
                    return (244 as i32);
                } else {
                    if ((micb_num) == ((3 as i32))) {
                        snd_soc_component_update_bits(component, (((1075316133 as i32)) as u32), (((255 as i32)) as u32), ((vcout_ctl) as u32));
                        return (245 as i32);
                    }
                }
            }
        },
    }
    return (0 as i32);
}

// source line 827
unsafe extern "C" fn wcd9378_micb_usage_value_convert(mut component: *mut snd_soc_component, mut micb_mv: u32, mut micb_num: i32) -> i32 {
    match ((micb_mv) as i128) {
        0 => '__kf_sw_1: {
            return (1 as i32);
        },
        1200 => '__kf_sw_1: {
            return (2 as i32);
        },
        1800 => '__kf_sw_1: {
            return (3 as i32);
        },
        2500 => '__kf_sw_1: {
            return (4 as i32);
        },
        2750 => '__kf_sw_1: {
            return (5 as i32);
        },
        _ => '__kf_sw_1: {
            return wcd9378_micb_table_value_set(component, micb_mv, micb_num);
        },
    }
    return (0 as i32);
}

// source line 848
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9378_mbhc_micb_adjust_voltage(mut component: *mut snd_soc_component, mut req_volt: i32, mut micb_num: i32) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut micb_usage: i32 = (0 as i32);
    let mut micb_mask: i32 = (0 as i32);
    let mut req_vout_ctl: i32 = (0 as i32);
    if ((wcd9378) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv))) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: wcd9378 private data is NULL\n\0".as_ptr()) as *const u8), ((b"wcd9378_mbhc_micb_adjust_voltage\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((micb_num) as i128) {
        1 => '__kf_sw_1: {
            micb_usage = (1090519200 as i32);
            micb_mask = (255 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            micb_usage = (1094713496 as i32);
            micb_mask = (255 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            micb_usage = (1098907800 as i32);
            micb_mask = (255 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: wcd9378 private data is NULL\n\0".as_ptr()) as *const u8), ((b"wcd9378_mbhc_micb_adjust_voltage\0".as_ptr()) as *const u8));
 };
            break '__kf_sw_1;
        },
    }
    mutex_lock((((&raw mut (*(wcd9378)).micb_lock)) as *mut mutex));
    req_vout_ctl = wcd9378_micb_usage_value_convert(component, ((req_volt) as u32), micb_num);
    snd_soc_component_update_bits(component, ((micb_usage) as u32), ((micb_mask) as u32), ((req_vout_ctl) as u32));
    if ((micb_num) == ((2 as i32))) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: sj micbias set\n\0".as_ptr()) as *const u8), ((b"wcd9378_mbhc_micb_adjust_voltage\0".as_ptr()) as *const u8));
 };
        snd_soc_component_update_bits(component, (((1086326680 as i32)) as u32), (((255 as i32)) as u32), ((req_vout_ctl) as u32));
        (*(wcd9378)).curr_micbias2 = ((req_volt) as u32);
    }
    mutex_unlock((((&raw mut (*(wcd9378)).micb_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9378_disable_bcs_before_slow_insert(mut component: *mut snd_soc_component, mut bcs_disable: bool) {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if ((*(wcd9378)).update_wcd_event).is_some() {
        if bcs_disable {
            (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((5 as i32)) as u16), (0 as u32));
        } else {
            (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((5 as i32)) as u16), (((1 as i32)) as u32));
        }
    }
}

// source line 919
unsafe extern "C" fn wcd9378_pde_act_ps_check(mut component: *mut snd_soc_component, mut pde_reg: u32, mut req_ps: i32) -> i32 {
    let mut act_ps: i32 = (0 as i32);
    let mut retry: i32 = (0 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            act_ps = ((snd_soc_component_read(component, pde_reg)) as i32);
            if ((act_ps) != (req_ps)) {
                usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
            } else {
                return (0 as i32);
            }
        }
        if !((({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __nv }) < ((5 as i32)))) { break '__kf_loop_1; }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 935
unsafe extern "C" fn wcd9378_get_clk_rate(mut mode: i32) -> i32 {
    let mut rate: i32 = 0 as i32;
    match ((mode) as i128) {
        3 => '__kf_sw_1: {
            rate = (4800000 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rate = (9600000 as i32);
            break '__kf_sw_1;
        },
    }
    (0 as i32);
    return rate;
}

// source line 955
unsafe extern "C" fn wcd9378_get_adc_mode_val(mut mode: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((mode) as i128) {
        0 | 2 => '__kf_sw_1: {
            ret = (3 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = (1 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = (5 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013%s: invalid ADC mode value %d\n\0".as_ptr()) as *const u8), ((b"wcd9378_get_adc_mode_val\0".as_ptr()) as *const u8), mode) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 978
unsafe extern "C" fn wcd9378_sys_usage_auto_udpate(mut component: *mut snd_soc_component, mut sys_usage_bit: i32, mut set_enable: bool) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut i: i32 = 0 as i32;
    '__lbl_exit: {
        wcd9378 = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
        i = (0 as i32);
        {  };
        mutex_lock((((&raw mut (*(wcd9378)).sys_usage_lock)) as *mut mutex));
        if set_enable {
            set_bit(((sys_usage_bit) as i64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *mut u64));
            if (((((((*((((&raw const (sys_usage))) as *const i32)).wrapping_offset(((*(wcd9378)).sys_usage) as isize))) as u64)) & ((*(wcd9378)).sys_usage_status))) == ((*(wcd9378)).sys_usage_status)) {
                break '__lbl_exit;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((13 as i32)))) { break '__kf_loop_1; }
                    if (((((((*((((&raw const (sys_usage))) as *const i32)).wrapping_offset((i) as isize))) as u64)) & ((*(wcd9378)).sys_usage_status))) == ((*(wcd9378)).sys_usage_status)) {
                        snd_soc_component_update_bits(component, (((1075315969 as i32)) as u32), (((15 as i32)) as u32), ((i) as u32));
                        (*(wcd9378)).sys_usage = ((i) as u32);
                        {  };
                        break '__lbl_exit;
                    }
                }
            }
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: cannot find sys_usage\n\0".as_ptr()) as *const u8), ((b"wcd9378_sys_usage_auto_udpate\0".as_ptr()) as *const u8));
 };
        } else {
            clear_bit(((sys_usage_bit) as i64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *mut u64));
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(wcd9378)).sys_usage_lock)) as *mut mutex));
    return (0 as i32);
    0 as i32
}

// source line 1023
unsafe extern "C" fn wcd9378_sys_usage_bit_get(mut component: *mut snd_soc_component, mut w_shift: u32, mut sys_usage_bit: *mut i32, mut event: i32) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            match ((w_shift) as i128) {
                30 => '__kf_sw_2: {
                    if ((((snd_soc_component_read(component, (((1075314990 as i32)) as u32))) & ((((7 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
                        (*(sys_usage_bit)) = (7 as i32);
                    } else {
                        if ((((snd_soc_component_read(component, (((1075314990 as i32)) as u32))) & ((((7 as i32)) as u32)))) == ((((2 as i32)) as u32))) {
                            (*(sys_usage_bit)) = (6 as i32);
                        } else {
                            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: unsupport usecase, pls check\n\0".as_ptr()) as *const u8), ((b"wcd9378_sys_usage_bit_get\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                    break '__kf_sw_2;
                },
                31 => '__kf_sw_2: {
                    if ((((snd_soc_component_read(component, (((1075314990 as i32)) as u32))) & ((((56 as i32)) as u32)))) == ((((16 as i32)) as u32))) {
                        (*(sys_usage_bit)) = (5 as i32);
                    } else {
                        if ((((snd_soc_component_read(component, (((1075314990 as i32)) as u32))) & ((((56 as i32)) as u32)))) == ((((24 as i32)) as u32))) {
                            (*(sys_usage_bit)) = (4 as i32);
                        } else {
                            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: unsupport usecase, pls check\n\0".as_ptr()) as *const u8), ((b"wcd9378_sys_usage_bit_get\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                    break '__kf_sw_2;
                },
                32 => '__kf_sw_2: {
                    if ((((snd_soc_component_read(component, (((1075314991 as i32)) as u32))) & ((((7 as i32)) as u32)))) == ((((1 as i32)) as u32))) {
                        (*(sys_usage_bit)) = (3 as i32);
                    } else {
                        if ((((snd_soc_component_read(component, (((1075314991 as i32)) as u32))) & ((((7 as i32)) as u32)))) == ((((3 as i32)) as u32))) {
                            (*(sys_usage_bit)) = (2 as i32);
                        } else {
                            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: unsupport usecase, pls check\n\0".as_ptr()) as *const u8), ((b"wcd9378_sys_usage_bit_get\0".as_ptr()) as *const u8));
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            match ((w_shift) as i128) {
                30 => '__kf_sw_3: {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        (*(sys_usage_bit)) = (7 as i32);
                    }
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        (*(sys_usage_bit)) = (6 as i32);
                    }
                    break '__kf_sw_3;
                },
                31 => '__kf_sw_3: {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        (*(sys_usage_bit)) = (5 as i32);
                    }
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        (*(sys_usage_bit)) = (4 as i32);
                    }
                    break '__kf_sw_3;
                },
                32 => '__kf_sw_3: {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        (*(sys_usage_bit)) = (3 as i32);
                    }
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        (*(sys_usage_bit)) = (2 as i32);
                    }
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    break '__kf_sw_3;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    {  };
    return (0 as i32);
}

// source line 1121
unsafe extern "C" fn wcd9378_tx_sequencer_enable(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut mode_val: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut rate: i32 = (0 as i32);
    let mut sys_usage_bit: i32 = (0 as i32);
    {  };
    ret = wcd9378_sys_usage_bit_get(component, (((*(w)).shift) as u32), (((&raw mut (sys_usage_bit))) as *mut i32), event);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wcd9378_sys_usage_auto_udpate(component, sys_usage_bit, ((1 as i32)) != 0);
            mode_val = wcd9378_get_adc_mode_val((((*((((&raw mut (*(wcd9378)).tx_mode)) as *mut u32)).wrapping_offset(((((((*(w)).shift) as i32)).wrapping_sub((30 as i32)))) as isize))) as i32));
            if ((mode_val) < ((0 as i32))) {
                {  };
                mode_val = (3 as i32);
            }
            rate = wcd9378_get_clk_rate((((*((((&raw mut (*(wcd9378)).tx_mode)) as *mut u32)).wrapping_offset(((((((*(w)).shift) as i32)).wrapping_sub((30 as i32)))) as isize))) as i32));
            if (((((((*(w)).shift) as i32)) == ((31 as i32)))) && (((((snd_soc_component_read(component, (((1075314990 as i32)) as u32))) & ((((56 as i32)) as u32)))) == ((((16 as i32)) as u32))))) {
                if (!((*(wcd9378)).bcs_dis)) {
                    wcd9378_tx_connect_port(component, (((29 as i32)) as u8), (4800000 as i32), (((1 as i32)) as u8));
                    set_bit((((6 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
                }
            }
            set_bit((((((((*(w)).shift) as i32)).wrapping_sub((30 as i32)))) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            wcd9378_tx_connect_port(component, (*(w)).shift, rate, (((1 as i32)) as u8));
            match (((((*(w)).shift) as i32)) as i128) {
                30 => '__kf_sw_2: {
                    snd_soc_component_update_bits(component, (((1090519200 as i32)) as u32), (((255 as i32)) as u32), ((mode_val) as u32));
                    snd_soc_component_update_bits(component, (((1075314703 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((1090519304 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
                    break '__kf_sw_2;
                },
                31 => '__kf_sw_2: {
                    if ((((snd_soc_component_read(component, (((1075314990 as i32)) as u32))) & ((((56 as i32)) as u32)))) == ((((16 as i32)) as u32))) {
                        snd_soc_component_update_bits(component, (((1086326688 as i32)) as u32), (((255 as i32)) as u32), ((mode_val) as u32));
                        snd_soc_component_update_bits(component, (((1086326792 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
                    } else {
                        snd_soc_component_update_bits(component, (((1094713504 as i32)) as u32), (((255 as i32)) as u32), ((mode_val) as u32));
                        snd_soc_component_update_bits(component, (((1075314703 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
                        snd_soc_component_update_bits(component, (((1094713608 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
                    }
                    break '__kf_sw_2;
                },
                32 => '__kf_sw_2: {
                    snd_soc_component_update_bits(component, (((1098907808 as i32)) as u32), (((255 as i32)) as u32), ((mode_val) as u32));
                    snd_soc_component_update_bits(component, (((1075314705 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((1098907912 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            usleep_range((((800 as i32)) as u64), (((810 as i32)) as u64));
            ret = swr_slvdev_datapath_control((*(wcd9378)).tx_swr_dev, (*((*(wcd9378)).tx_swr_dev)).dev_num, ((1 as i32)) != 0);
            match (((((*(w)).shift) as i32)) as i128) {
                30 => '__kf_sw_3: {
                    snd_soc_component_update_bits(component, (((1075314703 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
                    ret = wcd9378_pde_act_ps_check(component, (((1091043584 as i32)) as u32), (0 as i32));
                    if (ret) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: TX0 sequencer power on failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_tx_sequencer_enable\0".as_ptr()) as *const u8));
 };
                    } else {
                        {  };
                    }
                    break '__kf_sw_3;
                },
                31 => '__kf_sw_3: {
                    snd_soc_component_update_bits(component, (((1075314703 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        ret = wcd9378_pde_act_ps_check(component, (((1086851072 as i32)) as u32), (0 as i32));
                    } else {
                        ret = wcd9378_pde_act_ps_check(component, (((1095237888 as i32)) as u32), (0 as i32));
                    }
                    if (ret) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: TX1 sequencer power on failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_tx_sequencer_enable\0".as_ptr()) as *const u8));
 };
                    } else {
                        {  };
                    }
                    break '__kf_sw_3;
                },
                32 => '__kf_sw_3: {
                    snd_soc_component_update_bits(component, (((1075314705 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
                    ret = wcd9378_pde_act_ps_check(component, (((1099432192 as i32)) as u32), (0 as i32));
                    if (ret) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: TX2 sequencer power on failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_tx_sequencer_enable\0".as_ptr()) as *const u8));
 };
                    } else {
                        {  };
                    }
                    break '__kf_sw_3;
                },
                _ => {}
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wcd9378_tx_connect_port(component, (*(w)).shift, (0 as i32), (0 as u8));
            if (((((((*(w)).shift) as i32)) == ((31 as i32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                wcd9378_tx_connect_port(component, (((29 as i32)) as u8), (0 as i32), (0 as u8));
                clear_bit((((6 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            }
            match (((((*(w)).shift) as i32)) as i128) {
                30 => '__kf_sw_4: {
                    snd_soc_component_update_bits(component, (((1090519200 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((1075314703 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((1090519304 as i32)) as u32), (((255 as i32)) as u32), (((3 as i32)) as u32));
                    break '__kf_sw_4;
                },
                31 => '__kf_sw_4: {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        snd_soc_component_update_bits(component, (((1086326688 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
                        snd_soc_component_update_bits(component, (((1086326792 as i32)) as u32), (((255 as i32)) as u32), (((3 as i32)) as u32));
                    }
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        snd_soc_component_update_bits(component, (((1094713504 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
                        snd_soc_component_update_bits(component, (((1075314703 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
                        snd_soc_component_update_bits(component, (((1094713608 as i32)) as u32), (((255 as i32)) as u32), (((3 as i32)) as u32));
                    }
                    break '__kf_sw_4;
                },
                32 => '__kf_sw_4: {
                    snd_soc_component_update_bits(component, (((1098907808 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((1075314705 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((1098907912 as i32)) as u32), (((255 as i32)) as u32), (((3 as i32)) as u32));
                    break '__kf_sw_4;
                },
                _ => '__kf_sw_4: {
                    break '__kf_sw_4;
                },
            }
            usleep_range((((800 as i32)) as u64), (((810 as i32)) as u64));
            match (((((*(w)).shift) as i32)) as i128) {
                30 => '__kf_sw_5: {
                    ret = wcd9378_pde_act_ps_check(component, (((1090519304 as i32)) as u32), (3 as i32));
                    if (ret) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: TX0 sequencer tear down failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_tx_sequencer_enable\0".as_ptr()) as *const u8));
 };
                    } else {
                        {  };
                    }
                    break '__kf_sw_5;
                },
                31 => '__kf_sw_5: {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        ret = wcd9378_pde_act_ps_check(component, (((1086326792 as i32)) as u32), (3 as i32));
                    }
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        ret = wcd9378_pde_act_ps_check(component, (((1094713608 as i32)) as u32), (3 as i32));
                    }
                    if (ret) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: TX1 sequencer tear down failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_tx_sequencer_enable\0".as_ptr()) as *const u8));
 };
                    } else {
                        {  };
                    }
                    break '__kf_sw_5;
                },
                32 => '__kf_sw_5: {
                    ret = wcd9378_pde_act_ps_check(component, (((1098907912 as i32)) as u32), (3 as i32));
                    if (ret) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: TX2 sequencer tear down failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_tx_sequencer_enable\0".as_ptr()) as *const u8));
 };
                    } else {
                        {  };
                    }
                    break '__kf_sw_5;
                },
                _ => '__kf_sw_5: {
                    break '__kf_sw_5;
                },
            }
            wcd9378_sys_usage_auto_udpate(component, sys_usage_bit, ((0 as i32)) != 0);
            ret = swr_slvdev_datapath_control((*(wcd9378)).tx_swr_dev, (*((*(wcd9378)).tx_swr_dev)).dev_num, ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 1408
unsafe extern "C" fn wcd9378_tx_swr_ctrl(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut ret: i32 = (0 as i32);
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wcd9378_tx_connect_port(component, (*(w)).shift, (2400000 as i32), (((1 as i32)) as u8));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            ret = swr_slvdev_datapath_control((*(wcd9378)).tx_swr_dev, (*((*(wcd9378)).tx_swr_dev)).dev_num, ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 1432
unsafe extern "C" fn wcd9378_codec_enable_micbias(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut micb_num: i32 = (0 as i32);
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
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wcd9378_micbias_control(component, micb_num, (2 as i32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wcd9378_micbias_control(component, micb_num, (3 as i32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1469
unsafe extern "C" fn wcd9378_codec_enable_micbias_pullup(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut micb_num: i32 = (0 as i32);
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
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wcd9378_micbias_control(component, micb_num, (0 as i32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wcd9378_micbias_control(component, micb_num, (1 as i32), ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9378_soc_get_mbhc(mut component: *mut snd_soc_component) -> *mut wcd9378_mbhc {
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd9378_soc_get_mbhc\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid params, NULL component\n\0".as_ptr()) as *const u8), ((b"wcd9378_soc_get_mbhc\0".as_ptr()) as *const u8)) };
}
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_mbhc);
    }
    wcd9378 = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if (!(!(wcd9378).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd9378_soc_get_mbhc\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd9378 is NULL\n\0".as_ptr()) as *const u8), ((b"wcd9378_soc_get_mbhc\0".as_ptr()) as *const u8)) };
}
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_mbhc);
    }
    return (*(wcd9378)).mbhc;
}

// source line 1531
unsafe extern "C" fn wcd9378_check_irq_status(mut irq_info: *mut wcd_irq_info, mut irq: i32) -> bool {
    let mut desc: *mut irq_desc = irq_to_desc(((regmap_irq_get_virq((*(irq_info)).irq_chip, irq)) as u32));
    if (((*(desc)).depth) == ((0 as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1543
unsafe extern "C" fn wcd9378_codec_hphl_dac_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wcd9378_sys_usage_auto_udpate(component, (12 as i32), ((1 as i32)) != 0);
            snd_soc_component_update_bits(component, (((1075314894 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            snd_soc_component_update_bits(component, (((1075314894 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            snd_soc_component_update_bits(component, (((1075315790 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
            snd_soc_component_update_bits(component, (((1075314905 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                wcd9378_rx_connect_port(component, (((14 as i32)) as u8), (((1 as i32)) as u8));
                set_bit((((13 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            }
            if (*(wcd9378)).comp1_enable {
                snd_soc_component_update_bits(component, (((1075315732 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                wcd9378_rx_connect_port(component, (((16 as i32)) as u8), (((1 as i32)) as u8));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((1075314894 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((1075314894 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                snd_soc_component_update_bits(component, (((1075315790 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    wcd9378_rx_connect_port(component, (((14 as i32)) as u8), (0 as u8));
                    clear_bit((((13 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
                }
            }
            if (*(wcd9378)).comp1_enable {
                wcd9378_rx_connect_port(component, (((16 as i32)) as u8), (0 as u8));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1611
unsafe extern "C" fn wcd9378_codec_hphr_dac_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            wcd9378_sys_usage_auto_udpate(component, (12 as i32), ((1 as i32)) != 0);
            snd_soc_component_update_bits(component, (((1075314894 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            snd_soc_component_update_bits(component, (((1075314894 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            snd_soc_component_update_bits(component, (((1075315790 as i32)) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
            snd_soc_component_update_bits(component, (((1075314905 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                wcd9378_rx_connect_port(component, (((15 as i32)) as u8), (((1 as i32)) as u8));
                set_bit((((14 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            }
            if (*(wcd9378)).comp2_enable {
                snd_soc_component_update_bits(component, (((1075315732 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                wcd9378_rx_connect_port(component, (((17 as i32)) as u8), (((1 as i32)) as u8));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((1075314894 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((1075314894 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                snd_soc_component_update_bits(component, (((1075315790 as i32)) as u32), (((8 as i32)) as u32), (0 as u32));
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    wcd9378_rx_connect_port(component, (((15 as i32)) as u8), (0 as u8));
                    clear_bit((((14 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
                }
            }
            if (*(wcd9378)).comp2_enable {
                wcd9378_rx_connect_port(component, (((17 as i32)) as u8), (0 as u8));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1678
unsafe extern "C" fn wcd9378_codec_enable_hphl_pa(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if ((*(wcd9378)).update_wcd_event).is_some() {
                (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (((1 as i32)) as u32));
            }
            if ((*(wcd9378)).update_wcd_event).is_some() {
                (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (0 as u32));
            }
            if (!(wcd9378_check_irq_status((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (13 as i32)))) {
                wcd_enable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (13 as i32));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wcd9378_sys_usage_auto_udpate(component, (12 as i32), ((0 as i32)) != 0);
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                if ((*(wcd9378)).update_wcd_event).is_some() {
                    (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (((1 as i32)) as u32));
                }
                wcd_disable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (13 as i32));
            }
            if ((((*(wcd9378)).update_wcd_event).is_some()) && (((((*(wcd9378)).comp1_enable) as i32)) != 0)) {
                (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((4 as i32)) as u16), (0 as u32));
            }
            blocking_notifier_call_chain((((&raw mut (*((*(wcd9378)).mbhc)).notifier)) as *mut blocking_notifier_head), (((10 as i32)) as u64), (((((&raw mut (*((*(wcd9378)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1734
unsafe extern "C" fn wcd9378_codec_enable_hphr_pa(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if ((*(wcd9378)).update_wcd_event).is_some() {
                (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (((65537 as i32)) as u32));
            }
            if ((*(wcd9378)).update_wcd_event).is_some() {
                (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (((65536 as i32)) as u32));
            }
            if (!(wcd9378_check_irq_status((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (14 as i32)))) {
                wcd_enable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (14 as i32));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            wcd9378_sys_usage_auto_udpate(component, (12 as i32), ((0 as i32)) != 0);
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                if ((*(wcd9378)).update_wcd_event).is_some() {
                    (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (((65537 as i32)) as u32));
                }
                wcd_disable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (14 as i32));
            }
            if ((((*(wcd9378)).update_wcd_event).is_some()) && (((((*(wcd9378)).comp2_enable) as i32)) != 0)) {
                (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((4 as i32)) as u16), (((65536 as i32)) as u32));
            }
            blocking_notifier_call_chain((((&raw mut (*((*(wcd9378)).mbhc)).notifier)) as *mut blocking_notifier_head), (((12 as i32)) as u64), (((((&raw mut (*((*(wcd9378)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1790
unsafe extern "C" fn wcd9378_codec_enable_aux_pa(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut ret: i32 = (0 as i32);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            ret = swr_slvdev_datapath_control((*(wcd9378)).rx_swr_dev, (*((*(wcd9378)).rx_swr_dev)).dev_num, ((1 as i32)) != 0);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                if ((*(wcd9378)).update_wcd_event).is_some() {
                    (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (((65536 as i32)) as u32));
                }
                if (!(wcd9378_check_irq_status((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (14 as i32)))) {
                    wcd_enable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (14 as i32));
                }
                set_bit((((11 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            } else {
                if ((*(wcd9378)).update_wcd_event).is_some() {
                    (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (((131072 as i32)) as u32));
                }
                if (!(wcd9378_check_irq_status((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (15 as i32)))) {
                    wcd_enable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (15 as i32));
                }
            }
            ret = wcd9378_pde_act_ps_check(component, (((1082655744 as i32)) as u32), (0 as i32));
            if (ret) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: SA sequencer power on failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_codec_enable_aux_pa\0".as_ptr()) as *const u8));
 };
            } else {
                {  };
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                wcd9378_sys_usage_auto_udpate(component, (10 as i32), ((0 as i32)) != 0);
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    if ((*(wcd9378)).update_wcd_event).is_some() {
                        (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (((65537 as i32)) as u32));
                    }
                    wcd_disable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (14 as i32));
                }
            } else {
                wcd9378_sys_usage_auto_udpate(component, (9 as i32), ((0 as i32)) != 0);
                if ((*(wcd9378)).update_wcd_event).is_some() {
                    (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (((131073 as i32)) as u32));
                }
                wcd_disable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (15 as i32));
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 1866
unsafe extern "C" fn wcd9378_codec_enable_ear_pa(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut ret: i32 = (0 as i32);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            ret = swr_slvdev_datapath_control((*(wcd9378)).rx_swr_dev, (*((*(wcd9378)).rx_swr_dev)).dev_num, ((1 as i32)) != 0);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                if ((*(wcd9378)).update_wcd_event).is_some() {
                    (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (0 as u32));
                }
                if (!(wcd9378_check_irq_status((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (13 as i32)))) {
                    wcd_enable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (13 as i32));
                }
                set_bit((((12 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            } else {
                if ((*(wcd9378)).update_wcd_event).is_some() {
                    (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (((131072 as i32)) as u32));
                }
                if (!(wcd9378_check_irq_status((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (15 as i32)))) {
                    wcd_enable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (15 as i32));
                }
            }
            ret = wcd9378_pde_act_ps_check(component, (((1082655744 as i32)) as u32), (0 as i32));
            if (ret) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: SA sequencer power on failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_codec_enable_ear_pa\0".as_ptr()) as *const u8));
 };
            } else {
                {  };
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                wcd9378_sys_usage_auto_udpate(component, (11 as i32), ((0 as i32)) != 0);
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    if ((*(wcd9378)).update_wcd_event).is_some() {
                        (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (((1 as i32)) as u32));
                    }
                    wcd_disable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (13 as i32));
                }
            } else {
                wcd9378_sys_usage_auto_udpate(component, (8 as i32), ((0 as i32)) != 0);
                if ((*(wcd9378)).update_wcd_event).is_some() {
                    (((*(wcd9378)).update_wcd_event).unwrap_unchecked())((*(wcd9378)).handle, (((1 as i32)) as u16), (((131073 as i32)) as u32));
                }
                wcd_disable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (15 as i32));
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 1945
unsafe extern "C" fn wcd9378_get_hph_pwr_level(mut hph_mode: i32) -> i32 {
    match ((hph_mode) as i128) {
        4 | 8 => '__kf_sw_1: {
            return (0 as i32);
        },
        2 | 7 => '__kf_sw_1: {
            return (1 as i32);
        },
        1 | 6 => '__kf_sw_1: {
            return (2 as i32);
        },
        _ => '__kf_sw_1: {
            return (3 as i32);
        },
    }
    return (3 as i32);
}

// source line 1967
unsafe extern "C" fn wcd9378_hph_set_channel_volume(mut component: *mut snd_soc_component) {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut msb_val: u8 = (0 as u8);
    let mut lsb_val: u8 = (0 as u8);
    if (((!((*(wcd9378)).comp1_enable))) && ((!((*(wcd9378)).comp2_enable)))) {
        msb_val = (((((((*(wcd9378)).hph_gain) as i32)) >> (((8 as i32)) as u32))) as u8);
        lsb_val = (((((((*(wcd9378)).hph_gain) as i32)) & ((255 as i32)))) as u8);
        regmap_write((*(wcd9378)).regmap, (((1086350097 as i32)) as u32), ((msb_val) as u32));
        regmap_write((*(wcd9378)).regmap, (((1086341905 as i32)) as u32), ((lsb_val) as u32));
        regmap_write((*(wcd9378)).regmap, (((1086350098 as i32)) as u32), ((msb_val) as u32));
        regmap_write((*(wcd9378)).regmap, (((1086341906 as i32)) as u32), ((lsb_val) as u32));
    }
}

// source line 1986
unsafe extern "C" fn wcd9378_mute_rx_check(mut component: *mut snd_soc_component) -> bool {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 2000
unsafe extern "C" fn wcd9378_hph_sequencer_enable(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut power_level: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut swr_dev: *mut swr_device = (*(wcd9378)).tx_swr_dev;
    let mut commit_val: u8 = (((2 as i32)) as u8);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            regmap_write((*(wcd9378)).regmap, (((1086324744 as i32)) as u32), (((2 as i32)) as u32));
            if (((!((*(wcd9378)).comp1_enable))) || ((!((*(wcd9378)).comp2_enable)))) {
                snd_soc_component_update_bits(component, (((1075315991 as i32)) as u32), (((7 as i32)) as u32), (((7 as i32)) as u32));
                snd_soc_component_update_bits(component, (((1075315996 as i32)) as u32), (((7 as i32)) as u32), (((7 as i32)) as u32));
            }
            if (((((((((*(wcd9378)).hph_mode) == ((((3 as i32)) as u32)))) || ((((*(wcd9378)).hph_mode) == ((((6 as i32)) as u32)))))) || ((((*(wcd9378)).hph_mode) == ((((7 as i32)) as u32)))))) || ((((*(wcd9378)).hph_mode) == ((((8 as i32)) as u32))))) {
                snd_soc_component_update_bits(component, (((1075315050 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
            }
            power_level = wcd9378_get_hph_pwr_level((((*(wcd9378)).hph_mode) as i32));
            snd_soc_component_update_bits(component, (((1086324896 as i32)) as u32), (((255 as i32)) as u32), ((power_level) as u32));
            snd_soc_component_update_bits(component, (((1086325896 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            wcd9378_hph_set_channel_volume(component);
            if (((!((*(wcd9378)).comp1_enable))) || ((!((*(wcd9378)).comp2_enable)))) {
                usleep_range((((26000 as i32)) as u64), (((26100 as i32)) as u64));
            } else {
                usleep_range((((15000 as i32)) as u64), (((15100 as i32)) as u64));
            }
            regmap_write((*(wcd9378)).regmap, (((1086341897 as i32)) as u32), (0 as u32));
            regmap_write((*(wcd9378)).regmap, (((1086341898 as i32)) as u32), (0 as u32));
            if (((*(wcd9378)).sys_usage) == ((((10 as i32)) as u32))) {
                regmap_write((*(wcd9378)).regmap, (((1082131336 as i32)) as u32), (0 as u32));
            }
            swr_write(swr_dev, (*(swr_dev)).dev_num, (((76 as i32)) as u16), (((((&raw mut (commit_val))) as *mut u8)) as *const core::ffi::c_void));
            ret = swr_slvdev_datapath_control((*(wcd9378)).rx_swr_dev, (*((*(wcd9378)).rx_swr_dev)).dev_num, ((1 as i32)) != 0);
            ret = wcd9378_pde_act_ps_check(component, (((1086850176 as i32)) as u32), (0 as i32));
            if (ret) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: HPH sequencer power on failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_hph_sequencer_enable\0".as_ptr()) as *const u8));
 };
            } else {
                {  };
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((1086325896 as i32)) as u32), (((255 as i32)) as u32), (((3 as i32)) as u32));
            if (((!((*(wcd9378)).comp1_enable))) || ((!((*(wcd9378)).comp2_enable)))) {
                usleep_range((((30000 as i32)) as u64), (((30100 as i32)) as u64));
            } else {
                usleep_range((((17000 as i32)) as u64), (((17100 as i32)) as u64));
            }
            ret = wcd9378_pde_act_ps_check(component, (((1086850176 as i32)) as u32), (3 as i32));
            if (ret) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: HPH sequencer tear down failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_hph_sequencer_enable\0".as_ptr()) as *const u8));
 };
            } else {
                {  };
            }
            if wcd9378_mute_rx_check(component) {
                regmap_write((*(wcd9378)).regmap, (((1086341897 as i32)) as u32), (((1 as i32)) as u32));
                regmap_write((*(wcd9378)).regmap, (((1086341898 as i32)) as u32), (((1 as i32)) as u32));
                swr_write(swr_dev, (*(swr_dev)).dev_num, (((76 as i32)) as u16), (((((&raw mut (commit_val))) as *mut u8)) as *const core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2108
unsafe extern "C" fn wcd9378_codec_ear_dac_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut ear_rx2: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    {  };
    ear_rx2 = ((((snd_soc_component_read(component, (((1075315791 as i32)) as u32))) & ((((1 as i32)) as u32)))) as i32);
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((1075314698 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
            if (!((ear_rx2) != 0)) {
                snd_soc_component_update_bits(component, (((1075315790 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
                wcd9378_sys_usage_auto_udpate(component, (11 as i32), ((1 as i32)) != 0);
                if (*(wcd9378)).comp1_enable {
                    snd_soc_component_update_bits(component, (((1075315732 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
                    wcd9378_rx_connect_port(component, (((16 as i32)) as u8), (((1 as i32)) as u8));
                }
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    wcd9378_rx_connect_port(component, (((14 as i32)) as u8), (((1 as i32)) as u8));
                    set_bit((((13 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
                }
            } else {
                wcd9378_sys_usage_auto_udpate(component, (8 as i32), ((1 as i32)) != 0);
                snd_soc_component_update_bits(component, (((1075316163 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
                snd_soc_component_update_bits(component, (((1075315050 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
                if ((*(wcd9378)).rx2_clk_mode) != 0 {
                    snd_soc_component_update_bits(component, (((1075315723 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
                }
                wcd9378_rx_connect_port(component, (((19 as i32)) as u8), (((1 as i32)) as u8));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((1075314698 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    snd_soc_component_update_bits(component, (((1075315790 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        wcd9378_rx_connect_port(component, (((14 as i32)) as u8), (0 as u8));
                        clear_bit((((13 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
                    }
                    if (*(wcd9378)).comp1_enable {
                        snd_soc_component_update_bits(component, (((1075315732 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
                        wcd9378_rx_connect_port(component, (((16 as i32)) as u8), (0 as u8));
                    }
                }
                clear_bit((((12 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            } else {
                wcd9378_rx_connect_port(component, (((19 as i32)) as u8), (0 as u8));
                ret = swr_slvdev_datapath_control((*(wcd9378)).rx_swr_dev, (*((*(wcd9378)).rx_swr_dev)).dev_num, ((0 as i32)) != 0);
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 2195
unsafe extern "C" fn wcd9378_codec_aux_dac_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut aux_rx2: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    {  };
    aux_rx2 = ((((snd_soc_component_read(component, (((1075315791 as i32)) as u32))) & ((((1 as i32)) as u32)))) as i32);
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((1075314984 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
            if (!((aux_rx2) != 0)) {
                snd_soc_component_update_bits(component, (((1075315790 as i32)) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
                wcd9378_sys_usage_auto_udpate(component, (10 as i32), ((1 as i32)) != 0);
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    wcd9378_rx_connect_port(component, (((15 as i32)) as u8), (((1 as i32)) as u8));
                    set_bit((((14 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
                }
            } else {
                wcd9378_sys_usage_auto_udpate(component, (9 as i32), ((1 as i32)) != 0);
                if ((*(wcd9378)).rx2_clk_mode) != 0 {
                    snd_soc_component_update_bits(component, (((1075315723 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
                }
                wcd9378_rx_connect_port(component, (((19 as i32)) as u8), (((1 as i32)) as u8));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((1075314984 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(wcd9378)).sys_usage_status)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        wcd9378_rx_connect_port(component, (((15 as i32)) as u8), (0 as u8));
                        clear_bit((((14 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
                    }
                }
                clear_bit((((11 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            } else {
                wcd9378_rx_connect_port(component, (((19 as i32)) as u8), (0 as u8));
                ret = swr_slvdev_datapath_control((*(wcd9378)).rx_swr_dev, (*((*(wcd9378)).rx_swr_dev)).dev_num, ((0 as i32)) != 0);
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ret;
}

// source line 2260
unsafe extern "C" fn wcd9378_sa_sequencer_enable(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut ret: i32 = (0 as i32);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((1082131464 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            usleep_range((((8600 as i32)) as u64), (((8610 as i32)) as u64));
            regmap_write((*(wcd9378)).regmap, (((1082131336 as i32)) as u32), (0 as u32));
            if (((*(wcd9378)).sys_usage) == ((((10 as i32)) as u32))) {
                regmap_write((*(wcd9378)).regmap, (((1086325513 as i32)) as u32), (0 as u32));
                regmap_write((*(wcd9378)).regmap, (((1086325514 as i32)) as u32), (0 as u32));
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if wcd9378_mute_rx_check(component) {
                regmap_write((*(wcd9378)).regmap, (((1082131336 as i32)) as u32), (((1 as i32)) as u32));
            }
            snd_soc_component_update_bits(component, (((1082131464 as i32)) as u32), (((255 as i32)) as u32), (((3 as i32)) as u32));
            usleep_range((((15400 as i32)) as u64), (((15410 as i32)) as u64));
            ret = wcd9378_pde_act_ps_check(component, (((1082655744 as i32)) as u32), (3 as i32));
            if (ret) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: SA sequencer tear down failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_sa_sequencer_enable\0".as_ptr()) as *const u8));
 };
            } else {
                {  };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 2313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9378_micbias_control(mut component: *mut snd_soc_component, mut micb_num: i32, mut req: i32, mut is_dapm: bool) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut pdata: *mut wcd9378_pdata = ((dev_get_platdata((((*(wcd9378)).dev) as *const device))) as *mut wcd9378_pdata);
    let mut mb: *mut wcd9378_micbias_setting = (((&raw mut (*(pdata)).micbias)) as *mut wcd9378_micbias_setting);
    let mut micb_usage: i32 = (0 as i32);
    let mut micb_mask: i32 = (0 as i32);
    let mut micb_usage_val: i32 = (0 as i32);
    let mut pre_off_event: i32 = (0 as i32);
    let mut post_off_event: i32 = (0 as i32);
    let mut post_on_event: i32 = (0 as i32);
    let mut post_dapm_off: i32 = (0 as i32);
    let mut post_dapm_on: i32 = (0 as i32);
    let mut pull_up_mask: i32 = (0 as i32);
    let mut pull_up_en: i32 = (0 as i32);
    let mut micb_index: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    match ((micb_num) as i128) {
        1 => '__kf_sw_1: {
            pull_up_mask = (1 as i32);
            pull_up_en = (1 as i32);
            micb_usage = (1090519192 as i32);
            micb_mask = (255 as i32);
            micb_usage_val = (((*(mb)).micb1_usage_val) as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            pull_up_mask = (2 as i32);
            pull_up_en = (2 as i32);
            micb_usage = (1094713496 as i32);
            micb_mask = (255 as i32);
            micb_usage_val = (((*(mb)).micb2_usage_val) as i32);
            pre_off_event = (1 as i32);
            post_off_event = (2 as i32);
            post_on_event = (4 as i32);
            post_dapm_on = (8 as i32);
            post_dapm_off = (6 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            micb_usage = (1098907800 as i32);
            micb_mask = (255 as i32);
            pull_up_mask = (4 as i32);
            pull_up_en = (4 as i32);
            micb_usage_val = (((*(mb)).micb3_usage_val) as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid micbias number: %d\n\0".as_ptr()) as *const u8), ((b"wcd9378_micbias_control\0".as_ptr()) as *const u8), micb_num);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    mutex_lock((((&raw mut (*(wcd9378)).micb_lock)) as *mut mutex));
    micb_index = ((micb_num).wrapping_sub((1 as i32)));
    match ((req) as i128) {
        0 => '__kf_sw_2: {
            { let __lp = ((((((&raw mut (*(wcd9378)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((((*((((&raw mut (*(wcd9378)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((1 as i32)))) && ((((*((((&raw mut (*(wcd9378)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32))))) {
                snd_soc_component_update_bits(component, (((1075316147 as i32)) as u32), ((pull_up_mask) as u32), ((pull_up_en) as u32));
                snd_soc_component_update_bits(component, ((micb_usage) as u32), ((micb_mask) as u32), ((micb_usage_val) as u32));
                if ((micb_num) == ((2 as i32))) {
                    snd_soc_component_update_bits(component, (((1086326680 as i32)) as u32), (((255 as i32)) as u32), ((micb_usage_val) as u32));
                    (*(wcd9378)).curr_micbias2 = (*(mb)).micb2_mv;
                }
            }
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            if (((*((((&raw mut (*(wcd9378)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) > ((0 as i32))) {
                { let __lp = ((((((&raw mut (*(wcd9378)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            if (((((*((((&raw mut (*(wcd9378)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32)))) && ((((*((((&raw mut (*(wcd9378)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32))))) {
                snd_soc_component_update_bits(component, ((micb_usage) as u32), ((micb_mask) as u32), (((1 as i32)) as u32));
                if ((micb_num) == ((2 as i32))) {
                    snd_soc_component_update_bits(component, (((1086326680 as i32)) as u32), (((255 as i32)) as u32), (((1 as i32)) as u32));
                    (*(wcd9378)).curr_micbias2 = (0 as u32);
                }
            }
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            { let __lp = ((((((&raw mut (*(wcd9378)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*((((&raw mut (*(wcd9378)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((1 as i32))) {
                {  };
                snd_soc_component_update_bits(component, ((micb_usage) as u32), ((micb_mask) as u32), ((micb_usage_val) as u32));
                if ((micb_num) == ((2 as i32))) {
                    snd_soc_component_update_bits(component, (((1075314724 as i32)) as u32), (((28 as i32)) as u32), (((12 as i32)) as u32));
                    snd_soc_component_update_bits(component, (((1075314724 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
                    snd_soc_component_update_bits(component, (((1086326680 as i32)) as u32), (((255 as i32)) as u32), ((micb_usage_val) as u32));
                    (*(wcd9378)).curr_micbias2 = (*(mb)).micb2_mv;
                }
                if (post_on_event) != 0 {
                    blocking_notifier_call_chain((((&raw mut (*((*(wcd9378)).mbhc)).notifier)) as *mut blocking_notifier_head), ((post_on_event) as u64), (((((&raw mut (*((*(wcd9378)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
                }
            }
            if (((((((is_dapm) as i32)) != 0) && ((post_dapm_on) != 0))) && (!((*(wcd9378)).mbhc).is_null())) {
                blocking_notifier_call_chain((((&raw mut (*((*(wcd9378)).mbhc)).notifier)) as *mut blocking_notifier_head), ((post_dapm_on) as u64), (((((&raw mut (*((*(wcd9378)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            if (((*((((&raw mut (*(wcd9378)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) > ((0 as i32))) {
                { let __lp = ((((((&raw mut (*(wcd9378)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            if (((((*((((&raw mut (*(wcd9378)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32)))) && ((((*((((&raw mut (*(wcd9378)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) > ((0 as i32))))) {
                snd_soc_component_update_bits(component, (((1075316147 as i32)) as u32), ((pull_up_mask) as u32), ((pull_up_en) as u32));
                if ((micb_num) == ((2 as i32))) {
                    (*(wcd9378)).curr_micbias2 = (*(mb)).micb2_mv;
                }
            } else {
                if (((((*((((&raw mut (*(wcd9378)).micb_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32)))) && ((((*((((&raw mut (*(wcd9378)).pullup_ref)) as *mut i32)).wrapping_offset((micb_index) as isize))) == ((0 as i32))))) {
                    if (((pre_off_event) != 0) && (!((*(wcd9378)).mbhc).is_null())) {
                        blocking_notifier_call_chain((((&raw mut (*((*(wcd9378)).mbhc)).notifier)) as *mut blocking_notifier_head), ((pre_off_event) as u64), (((((&raw mut (*((*(wcd9378)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
                    }
                    snd_soc_component_update_bits(component, ((micb_usage) as u32), ((micb_mask) as u32), (0 as u32));
                    if ((micb_num) == ((2 as i32))) {
                        snd_soc_component_update_bits(component, (((1086326680 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
                        snd_soc_component_update_bits(component, (((1075314724 as i32)) as u32), (((28 as i32)) as u32), (((12 as i32)) as u32));
                        snd_soc_component_update_bits(component, (((1075314724 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
                        (*(wcd9378)).curr_micbias2 = (0 as u32);
                    }
                    if (((post_off_event) != 0) && (!((*(wcd9378)).mbhc).is_null())) {
                        blocking_notifier_call_chain((((&raw mut (*((*(wcd9378)).mbhc)).notifier)) as *mut blocking_notifier_head), ((post_off_event) as u64), (((((&raw mut (*((*(wcd9378)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
                    }
                }
            }
            if (((((((is_dapm) as i32)) != 0) && ((post_dapm_off) != 0))) && (!((*(wcd9378)).mbhc).is_null())) {
                blocking_notifier_call_chain((((&raw mut (*((*(wcd9378)).mbhc)).notifier)) as *mut blocking_notifier_head), ((post_dapm_off) as u64), (((((&raw mut (*((*(wcd9378)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc)) as *mut core::ffi::c_void));
            }
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid req event: %d\n\0".as_ptr()) as *const u8), ((b"wcd9378_micbias_control\0".as_ptr()) as *const u8), req);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    {  };
    mutex_unlock((((&raw mut (*(wcd9378)).micb_lock)) as *mut mutex));
    return ret;
}

// source line 2496
unsafe extern "C" fn wcd9378_get_logical_addr(mut swr_dev: *mut swr_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut devnum: u8 = (0 as u8);
    let mut num_retry: i32 = (20 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            usleep_range((((4000 as i32)) as u64), (((4010 as i32)) as u64));
            ret = swr_get_logical_dev_num(swr_dev, (*(swr_dev)).addr, (((&raw mut (devnum))) as *mut u8));
        }
        if !((((ret) != 0) && (({ let __old = num_retry; let __nv = (__old).wrapping_sub(1); num_retry = __nv; __nv }) != 0))) { break '__kf_loop_1; }
    }
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(swr_dev)).dev)) as *mut device)) as *const device), ((b"%s get devnum %d for dev addr %llx failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_get_logical_addr\0".as_ptr()) as *const u8), ((devnum) as i32), (*(swr_dev)).addr);
 };
    }
    (*(swr_dev)).dev_num = devnum;
    return (0 as i32);
}

// source line 2517
unsafe extern "C" fn get_usbc_hs_status(mut component: *mut snd_soc_component, mut mbhc_cfg: *mut wcd_mbhc_config) -> bool {
    if ((*(mbhc_cfg)).enable_usbc_analog) != 0 {
        if (!((((snd_soc_component_read(component, (((1075314708 as i32)) as u32))) & ((((32 as i32)) as u32)))) != 0)) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9378_swr_dmic_register_notifier(mut component: *mut snd_soc_component, mut nblock: *mut notifier_block, mut enable: bool) -> i32 {
    let mut wcd9378_priv: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    if ((component) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd9378_swr_dmic_register_notifier\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd9378 component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd9378_swr_dmic_register_notifier\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    (*(wcd9378_priv)).notify_swr_dmic = enable;
    if enable {
        return blocking_notifier_chain_register((((&raw mut (*(wcd9378_priv)).notifier)) as *mut blocking_notifier_head), nblock);
    } else {
        return blocking_notifier_chain_unregister((((&raw mut (*(wcd9378_priv)).notifier)) as *mut blocking_notifier_head), nblock);
    }
    0 as i32
}

// source line 2550
unsafe extern "C" fn wcd9378_event_notify(mut block: *mut notifier_block, mut val: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event: u16 = ((((val) & ((((65535 as i32)) as u64)))) as u16);
    let mut ret: i32 = (0 as i32);
    let mut wcd9378: *mut wcd9378_priv = ((dev_get_drvdata(((((data) as *mut device)) as *const device))) as *mut wcd9378_priv);
    let mut component: *mut snd_soc_component = (*(wcd9378)).component;
    let mut mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    match ((((event) as i32)) as i128) {
        1 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                snd_soc_component_update_bits(component, (((1075314703 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
                set_bit((((8 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
                clear_bit((0 as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                snd_soc_component_update_bits(component, (((1075314703 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
                set_bit((((9 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
                clear_bit((((1 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                snd_soc_component_update_bits(component, (((1075314705 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
                set_bit((((10 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
                clear_bit((((2 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((1075314697 as i32)) as u32), (((192 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((1075314698 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((1075314984 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (*(wcd9378)).notify_swr_dmic {
                blocking_notifier_call_chain((((&raw mut (*(wcd9378)).notifier)) as *mut blocking_notifier_head), (0 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            ((*((*(wcd9378)).mbhc)).wcd_mbhc).deinit_in_progress = ((1 as i32)) != 0;
            mbhc = (((&raw mut (*((*(wcd9378)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc);
            (*(wcd9378)).usbc_hs_status = get_usbc_hs_status(component, (*(mbhc)).mbhc_cfg);
            wcd9378_mbhc_ssr_down((*(wcd9378)).mbhc, component);
            wcd9378_reset_low((*(wcd9378)).dev);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            wcd9378_reset((*(wcd9378)).dev);
            usleep_range((((10000 as i32)) as u64), (((10010 as i32)) as u64));
            wcd9378_get_logical_addr((*(wcd9378)).tx_swr_dev);
            wcd9378_get_logical_addr((*(wcd9378)).rx_swr_dev);
            (*((*(wcd9378)).tx_swr_dev)).g_scp1_val = (0 as u8);
            (*((*(wcd9378)).tx_swr_dev)).g_scp2_val = (0 as u8);
            (*((*(wcd9378)).rx_swr_dev)).g_scp1_val = (0 as u8);
            (*((*(wcd9378)).rx_swr_dev)).g_scp2_val = (0 as u8);
            wcd9378_init_reg(component);
            regcache_mark_dirty((*(wcd9378)).regmap);
            regcache_sync((*(wcd9378)).regmap);
            mbhc = (((&raw mut (*((*(wcd9378)).mbhc)).wcd_mbhc)) as *mut wcd_mbhc);
            ret = wcd9378_mbhc_post_ssr_init((*(wcd9378)).mbhc, component);
            if (ret) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc initialization failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_event_notify\0".as_ptr()) as *const u8));
 };
            } else {
                wcd9378_mbhc_hs_detect(component, (*(mbhc)).mbhc_cfg);
            }
            ((*((*(wcd9378)).mbhc)).wcd_mbhc).deinit_in_progress = ((0 as i32)) != 0;
            if (*(wcd9378)).notify_swr_dmic {
                blocking_notifier_call_chain((((&raw mut (*(wcd9378)).notifier)) as *mut blocking_notifier_head), (((1 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
            if (*(wcd9378)).usbc_hs_status {
                { let mut __ms: u64 = (((500 as i32)) as u64);
'__kf_loop_102: while ({ let __old = __ms; let __nv = (__old).wrapping_sub(1); __ms = __nv; __old }) != 0 {
    udelay((((1000 as i32)) as u64));
}
 };
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((1075315719 as i32)) as u32), (((6 as i32)) as u32), ((((((val) >> (((16 as i32)) as u32))) << (((1 as i32)) as u32))) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {  };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 2646
unsafe extern "C" fn wcd9378_wakeup(mut handle: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut r#priv: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut ret: i32 = (0 as i32);
    if (!(!(handle).is_null())) {
        { {
}
_printk(((b"\x013%s: NULL handle\n\0".as_ptr()) as *const u8), ((b"wcd9378_wakeup\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((handle) as *mut wcd9378_priv);
    if (!(!((*(r#priv)).tx_swr_dev).is_null())) {
        { {
}
_printk(((b"\x013%s: tx swr dev is NULL\n\0".as_ptr()) as *const u8), ((b"wcd9378_wakeup\0".as_ptr()) as *const u8)) };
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

// source line 2670
#[inline(always)]
unsafe extern "C" fn wcd9378_tx_path_get(mut wname: *const u8, mut path_num: *mut u32) -> i32 {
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
            { {
}
_printk(((b"\x013%s: Invalid widget name = %s\n\0".as_ptr()) as *const u8), ((b"wcd9378_tx_path_get\0".as_ptr()) as *const u8), widget_name) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        path_num_char = strpbrk(((path_name) as *const u8), ((b"0123\0".as_ptr()) as *const u8));
        if (!(!(path_num_char).is_null())) {
            { {
}
_printk(((b"\x013%s: tx path index not found\n\0".as_ptr()) as *const u8), ((b"wcd9378_tx_path_get\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        ret = kstrtouint(((path_num_char) as *const u8), (((10 as i32)) as u32), path_num);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: Invalid tx path = %s\n\0".as_ptr()) as *const u8), ((b"wcd9378_tx_path_get\0".as_ptr()) as *const u8), w_name) };
        }
    } // label: err
    kfree(((w_name) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2709
unsafe extern "C" fn wcd9378_tx_mode_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut ret: i32 = (0 as i32);
    let mut path: u32 = (0 as u32);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd9378 = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if (!(!(wcd9378).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = wcd9378_tx_path_get((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((&raw mut (path))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(wcd9378)).tx_mode)) as *mut u32)).wrapping_offset((path) as isize))) as i64);
    return (0 as i32);
}

// source line 2735
unsafe extern "C" fn wcd9378_tx_mode_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut mode_val: u32 = 0 as u32;
    let mut path: u32 = (0 as u32);
    let mut ret: i32 = (0 as i32);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd9378 = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if (!(!(wcd9378).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = wcd9378_tx_path_get((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((&raw mut (path))) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    mode_val = (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    {  };
    (*((((&raw mut (*(wcd9378)).tx_mode)) as *mut u32)).wrapping_offset((path) as isize)) = mode_val;
    return (0 as i32);
}

// source line 2766
unsafe extern "C" fn wcd9378_loopback_mode_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut loopback_mode: u32 = (0 as u32);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    loopback_mode = ((snd_soc_component_read(component, (((1075315843 as i32)) as u32))) & ((((7 as i32)) as u32)));
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((loopback_mode) as i64);
    return (0 as i32);
}

// source line 2783
unsafe extern "C" fn wcd9378_loopback_mode_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut loopback_mode: u32 = (0 as u32);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    loopback_mode = (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    snd_soc_component_update_bits(component, (((1075315843 as i32)) as u32), (((7 as i32)) as u32), loopback_mode);
    {  };
    return (0 as i32);
}

// source line 2805
unsafe extern "C" fn wcd9378_aux_dsm_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut aux_dsm_in: u32 = (0 as u32);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    aux_dsm_in = ((snd_soc_component_read(component, (((1075315842 as i32)) as u32))) & ((((12 as i32)) as u32)));
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((aux_dsm_in) as i64);
    return (0 as i32);
}

// source line 2822
unsafe extern "C" fn wcd9378_aux_dsm_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut aux_dsm_in: u32 = (0 as u32);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    aux_dsm_in = (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    snd_soc_component_update_bits(component, (((1075315842 as i32)) as u32), (((12 as i32)) as u32), aux_dsm_in);
    {  };
    return (0 as i32);
}

// source line 2844
unsafe extern "C" fn wcd9378_hph_dsm_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut hph_dsm_in: u32 = (0 as u32);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    hph_dsm_in = ((snd_soc_component_read(component, (((1075315842 as i32)) as u32))) & ((((3 as i32)) as u32)));
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((hph_dsm_in) as i64);
    return (0 as i32);
}

// source line 2861
unsafe extern "C" fn wcd9378_hph_dsm_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut hph_dsm_in: u32 = (0 as u32);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    hph_dsm_in = (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    snd_soc_component_update_bits(component, (((1075315842 as i32)) as u32), (((3 as i32)) as u32), hph_dsm_in);
    {  };
    return (0 as i32);
}

// source line 2883
unsafe extern "C" fn wcd9378_hph_put_gain(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut offset: u16 = (((*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u16);
    let mut temp: u32 = (0 as u32);
    temp = (((((0 as i32)).wrapping_sub(((((offset) as i32)).wrapping_mul((384 as i32)))))) as u32);
    (*(wcd9378)).hph_gain = ((((temp) & ((((65535 as i32)) as u32)))) as u16);
    {  };
    return (0 as i32);
}

// source line 2899
unsafe extern "C" fn wcd9378_hph_get_gain(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut temp: u32 = (0 as u32);
    let mut offset: u16 = (0 as u16);
    temp = (((((0 as i32)).wrapping_sub((((*(wcd9378)).hph_gain) as i32)))) as u32);
    offset = ((((temp) & ((((65535 as i32)) as u32)))) as u16);
    { let __old = offset; let __nv = { let __b: u16 = (((384 as i32)) as u16); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; offset = __nv; __nv };
    (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((offset) as u32);
    {  };
    return (0 as i32);
}

// source line 2918
unsafe extern "C" fn wcd9378_ear_pa_gain_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut ear_gain: i32 = (0 as i32);
    if ((component) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component))) {
        return ((22 as i32)).wrapping_neg();
    }
    ear_gain = ((((snd_soc_component_read(component, (((1075314699 as i32)) as u32))) & ((((124 as i32)) as u32)))) as i32);
    (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((ear_gain) >> (((2 as i32)) as u32))) as u32);
    {  };
    return (0 as i32);
}

// source line 2938
unsafe extern "C" fn wcd9378_ear_pa_gain_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut ear_gain: i32 = (0 as i32);
    if ((component) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) < ((0 as i64)))) || ((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) > ((((16 as i32)) as i64))))) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Unsupported gain val %ld\n\0".as_ptr()) as *const u8), ((b"wcd9378_ear_pa_gain_put\0".as_ptr()) as *const u8), (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ear_gain = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    ear_gain = ((ear_gain) << (((2 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1075314699 as i32)) as u32), (((124 as i32)) as u32), ((ear_gain) as u32));
    {  };
    return (0 as i32);
}

// source line 2965
unsafe extern "C" fn wcd9378_aux_pa_gain_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut aux_gain: i32 = (0 as i32);
    if ((component) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component))) {
        return ((22 as i32)).wrapping_neg();
    }
    aux_gain = ((((snd_soc_component_read(component, (((1075315140 as i32)) as u32))) & ((((15 as i32)) as u32)))) as i32);
    (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((aux_gain) as u32);
    {  };
    return (0 as i32);
}

// source line 2984
unsafe extern "C" fn wcd9378_aux_pa_gain_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut aux_gain: i32 = (0 as i32);
    if ((component) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) < ((0 as i64)))) || ((((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) > ((((8 as i32)) as i64))))) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Unsupported gain val %ld\n\0".as_ptr()) as *const u8), ((b"wcd9378_aux_pa_gain_put\0".as_ptr()) as *const u8), (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)));
 };
        return ((22 as i32)).wrapping_neg();
    }
    aux_gain = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    snd_soc_component_update_bits(component, (((1075315140 as i32)) as u32), (((15 as i32)) as u32), ((aux_gain) as u32));
    {  };
    return (0 as i32);
}

// source line 3010
unsafe extern "C" fn wcd9378_rx2_mode_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if ((*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        (*(wcd9378)).rx2_clk_mode = (((1 as i32)) as u32);
    } else {
        (*(wcd9378)).rx2_clk_mode = (0 as u32);
    }
    return (1 as i32);
}

// source line 3024
unsafe extern "C" fn wcd9378_rx_hph_mode_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(wcd9378)).hph_mode;
    return (0 as i32);
}

// source line 3035
unsafe extern "C" fn wcd9378_rx_hph_mode_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if (((*(wcd9378)).hph_mode) == ((*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) {
        return (0 as i32);
    }
    (*(wcd9378)).hph_mode = (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    return (1 as i32);
}

// source line 3055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9378_codec_get_dev_num(mut component: *mut snd_soc_component) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    if (!(!(component).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd9378 = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if (((!(!(wcd9378).is_null()))) || ((!(!((*(wcd9378)).rx_swr_dev).is_null())))) {
        { {
}
_printk(((b"\x013%s: wcd9378 component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd9378_codec_get_dev_num\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(wcd9378)).rx_swr_dev)).dev_num) as i32);
}

// source line 3072
unsafe extern "C" fn wcd9378_get_compander(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut hphr: bool = false;
    let mut mc: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    hphr = ((*(mc)).shift) != 0;
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((if (((hphr) as i32)) != 0 { (((*(wcd9378)).comp2_enable) as i32) } else { (((*(wcd9378)).comp1_enable) as i32) })) as i64);
    return (0 as i32);
}

// source line 3089
unsafe extern "C" fn wcd9378_set_compander(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    let mut hphr: bool = false;
    let mut mc: *mut soc_mixer_control = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    hphr = ((*(mc)).shift) != 0;
    if hphr {
        (*(wcd9378)).comp2_enable = (value) != 0;
    } else {
        (*(wcd9378)).comp1_enable = (value) != 0;
    }
    {  };
    return (0 as i32);
}

// source line 3112
unsafe extern "C" fn wcd9378_codec_enable_vdd_buck(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut pdata: *mut wcd9378_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_pdata);
    let mut ret: i32 = (0 as i32);
    pdata = ((dev_get_platdata((((*(wcd9378)).dev) as *const device))) as *mut wcd9378_pdata);
    if (!(!(pdata).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: pdata is NULL\n\0".as_ptr()) as *const u8), ((b"wcd9378_codec_enable_vdd_buck\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(msm_cdc_is_ondemand_supply((*(wcd9378)).dev, (*(wcd9378)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-buck\0".as_ptr()) as *mut u8)))) {
        return (0 as i32);
    }
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                {  };
                clear_bit((((3 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
                return (0 as i32);
            }
            ret = msm_cdc_enable_ondemand_supply((*(wcd9378)).dev, (*(wcd9378)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-buck\0".as_ptr()) as *mut u8));
            if ((ret) == (((22 as i32)).wrapping_neg())) {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: vdd buck is not enabled\n\0".as_ptr()) as *const u8), ((b"wcd9378_codec_enable_vdd_buck\0".as_ptr()) as *const u8));
 };
                return ret;
            }
            clear_bit((((3 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            usleep_range((((200 as i32)) as u64), (((250 as i32)) as u64));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            set_bit((((3 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 3172
unsafe extern "C" fn wcd9378_tx_get_slave_ch_type_idx(mut wname: *const u8, mut ch_idx: *mut i32) {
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
                                                { {
}
_printk(((b"\x013%s: port name: %s is not listed\n\0".as_ptr()) as *const u8), ((b"wcd9378_tx_get_slave_ch_type_idx\0".as_ptr()) as *const u8), wname) };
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
        (*(ch_idx)) = wcd9378_slave_get_slave_ch_val(((ch_type) as i32));
    } else {
        (*(ch_idx)) = ((22 as i32)).wrapping_neg();
    }
}

// source line 3207
unsafe extern "C" fn wcd9378_tx_master_ch_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut slave_ch_idx: i32 = ((22 as i32)).wrapping_neg();
    if ((component) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component))) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd9378 = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if ((wcd9378) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv))) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd9378_tx_get_slave_ch_type_idx((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((&raw mut (slave_ch_idx))) as *mut i32));
    if ((((slave_ch_idx) < ((0 as i32)))) || (((slave_ch_idx) >= ((13 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((wcd9378_slave_get_master_ch_val((((*((((&raw mut (*(wcd9378)).tx_master_ch_map)) as *mut u8)).wrapping_offset((slave_ch_idx) as isize))) as i32))) as i64);
    return (0 as i32);
}

// source line 3232
unsafe extern "C" fn wcd9378_tx_master_ch_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut slave_ch_idx: i32 = ((22 as i32)).wrapping_neg();
    let mut idx: i32 = (0 as i32);
    if ((component) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component))) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd9378 = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if ((wcd9378) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv))) {
        return ((22 as i32)).wrapping_neg();
    }
    wcd9378_tx_get_slave_ch_type_idx((((((&raw mut ((*(kcontrol)).id).name)) as *mut u8)) as *const u8), (((&raw mut (slave_ch_idx))) as *mut i32));
    if ((((slave_ch_idx) < ((0 as i32)))) || (((slave_ch_idx) >= ((13 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    {  };
    idx = (((*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i32);
    if ((((idx) < ((0 as i32)))) || (((((idx) as u64)) >= ((14 as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(wcd9378)).tx_master_ch_map)) as *mut u8)).wrapping_offset((slave_ch_idx) as isize)) = ((wcd9378_slave_get_master_ch(idx)) as u8);
    return (0 as i32);
}

// source line 3264
unsafe extern "C" fn wcd9378_bcs_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(wcd9378)).bcs_dis) as i64);
    return (0 as i32);
}

// source line 3276
unsafe extern "C" fn wcd9378_bcs_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    (*(wcd9378)).bcs_dis = ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0;
    return (0 as i32);
}

// source line 3882
unsafe extern "C" fn wcd9378_version_read(mut entry: *mut snd_info_entry, mut file_private_data: *mut core::ffi::c_void, mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: i64) -> i64 {
    let mut r#priv: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut buffer: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: i32 = (0 as i32);
    r#priv = (((*(entry)).private_data) as *mut wcd9378_priv);
    if (!(!(r#priv).is_null())) {
        { {
}
_printk(((b"\x013%s: wcd9378 priv is null\n\0".as_ptr()) as *const u8), ((b"wcd9378_version_read\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match (((*(r#priv)).version) as i128) {
        1 => '__kf_sw_1: {
            len = scnprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"WCD9378_1_0\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            len = scnprintf((((&raw mut (buffer))) as *mut u8), (32u64), ((b"VER_UNDEFINED\n\0".as_ptr()) as *const u8));
        },
    }
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, (((&raw mut (pos))) as *mut i64), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
}

// source line 3913
unsafe extern "C" fn wcd9378_ecid_read(mut entry: *mut snd_info_entry, mut file_private_data: *mut core::ffi::c_void, mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: i64) -> i64 {
    let mut r#priv: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut buffer: [u8; 36] = core::mem::zeroed::<[u8; 36]>();
    let mut len: i32 = (0 as i32);
    let mut reg_value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    r#priv = (((*(entry)).private_data) as *mut wcd9378_priv);
    if (!(!(r#priv).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd9378_ecid_read\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd9378 priv is null\n\0".as_ptr()) as *const u8), ((b"wcd9378_ecid_read\0".as_ptr()) as *const u8)) };
}
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    reg_value = (((((((&raw mut (*(r#priv)).ecid_val)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
    len = scnprintf((((&raw mut (buffer))) as *mut u8), (36u64), ((b"0x%016llx%016llx\0".as_ptr()) as *const u8), __fswab64((*(((reg_value) as *mut u64)))), __fswab64((*((((reg_value).wrapping_offset(((8 as i32)) as isize)) as *mut u64)))));
    if ((len) <= ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, (((&raw mut (pos))) as *mut i64), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
}

// source line 3953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9378_info_create_codec_entry(mut codec_root: *mut snd_info_entry, mut component: *mut snd_soc_component) -> i32 {
    let mut version_entry: *mut snd_info_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
    let mut r#priv: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut ecid_entry: *mut snd_info_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_info_entry);
    let mut card: *mut snd_soc_card = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_card);
    if (((!(!(codec_root).is_null()))) || ((!(!(component).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if !((*(r#priv)).entry).is_null() {
        {  };
        return (0 as i32);
    }
    card = (*(component)).card;
    (*(r#priv)).entry = snd_info_create_module_entry((*(codec_root)).module, ((b"wcd9378\0".as_ptr()) as *const u8), codec_root);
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
    ((*(version_entry)).c).ops = (((((&raw mut (wcd9378_info_ops))) as *mut snd_info_entry_ops)) as *const snd_info_entry_ops);
    if ((snd_info_register(version_entry)) < ((0 as i32))) {
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(r#priv)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(r#priv)).version_entry = version_entry;
    ecid_entry = snd_info_create_card_entry((*(card)).snd_card, ((b"ecid\0".as_ptr()) as *const u8), (*(r#priv)).entry);
    if (!(!(ecid_entry).is_null())) {
        {  };
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(r#priv)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(ecid_entry)).private_data = ((r#priv) as *mut core::ffi::c_void);
    (*(ecid_entry)).size = (((36 as i32)) as i64);
    (*(ecid_entry)).content = (((1 as i32)) as u16);
    ((*(ecid_entry)).c).ops = (((((&raw mut (wcd9378_ecid_ops))) as *mut snd_info_entry_ops)) as *const snd_info_entry_ops);
    if ((snd_info_register(ecid_entry)) < ((0 as i32))) {
        snd_info_free_entry(ecid_entry);
        snd_info_free_entry(version_entry);
        snd_info_free_entry((*(r#priv)).entry);
        return ((12 as i32)).wrapping_neg();
    }
    (*(r#priv)).ecid_entry = ecid_entry;
    return (0 as i32);
}

// source line 4031
unsafe extern "C" fn wcd9378_class_load(mut component: *mut snd_soc_component) {
    snd_soc_component_update_bits(component, (((1082654728 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    usleep_range((((20000 as i32)) as u64), (((20010 as i32)) as u64));
    snd_soc_component_update_bits(component, (((1082654720 as i32)) as u32), (((255 as i32)) as u32), (((255 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1086849032 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    usleep_range((((30000 as i32)) as u64), (((30010 as i32)) as u64));
    snd_soc_component_update_bits(component, (((1086324744 as i32)) as u32), (((255 as i32)) as u32), (((2 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1086849024 as i32)) as u32), (((255 as i32)) as u32), (((255 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1091043336 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    usleep_range((((5000 as i32)) as u64), (((5010 as i32)) as u64));
    snd_soc_component_update_bits(component, (((1091043328 as i32)) as u32), (((255 as i32)) as u32), (((255 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1095237640 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    usleep_range((((5000 as i32)) as u64), (((5010 as i32)) as u64));
    snd_soc_component_update_bits(component, (((1095237632 as i32)) as u32), (((255 as i32)) as u32), (((255 as i32)) as u32));
    snd_soc_component_update_bits(component, (((1099431944 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    usleep_range((((5000 as i32)) as u64), (((5010 as i32)) as u64));
    snd_soc_component_update_bits(component, (((1099431936 as i32)) as u32), (((255 as i32)) as u32), (((255 as i32)) as u32));
}

// source line 4077
unsafe extern "C" fn wcd9378_micb_value_convert(mut component: *mut snd_soc_component) {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    let mut pdata: *mut wcd9378_pdata = ((dev_get_platdata((((*(wcd9378)).dev) as *const device))) as *mut wcd9378_pdata);
    let mut mb: *mut wcd9378_micbias_setting = (((&raw mut (*(pdata)).micbias)) as *mut wcd9378_micbias_setting);
    (*(mb)).micb1_usage_val = ((wcd9378_micb_usage_value_convert(component, (*(mb)).micb1_mv, (1 as i32))) as u32);
    (*(mb)).micb2_usage_val = ((wcd9378_micb_usage_value_convert(component, (*(mb)).micb2_mv, (2 as i32))) as u32);
    (*(mb)).micb3_usage_val = ((wcd9378_micb_usage_value_convert(component, (*(mb)).micb3_mv, (3 as i32))) as u32);
    (0 as i32);
}

// source line 4098
unsafe extern "C" fn wcd9378_wcd_mode_check(mut component: *mut snd_soc_component) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if (((snd_soc_component_read(component, (((1075315917 as i32)) as u32))) & ((((1 as i32)) as u32)))) != 0 {
        if ((((((snd_soc_component_read(component, (((1075315917 as i32)) as u32))) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) == ((*(wcd9378)).wcd_mode)) {
            return (1 as i32);
        } else {
            return (0 as i32);
        }
    } else {
        if ((((snd_soc_component_read(component, (((1075315952 as i32)) as u32))) & ((((1 as i32)) as u32)))) == ((*(wcd9378)).wcd_mode)) {
            return (1 as i32);
        } else {
            return (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 4123
unsafe extern "C" fn wcd9378_soc_codec_probe(mut component: *mut snd_soc_component) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut dapm: *mut snd_soc_dapm_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_context);
    let mut ret: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    '__lbl_exit: {
        wcd9378 = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
        dapm = snd_soc_component_to_dapm(component);
        ret = ((22 as i32)).wrapping_neg();
        wcd9378 = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
        if (!(!(wcd9378).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        (*(wcd9378)).component = component;
        snd_soc_component_init_regmap(component, (*(wcd9378)).regmap);
        devm_regmap_qti_debugfs_register((((&raw mut (*((*(wcd9378)).tx_swr_dev)).dev)) as *mut device), (*(wcd9378)).regmap);
        ret = wcd9378_wcd_mode_check(component);
        if (!((ret) != 0)) {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"wcd mode check failed\n\0".as_ptr()) as *const u8));
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
                ret = regmap_read((*(wcd9378)).regmap, (((((1075315889 as i32)).wrapping_add(i))) as u32), (((&raw mut (val))) as *mut u32));
                if ((ret) == ((0 as i32))) {
                    (*((((&raw mut (*(wcd9378)).ecid_val)) as *mut u8)).wrapping_offset((i) as isize)) = ((val) as u8);
                }
            }
        }
        ret = wcd9378_mbhc_init((((&raw mut (*(wcd9378)).mbhc)) as *mut *mut wcd9378_mbhc), component);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: mbhc initialization failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_soc_codec_probe\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC1\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC2\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC3\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"AMIC4\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"VA AMIC1\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"VA AMIC2\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"VA AMIC3\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"VA AMIC4\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"IN1_HPHL\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"IN2_HPHR\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"IN3_AUX\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"ADC1_OUTPUT\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"ADC2_OUTPUT\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"ADC3_OUTPUT\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"EAR\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"AUX\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"HPHL\0".as_ptr()) as *const u8));
        snd_soc_dapm_ignore_suspend(dapm, ((b"HPHR\0".as_ptr()) as *const u8));
        snd_soc_dapm_sync(dapm);
        wcd_cls_h_init((((&raw mut (*(wcd9378)).clsh_info)) as *mut wcd_clsh_cdc_info));
        wcd9378_init_reg(component);
        wcd9378_micb_value_convert(component);
        (*(wcd9378)).version = (((1 as i32)) as u32);
        ((*(wcd9378)).nblock).notifier_call = Some(wcd9378_event_notify);
        if ((*(wcd9378)).register_notifier).is_some() {
            ret = (((*(wcd9378)).register_notifier).unwrap_unchecked())((*(wcd9378)).handle, (((&raw mut (*(wcd9378)).nblock)) as *mut notifier_block), ((1 as i32)) != 0);
            if (ret) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Failed to register notifier %d\n\0".as_ptr()) as *const u8), ((b"wcd9378_soc_codec_probe\0".as_ptr()) as *const u8), ret);
 };
                return ret;
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 4206
unsafe extern "C" fn wcd9378_soc_codec_remove(mut component: *mut snd_soc_component) {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if (!(!(wcd9378).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: wcd9378 is already NULL\n\0".as_ptr()) as *const u8), ((b"wcd9378_soc_codec_remove\0".as_ptr()) as *const u8));
 };
        return;
    }
    if ((*(wcd9378)).register_notifier).is_some() {
        (((*(wcd9378)).register_notifier).unwrap_unchecked())((*(wcd9378)).handle, (((&raw mut (*(wcd9378)).nblock)) as *mut notifier_block), ((0 as i32)) != 0);
    }
}

// source line 4221
unsafe extern "C" fn wcd9378_soc_codec_suspend(mut component: *mut snd_soc_component) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if (!(!(wcd9378).is_null())) {
        return (0 as i32);
    }
    (*(wcd9378)).dapm_bias_off = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 4231
unsafe extern "C" fn wcd9378_soc_codec_resume(mut component: *mut snd_soc_component) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = ((snd_soc_component_get_drvdata(component)) as *mut wcd9378_priv);
    if (!(!(wcd9378).is_null())) {
        return (0 as i32);
    }
    (*(wcd9378)).dapm_bias_off = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 4255
unsafe extern "C" fn wcd9378_reset(mut dev: *mut device) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut rc: i32 = (0 as i32);
    let mut value: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    wcd9378 = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd9378_priv);
    if (!(!(wcd9378).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(wcd9378)).rst_np).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: reset gpio device node not specified\n\0".as_ptr()) as *const u8), ((b"wcd9378_reset\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    value = msm_cdc_pinctrl_get_state((*(wcd9378)).rst_np);
    if ((value) > ((0 as i32))) {
        return (0 as i32);
    }
    rc = msm_cdc_pinctrl_select_sleep_state((*(wcd9378)).rst_np);
    if (rc) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: wcd sleep state request fail!\n\0".as_ptr()) as *const u8), ((b"wcd9378_reset\0".as_ptr()) as *const u8));
 };
        return ((517 as i32)).wrapping_neg();
    }
    usleep_range((((80 as i32)) as u64), (((85 as i32)) as u64));
    rc = msm_cdc_pinctrl_select_active_state((*(wcd9378)).rst_np);
    if (rc) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: wcd active state request fail!\n\0".as_ptr()) as *const u8), ((b"wcd9378_reset\0".as_ptr()) as *const u8));
 };
        return ((517 as i32)).wrapping_neg();
    }
    usleep_range((((80 as i32)) as u64), (((85 as i32)) as u64));
    return rc;
}

// source line 4299
unsafe extern "C" fn wcd9378_read_of_property_u32(mut dev: *mut device, mut name: *const u8, mut val: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), name, val);
    if (rc) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: Looking up %s property in node %s failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_read_of_property_u32\0".as_ptr()) as *const u8), name, (*((*(dev)).of_node)).full_name);
 };
    }
    return rc;
}

// source line 4312
unsafe extern "C" fn wcd9378_dt_parse_micbias_info(mut dev: *mut device, mut mb: *mut wcd9378_micbias_setting) {
    let mut prop_val: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,cdc-micbias1-mv\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        rc = wcd9378_read_of_property_u32(dev, ((b"qcom,cdc-micbias1-mv\0".as_ptr()) as *const u8), (((&raw mut (prop_val))) as *mut u32));
        if (!((rc) != 0)) {
            (*(mb)).micb1_mv = prop_val;
        }
    } else {
        { {
}
_dev_info(((dev) as *const device), ((b"%s: Micbias1 DT property not found\n\0".as_ptr()) as *const u8), ((b"wcd9378_dt_parse_micbias_info\0".as_ptr()) as *const u8));
 };
    }
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,cdc-micbias2-mv\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        rc = wcd9378_read_of_property_u32(dev, ((b"qcom,cdc-micbias2-mv\0".as_ptr()) as *const u8), (((&raw mut (prop_val))) as *mut u32));
        if (!((rc) != 0)) {
            (*(mb)).micb2_mv = prop_val;
        }
    } else {
        { {
}
_dev_info(((dev) as *const device), ((b"%s: Micbias2 DT property not found\n\0".as_ptr()) as *const u8), ((b"wcd9378_dt_parse_micbias_info\0".as_ptr()) as *const u8));
 };
    }
    if !(of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,cdc-micbias3-mv\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        rc = wcd9378_read_of_property_u32(dev, ((b"qcom,cdc-micbias3-mv\0".as_ptr()) as *const u8), (((&raw mut (prop_val))) as *mut u32));
        if (!((rc) != 0)) {
            (*(mb)).micb3_mv = prop_val;
        }
    } else {
        { {
}
_dev_info(((dev) as *const device), ((b"%s: Micbias3 DT property not found\n\0".as_ptr()) as *const u8), ((b"wcd9378_dt_parse_micbias_info\0".as_ptr()) as *const u8));
 };
    }
}

// source line 4358
unsafe extern "C" fn wcd9378_reset_low(mut dev: *mut device) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut rc: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    wcd9378 = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd9378_priv);
    if (!(!(wcd9378).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(wcd9378)).rst_np).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: reset gpio device node not specified\n\0".as_ptr()) as *const u8), ((b"wcd9378_reset_low\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_cdc_pinctrl_select_sleep_state((*(wcd9378)).rst_np);
    if (rc) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: wcd sleep state request fail!\n\0".as_ptr()) as *const u8), ((b"wcd9378_reset_low\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    usleep_range((((20 as i32)) as u64), (((30 as i32)) as u64));
    return rc;
}

// source line 4388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd9378_populate_dt_data(mut dev: *mut device) -> *mut wcd9378_pdata {
    let mut pdata: *mut wcd9378_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_pdata);
    pdata = ((devm_kzalloc(dev, (80u64), (3264 as u32))) as *mut wcd9378_pdata);
    if (!(!(pdata).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_pdata);
    }
    (*(pdata)).rst_np = of_parse_phandle((((*(dev)).of_node) as *const device_node), ((b"qcom,wcd-rst-gpio-node\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!((*(pdata)).rst_np).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: Looking up %s property in node %s failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_populate_dt_data\0".as_ptr()) as *const u8), ((b"qcom,wcd-rst-gpio-node\0".as_ptr()) as *mut u8), (*((*(dev)).of_node)).full_name);
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_pdata);
    }
    msm_cdc_get_power_supplies(dev, (((&raw mut (*(pdata)).regulator)) as *mut *mut cdc_regulator), (((&raw mut (*(pdata)).num_supplies)) as *mut i32));
    if (((!(!((*(pdata)).regulator).is_null()))) || ((((*(pdata)).num_supplies) <= ((0 as i32))))) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: no power supplies defined for codec\n\0".as_ptr()) as *const u8), ((b"wcd9378_populate_dt_data\0".as_ptr()) as *const u8));
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_pdata);
    }
    (*(pdata)).rx_slave = of_parse_phandle((((*(dev)).of_node) as *const device_node), ((b"qcom,rx-slave\0".as_ptr()) as *const u8), (0 as i32));
    (*(pdata)).tx_slave = of_parse_phandle((((*(dev)).of_node) as *const device_node), ((b"qcom,tx-slave\0".as_ptr()) as *const u8), (0 as i32));
    wcd9378_dt_parse_micbias_info(dev, (((&raw mut (*(pdata)).micbias)) as *mut wcd9378_micbias_setting));
    return pdata;
}

// source line 4448
unsafe extern "C" fn wcd9378_wd_handle_irq(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd9378_wd_handle_irq\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Watchdog interrupt for irq =%d triggered\n\0".as_ptr()) as *const u8), ((b"wcd9378_wd_handle_irq\0".as_ptr()) as *const u8), irq) };
}
 };
    return (((1 as i32)) as u32);
}

// source line 4455
unsafe extern "C" fn wcd9378_bind(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pdata: *mut wcd9378_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_pdata);
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    '__lbl_err: {
        '__lbl_err_irq: {
            ret = (0 as i32);
            pdata = ((dev_get_platdata(((dev) as *const device))) as *mut wcd9378_pdata);
            wcd9378 = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd9378_priv);
            usleep_range((((5000 as i32)) as u64), (((5010 as i32)) as u64));
            ret = component_bind_all(dev, ((wcd9378) as *mut core::ffi::c_void));
            if (ret) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: Slave bind failed, ret = %d\n\0".as_ptr()) as *const u8), ((b"wcd9378_bind\0".as_ptr()) as *const u8), ret);
 };
                return ret;
            }
            (*(wcd9378)).rx_swr_dev = get_matching_swr_slave_device((*(pdata)).rx_slave);
            if (!(!((*(wcd9378)).rx_swr_dev).is_null())) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: Could not find RX swr slave device\n\0".as_ptr()) as *const u8), ((b"wcd9378_bind\0".as_ptr()) as *const u8));
 };
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            (*((*(wcd9378)).rx_swr_dev)).paging_support = ((1 as i32)) != 0;
            (*(wcd9378)).tx_swr_dev = get_matching_swr_slave_device((*(pdata)).tx_slave);
            if (!(!((*(wcd9378)).tx_swr_dev).is_null())) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: Could not find TX swr slave device\n\0".as_ptr()) as *const u8), ((b"wcd9378_bind\0".as_ptr()) as *const u8));
 };
                ret = ((19 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            (*((*(wcd9378)).tx_swr_dev)).paging_support = ((1 as i32)) != 0;
            swr_init_port_params((*(wcd9378)).tx_swr_dev, (((4 as i32)) as u32), (((&raw mut (*(wcd9378)).swr_tx_port_params)) as *mut swr_dev_frame_config));
            (*(wcd9378)).regmap = __devm_regmap_init_swr((*(wcd9378)).tx_swr_dev, (((((&raw mut (wcd9378_regmap_config))) as *mut regmap_config)) as *const regmap_config), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
            if (!(!((*(wcd9378)).regmap).is_null())) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: Regmap init failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_bind\0".as_ptr()) as *const u8));
 };
                break '__lbl_err;
            }
            regmap_write((*(wcd9378)).regmap, (((244 as i32)) as u32), (((255 as i32)) as u32));
            regmap_write((*(wcd9378)).regmap, (((248 as i32)) as u32), (((11 as i32)) as u32));
            regmap_write((*(wcd9378)).regmap, (((252 as i32)) as u32), (((255 as i32)) as u32));
            (wcd9378_regmap_irq_chip).irq_drv_data = ((wcd9378) as *mut core::ffi::c_void);
            ((*(wcd9378)).irq_info).wcd_regmap_irq_chip = (((&raw mut (wcd9378_regmap_irq_chip))) as *mut regmap_irq_chip);
            ((*(wcd9378)).irq_info).codec_name = ((b"WCD9378\0".as_ptr()) as *mut u8);
            ((*(wcd9378)).irq_info).regmap = (*(wcd9378)).regmap;
            ((*(wcd9378)).irq_info).dev = dev;
            ret = wcd_irq_init((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (((&raw mut (*(wcd9378)).virq)) as *mut *mut irq_domain));
            if (ret) != 0 {
                { {
}
_dev_err((((*(wcd9378)).dev) as *const device), ((b"%s: IRQ init failed: %d\n\0".as_ptr()) as *const u8), ((b"wcd9378_bind\0".as_ptr()) as *const u8), ret);
 };
                break '__lbl_err;
            }
            { {
}
_dev_err((((*(wcd9378)).dev) as *const device), ((b"%s: wcd irq init done\n\0".as_ptr()) as *const u8), ((b"wcd9378_bind\0".as_ptr()) as *const u8));
 };
            (*((*(wcd9378)).tx_swr_dev)).slave_irq = (*(wcd9378)).virq;
            wcd_request_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (14 as i32), ((b"HPHR PDM WD INT\0".as_ptr()) as *const u8), Some(wcd9378_wd_handle_irq), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            wcd_request_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (13 as i32), ((b"HPHL PDM WD INT\0".as_ptr()) as *const u8), Some(wcd9378_wd_handle_irq), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            wcd_request_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (15 as i32), ((b"AUX PDM WD INT\0".as_ptr()) as *const u8), Some(wcd9378_wd_handle_irq), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            wcd_disable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (14 as i32));
            wcd_disable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (13 as i32));
            wcd_disable_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (15 as i32));
            ret = snd_soc_register_component(dev, (((&raw const (soc_codec_dev_wcd9378))) as *const snd_soc_component_driver), (((&raw mut (wcd9378_dai))) as *mut snd_soc_dai_driver), (((1 as u64)) as i32));
            if (ret) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: Codec registration failed\n\0".as_ptr()) as *const u8), ((b"wcd9378_bind\0".as_ptr()) as *const u8));
 };
                break '__lbl_err_irq;
            }
            return ret;
        } // label: err_irq
        wcd_irq_exit((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (*(wcd9378)).virq);
    } // label: err
    component_unbind_all(dev, ((wcd9378) as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 4552
unsafe extern "C" fn wcd9378_unbind(mut dev: *mut device) {
    let mut wcd9378: *mut wcd9378_priv = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd9378_priv);
    wcd_free_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (14 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (13 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_free_irq((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (15 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wcd_irq_exit((((&raw mut (*(wcd9378)).irq_info)) as *mut wcd_irq_info), (*(wcd9378)).virq);
    snd_soc_unregister_component_by_driver(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_soc_component_driver));
    component_unbind_all(dev, ((wcd9378) as *mut core::ffi::c_void));
}

// source line 4574
unsafe extern "C" fn wcd9378_compare_of(mut dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    return (((((*(dev)).of_node) == (((data) as *mut device_node)))) as i32);
}

// source line 4579
unsafe extern "C" fn wcd9378_release_of(mut dev: *mut device, mut data: *mut core::ffi::c_void) {
    of_node_put(((data) as *mut device_node));
}

// source line 4584
unsafe extern "C" fn wcd9378_add_slave_components(mut dev: *mut device, mut matchptr: *mut *mut component_match) -> i32 {
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rx_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut tx_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    np = (*(dev)).of_node;
    rx_node = of_parse_phandle(((np) as *const device_node), ((b"qcom,rx-slave\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(rx_node).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: Rx-slave node not defined\n\0".as_ptr()) as *const u8), ((b"wcd9378_add_slave_components\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    of_node_get(rx_node);
    component_match_add_release(dev, matchptr, Some(wcd9378_release_of), Some(wcd9378_compare_of), ((rx_node) as *mut core::ffi::c_void));
    tx_node = of_parse_phandle(((np) as *const device_node), ((b"qcom,tx-slave\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(tx_node).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: Tx-slave node not defined\n\0".as_ptr()) as *const u8), ((b"wcd9378_add_slave_components\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    of_node_get(tx_node);
    component_match_add_release(dev, matchptr, Some(wcd9378_release_of), Some(wcd9378_compare_of), ((tx_node) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 4615
unsafe extern "C" fn wcd9378_probe(mut pdev: *mut platform_device) -> i32 {
    let mut r#match: *mut component_match = (core::ptr::null_mut::<core::ffi::c_void>() as *mut component_match);
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut pdata: *mut wcd9378_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_pdata);
    let mut plat_data: *mut wcd_ctrl_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_ctrl_platform_data);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ret: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        '__lbl_err_lock_init: {
            r#match = (core::ptr::null_mut::<core::ffi::c_void>() as *mut component_match);
            wcd9378 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
            pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_pdata);
            plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_ctrl_platform_data);
            dev = (((&raw mut (*(pdev)).dev)) as *mut device);
            wcd9378 = ((devm_kzalloc(dev, (3304u64), (3264 as u32))) as *mut wcd9378_priv);
            if (!(!(wcd9378).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            dev_set_drvdata(dev, ((wcd9378) as *mut core::ffi::c_void));
            (*(wcd9378)).dev = dev;
            pdata = wcd9378_populate_dt_data(dev);
            if (!(!(pdata).is_null())) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: Fail to obtain platform data\n\0".as_ptr()) as *const u8), ((b"wcd9378_probe\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            (*(dev)).platform_data = ((pdata) as *mut core::ffi::c_void);
            (*(wcd9378)).rst_np = (*(pdata)).rst_np;
            ret = msm_cdc_init_supplies(dev, (((&raw mut (*(wcd9378)).supplies)) as *mut *mut regulator_bulk_data), (*(pdata)).regulator, (*(pdata)).num_supplies);
            if (!(!((*(wcd9378)).supplies).is_null())) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: Cannot init wcd supplies\n\0".as_ptr()) as *const u8), ((b"wcd9378_probe\0".as_ptr()) as *const u8));
 };
                return ret;
            }
            plat_data = ((dev_get_platdata((((*(dev)).parent) as *const device))) as *mut wcd_ctrl_platform_data);
            if (!(!(plat_data).is_null())) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: platform data from parent is NULL\n\0".as_ptr()) as *const u8), ((b"wcd9378_probe\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            (*(wcd9378)).handle = (*(plat_data)).handle;
            if (!(!((*(wcd9378)).handle).is_null())) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: handle is NULL\n\0".as_ptr()) as *const u8), ((b"wcd9378_probe\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            (*(wcd9378)).update_wcd_event = (*(plat_data)).update_wcd_event;
            if (!(((*(wcd9378)).update_wcd_event).is_some())) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: update_wcd_event api is null!\n\0".as_ptr()) as *const u8), ((b"wcd9378_probe\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            (*(wcd9378)).register_notifier = (*(plat_data)).register_notifier;
            if (!(((*(wcd9378)).register_notifier).is_some())) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: register_notifier api is null!\n\0".as_ptr()) as *const u8), ((b"wcd9378_probe\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            ret = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,wcd-mode\0".as_ptr()) as *const u8), (((&raw mut (*(wcd9378)).wcd_mode)) as *mut u32));
            if (ret) != 0 {
                {  };
                (*(wcd9378)).wcd_mode = (((1 as i32)) as u32);
            }
            ret = msm_cdc_enable_static_supplies((((&raw mut (*(pdev)).dev)) as *mut device), (*(wcd9378)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies);
            if (ret) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: wcd static supply enable failed!\n\0".as_ptr()) as *const u8), ((b"wcd9378_probe\0".as_ptr()) as *const u8));
 };
                return ret;
            }
            ret = wcd9378_parse_port_mapping(dev, ((b"qcom,rx_swr_ch_map\0".as_ptr()) as *mut u8), (((1 as i32)) as u8));
            { let __old = ret; let __nv = (__old | (wcd9378_parse_port_mapping(dev, ((b"qcom,tx_swr_ch_map\0".as_ptr()) as *mut u8), (0 as u8)))); ret = __nv; __nv };
            if (ret) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"Failed to read port mapping\n\0".as_ptr()) as *const u8));
 };
                break '__lbl_err;
            }
            ret = wcd9378_parse_port_params(dev, ((b"qcom,swr-tx-port-params\0".as_ptr()) as *mut u8), (0 as u8));
            if (ret) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"Failed to read port params\n\0".as_ptr()) as *const u8));
 };
                break '__lbl_err;
            }
            {
                __mutex_init((((&raw mut (*(wcd9378)).wakeup_lock)) as *mut mutex), ((b"&wcd9378->wakeup_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            {
                __mutex_init((((&raw mut (*(wcd9378)).micb_lock)) as *mut mutex), ((b"&wcd9378->micb_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
            }
            {
                __mutex_init((((&raw mut (*(wcd9378)).sys_usage_lock)) as *mut mutex), ((b"&wcd9378->sys_usage_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
            }
            ret = wcd9378_add_slave_components(dev, (((&raw mut (r#match))) as *mut *mut component_match));
            if (ret) != 0 {
                break '__lbl_err_lock_init;
            }
            ret = wcd9378_reset(dev);
            if ((ret) == (((517 as i32)).wrapping_neg())) {
                { {
}
_dev_err(((dev) as *const device), ((b"%s: wcd reset failed!\n\0".as_ptr()) as *const u8), ((b"wcd9378_probe\0".as_ptr()) as *const u8));
 };
                break '__lbl_err_lock_init;
            }
            (*(wcd9378)).wakeup = Some(wcd9378_wakeup);
            return component_master_add_with_match(dev, (((&raw const (wcd9378_comp_ops))) as *const component_master_ops), r#match);
        } // label: err_lock_init
        mutex_destroy((((&raw mut (*(wcd9378)).micb_lock)) as *mut mutex));
        mutex_destroy((((&raw mut (*(wcd9378)).wakeup_lock)) as *mut mutex));
        mutex_destroy((((&raw mut (*(wcd9378)).sys_usage_lock)) as *mut mutex));
    } // label: err
    return ret;
    0 as i32
}

// source line 4732
unsafe extern "C" fn wcd9378_remove(mut pdev: *mut platform_device) {
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    wcd9378 = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut wcd9378_priv);
    component_master_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (wcd9378_comp_ops))) as *const component_master_ops));
    mutex_destroy((((&raw mut (*(wcd9378)).micb_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(wcd9378)).wakeup_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(wcd9378)).sys_usage_lock)) as *mut mutex));
    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 4746
unsafe extern "C" fn wcd9378_suspend(mut dev: *mut device) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut ret: i32 = (0 as i32);
    let mut pdata: *mut wcd9378_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_pdata);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    wcd9378 = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd9378_priv);
    if (!(!(wcd9378).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    pdata = ((dev_get_platdata((((*(wcd9378)).dev) as *const device))) as *mut wcd9378_pdata);
    if (!(!(pdata).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: pdata is NULL\n\0".as_ptr()) as *const u8), ((b"wcd9378_suspend\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ret = msm_cdc_disable_ondemand_supply((*(wcd9378)).dev, (*(wcd9378)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((b"cdc-vdd-buck\0".as_ptr()) as *mut u8));
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: vdd buck is not disabled\n\0".as_ptr()) as *const u8), ((b"wcd9378_suspend\0".as_ptr()) as *const u8));
 };
            return (0 as i32);
        }
        clear_bit((((3 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
    }
    if ((((((*(wcd9378)).dapm_bias_off) as i32)) != 0) || (((!((*(wcd9378)).component).is_null()) && (((snd_soc_dapm_get_bias_level(snd_soc_component_to_dapm((*(wcd9378)).component))) == ((0 as u32))))))) {
        msm_cdc_set_supplies_lpm_mode((*(wcd9378)).dev, (*(wcd9378)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((1 as i32)) != 0);
        set_bit((((7 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
    }
    return (0 as i32);
}

// source line 4793
unsafe extern "C" fn wcd9378_resume(mut dev: *mut device) -> i32 {
    let mut wcd9378: *mut wcd9378_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_priv);
    let mut pdata: *mut wcd9378_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd9378_pdata);
    if (!(!(dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    wcd9378 = ((dev_get_drvdata(((dev) as *const device))) as *mut wcd9378_priv);
    if (!(!(wcd9378).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    pdata = ((dev_get_platdata((((*(wcd9378)).dev) as *const device))) as *mut wcd9378_pdata);
    if (!(!(pdata).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"%s: pdata is NULL\n\0".as_ptr()) as *const u8), ((b"wcd9378_resume\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        msm_cdc_set_supplies_lpm_mode((*(wcd9378)).dev, (*(wcd9378)).supplies, (*(pdata)).regulator, (*(pdata)).num_supplies, ((0 as i32)) != 0);
        clear_bit((((7 as i32)) as i64), (((((&raw mut (*(wcd9378)).status_mask)) as *mut u64)) as *mut u64));
    }
    return (0 as i32);
}

// source line 96
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn wcd9378_codec_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (wcd9378_codec_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"wcd9378_dlkm\0".as_ptr()) as *const u8));
}

// source line 104
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn wcd9378_codec_driver_exit() {
    platform_driver_unregister((((&raw mut (wcd9378_codec_driver))) as *mut platform_driver));
}

