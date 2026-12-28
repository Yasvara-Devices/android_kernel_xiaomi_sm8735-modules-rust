// ===========================================================================
// LAYER 1: Module Core Logic — wcd938x_mbhc
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcd938x/wcd938x-mbhc.c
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
    pub static mut wcd_mbhc_registers: [wcd_mbhc_register; 49] = unsafe { { let mut __init: [wcd_mbhc_register; 49] = core::mem::zeroed();
__init[0].id = ((b"WCD_MBHC_L_DET_EN\0".as_ptr()) as *const u8);
__init[0].reg = (12308 as i32);
__init[0].mask = (((128 as i32)) as u8);
__init[0].offset = (((7 as i32)) as u8);
__init[0].invert = (0 as u8);
__init[1].id = ((b"WCD_MBHC_GND_DET_EN\0".as_ptr()) as *const u8);
__init[1].reg = (12308 as i32);
__init[1].mask = (((64 as i32)) as u8);
__init[1].offset = (((6 as i32)) as u8);
__init[1].invert = (0 as u8);
__init[2].id = ((b"WCD_MBHC_MECH_DETECTION_TYPE\0".as_ptr()) as *const u8);
__init[2].reg = (12308 as i32);
__init[2].mask = (((32 as i32)) as u8);
__init[2].offset = (((5 as i32)) as u8);
__init[2].invert = (0 as u8);
__init[3].id = ((b"WCD_MBHC_MIC_CLAMP_CTL\0".as_ptr()) as *const u8);
__init[3].reg = (12578 as i32);
__init[3].mask = (((48 as i32)) as u8);
__init[3].offset = (((4 as i32)) as u8);
__init[3].invert = (0 as u8);
__init[4].id = ((b"WCD_MBHC_ELECT_DETECTION_TYPE\0".as_ptr()) as *const u8);
__init[4].reg = (12309 as i32);
__init[4].mask = (((8 as i32)) as u8);
__init[4].offset = (((3 as i32)) as u8);
__init[4].invert = (0 as u8);
__init[5].id = ((b"WCD_MBHC_HS_L_DET_PULL_UP_CTRL\0".as_ptr()) as *const u8);
__init[5].reg = (12721 as i32);
__init[5].mask = (((31 as i32)) as u8);
__init[5].offset = (0 as u8);
__init[5].invert = (0 as u8);
__init[6].id = ((b"WCD_MBHC_HS_L_DET_PULL_UP_COMP_CTRL\0".as_ptr()) as *const u8);
__init[6].reg = (12308 as i32);
__init[6].mask = (((4 as i32)) as u8);
__init[6].offset = (((2 as i32)) as u8);
__init[6].invert = (0 as u8);
__init[7].id = ((b"WCD_MBHC_HPHL_PLUG_TYPE\0".as_ptr()) as *const u8);
__init[7].reg = (12308 as i32);
__init[7].mask = (((16 as i32)) as u8);
__init[7].offset = (((4 as i32)) as u8);
__init[7].invert = (0 as u8);
__init[8].id = ((b"WCD_MBHC_GND_PLUG_TYPE\0".as_ptr()) as *const u8);
__init[8].reg = (12308 as i32);
__init[8].mask = (((8 as i32)) as u8);
__init[8].offset = (((3 as i32)) as u8);
__init[8].invert = (0 as u8);
__init[9].id = ((b"WCD_MBHC_SW_HPH_LP_100K_TO_GND\0".as_ptr()) as *const u8);
__init[9].reg = (12308 as i32);
__init[9].mask = (((1 as i32)) as u8);
__init[9].offset = (0 as u8);
__init[9].invert = (0 as u8);
__init[10].id = ((b"WCD_MBHC_ELECT_SCHMT_ISRC\0".as_ptr()) as *const u8);
__init[10].reg = (12309 as i32);
__init[10].mask = (((6 as i32)) as u8);
__init[10].offset = (((1 as i32)) as u8);
__init[10].invert = (0 as u8);
__init[11].id = ((b"WCD_MBHC_FSM_EN\0".as_ptr()) as *const u8);
__init[11].reg = (12309 as i32);
__init[11].mask = (((128 as i32)) as u8);
__init[11].offset = (((7 as i32)) as u8);
__init[11].invert = (0 as u8);
__init[12].id = ((b"WCD_MBHC_INSREM_DBNC\0".as_ptr()) as *const u8);
__init[12].reg = (12578 as i32);
__init[12].mask = (((15 as i32)) as u8);
__init[12].offset = (0 as u8);
__init[12].invert = (0 as u8);
__init[13].id = ((b"WCD_MBHC_BTN_DBNC\0".as_ptr()) as *const u8);
__init[13].reg = (12576 as i32);
__init[13].mask = (((3 as i32)) as u8);
__init[13].offset = (0 as u8);
__init[13].invert = (0 as u8);
__init[14].id = ((b"WCD_MBHC_HS_VREF\0".as_ptr()) as *const u8);
__init[14].reg = (12577 as i32);
__init[14].mask = (((3 as i32)) as u8);
__init[14].offset = (0 as u8);
__init[14].invert = (0 as u8);
__init[15].id = ((b"WCD_MBHC_HS_COMP_RESULT\0".as_ptr()) as *const u8);
__init[15].reg = (12313 as i32);
__init[15].mask = (((8 as i32)) as u8);
__init[15].offset = (((3 as i32)) as u8);
__init[15].invert = (0 as u8);
__init[16].id = ((b"WCD_MBHC_IN2P_CLAMP_STATE\0".as_ptr()) as *const u8);
__init[16].reg = (12313 as i32);
__init[16].mask = (((16 as i32)) as u8);
__init[16].offset = (((4 as i32)) as u8);
__init[16].invert = (0 as u8);
__init[17].id = ((b"WCD_MBHC_MIC_SCHMT_RESULT\0".as_ptr()) as *const u8);
__init[17].reg = (12313 as i32);
__init[17].mask = (((32 as i32)) as u8);
__init[17].offset = (((5 as i32)) as u8);
__init[17].invert = (0 as u8);
__init[18].id = ((b"WCD_MBHC_HPHL_SCHMT_RESULT\0".as_ptr()) as *const u8);
__init[18].reg = (12313 as i32);
__init[18].mask = (((128 as i32)) as u8);
__init[18].offset = (((7 as i32)) as u8);
__init[18].invert = (0 as u8);
__init[19].id = ((b"WCD_MBHC_HPHR_SCHMT_RESULT\0".as_ptr()) as *const u8);
__init[19].reg = (12313 as i32);
__init[19].mask = (((64 as i32)) as u8);
__init[19].offset = (((6 as i32)) as u8);
__init[19].invert = (0 as u8);
__init[20].id = ((b"WCD_MBHC_OCP_FSM_EN\0".as_ptr()) as *const u8);
__init[20].reg = (12494 as i32);
__init[20].mask = (((16 as i32)) as u8);
__init[20].offset = (((4 as i32)) as u8);
__init[20].invert = (0 as u8);
__init[21].id = ((b"WCD_MBHC_BTN_RESULT\0".as_ptr()) as *const u8);
__init[21].reg = (12313 as i32);
__init[21].mask = (((7 as i32)) as u8);
__init[21].offset = (0 as u8);
__init[21].invert = (0 as u8);
__init[22].id = ((b"WCD_MBHC_BTN_ISRC_CTL\0".as_ptr()) as *const u8);
__init[22].reg = (12309 as i32);
__init[22].mask = (((112 as i32)) as u8);
__init[22].offset = (((4 as i32)) as u8);
__init[22].invert = (0 as u8);
__init[23].id = ((b"WCD_MBHC_ELECT_RESULT\0".as_ptr()) as *const u8);
__init[23].reg = (12313 as i32);
__init[23].mask = (((255 as i32)) as u8);
__init[23].offset = (0 as u8);
__init[23].invert = (0 as u8);
__init[24].id = ((b"WCD_MBHC_MICB_CTRL\0".as_ptr()) as *const u8);
__init[24].reg = (12323 as i32);
__init[24].mask = (((192 as i32)) as u8);
__init[24].offset = (((6 as i32)) as u8);
__init[24].invert = (0 as u8);
__init[25].id = ((b"WCD_MBHC_HPH_CNP_WG_TIME\0".as_ptr()) as *const u8);
__init[25].reg = (12493 as i32);
__init[25].mask = (((255 as i32)) as u8);
__init[25].offset = (0 as u8);
__init[25].invert = (0 as u8);
__init[26].id = ((b"WCD_MBHC_HPHR_PA_EN\0".as_ptr()) as *const u8);
__init[26].reg = (12297 as i32);
__init[26].mask = (((64 as i32)) as u8);
__init[26].offset = (((6 as i32)) as u8);
__init[26].invert = (0 as u8);
__init[27].id = ((b"WCD_MBHC_HPHL_PA_EN\0".as_ptr()) as *const u8);
__init[27].reg = (12297 as i32);
__init[27].mask = (((128 as i32)) as u8);
__init[27].offset = (((7 as i32)) as u8);
__init[27].invert = (0 as u8);
__init[28].id = ((b"WCD_MBHC_HPH_PA_EN\0".as_ptr()) as *const u8);
__init[28].reg = (12297 as i32);
__init[28].mask = (((192 as i32)) as u8);
__init[28].offset = (((6 as i32)) as u8);
__init[28].invert = (0 as u8);
__init[29].id = ((b"WCD_MBHC_SWCH_LEVEL_REMOVE\0".as_ptr()) as *const u8);
__init[29].reg = (12313 as i32);
__init[29].mask = (((16 as i32)) as u8);
__init[29].offset = (((4 as i32)) as u8);
__init[29].invert = (0 as u8);
__init[30].id = ((b"WCD_MBHC_PULLDOWN_CTRL\0".as_ptr()) as *const u8);
__init[30].reg = (0 as i32);
__init[30].mask = (0 as u8);
__init[30].offset = (0 as u8);
__init[30].invert = (0 as u8);
__init[31].id = ((b"WCD_MBHC_ANC_DET_EN\0".as_ptr()) as *const u8);
__init[31].reg = (12378 as i32);
__init[31].mask = (((2 as i32)) as u8);
__init[31].offset = (((1 as i32)) as u8);
__init[31].invert = (0 as u8);
__init[32].id = ((b"WCD_MBHC_FSM_STATUS\0".as_ptr()) as *const u8);
__init[32].reg = (12581 as i32);
__init[32].mask = (((1 as i32)) as u8);
__init[32].offset = (0 as u8);
__init[32].invert = (0 as u8);
__init[33].id = ((b"WCD_MBHC_MUX_CTL\0".as_ptr()) as *const u8);
__init[33].reg = (12577 as i32);
__init[33].mask = (((112 as i32)) as u8);
__init[33].offset = (((4 as i32)) as u8);
__init[33].invert = (0 as u8);
__init[34].id = ((b"WCD_MBHC_MOISTURE_STATUS\0".as_ptr()) as *const u8);
__init[34].reg = (12581 as i32);
__init[34].mask = (((32 as i32)) as u8);
__init[34].offset = (((5 as i32)) as u8);
__init[34].invert = (0 as u8);
__init[35].id = ((b"WCD_MBHC_HPHR_GND\0".as_ptr()) as *const u8);
__init[35].reg = (12498 as i32);
__init[35].mask = (((64 as i32)) as u8);
__init[35].offset = (((6 as i32)) as u8);
__init[35].invert = (0 as u8);
__init[36].id = ((b"WCD_MBHC_HPHL_GND\0".as_ptr()) as *const u8);
__init[36].reg = (12498 as i32);
__init[36].mask = (((16 as i32)) as u8);
__init[36].offset = (((4 as i32)) as u8);
__init[36].invert = (0 as u8);
__init[37].id = ((b"WCD_MBHC_HPHL_OCP_DET_EN\0".as_ptr()) as *const u8);
__init[37].reg = (12500 as i32);
__init[37].mask = (((1 as i32)) as u8);
__init[37].offset = (0 as u8);
__init[37].invert = (0 as u8);
__init[38].id = ((b"WCD_MBHC_HPHR_OCP_DET_EN\0".as_ptr()) as *const u8);
__init[38].reg = (12503 as i32);
__init[38].mask = (((1 as i32)) as u8);
__init[38].offset = (0 as u8);
__init[38].invert = (0 as u8);
__init[39].id = ((b"WCD_MBHC_HPHL_OCP_STATUS\0".as_ptr()) as *const u8);
__init[39].reg = (13422 as i32);
__init[39].mask = (((128 as i32)) as u8);
__init[39].offset = (((7 as i32)) as u8);
__init[39].invert = (0 as u8);
__init[40].id = ((b"WCD_MBHC_HPHR_OCP_STATUS\0".as_ptr()) as *const u8);
__init[40].reg = (13422 as i32);
__init[40].mask = (((32 as i32)) as u8);
__init[40].offset = (((5 as i32)) as u8);
__init[40].invert = (0 as u8);
__init[41].id = ((b"WCD_MBHC_ADC_EN\0".as_ptr()) as *const u8);
__init[41].reg = (12576 as i32);
__init[41].mask = (((8 as i32)) as u8);
__init[41].offset = (((3 as i32)) as u8);
__init[41].invert = (0 as u8);
__init[42].id = ((b"WCD_MBHC_ADC_COMPLETE\0".as_ptr()) as *const u8);
__init[42].reg = (12581 as i32);
__init[42].mask = (((64 as i32)) as u8);
__init[42].offset = (((6 as i32)) as u8);
__init[42].invert = (0 as u8);
__init[43].id = ((b"WCD_MBHC_ADC_TIMEOUT\0".as_ptr()) as *const u8);
__init[43].reg = (12581 as i32);
__init[43].mask = (((128 as i32)) as u8);
__init[43].offset = (((7 as i32)) as u8);
__init[43].invert = (0 as u8);
__init[44].id = ((b"WCD_MBHC_ADC_RESULT\0".as_ptr()) as *const u8);
__init[44].reg = (12582 as i32);
__init[44].mask = (((255 as i32)) as u8);
__init[44].offset = (0 as u8);
__init[44].invert = (0 as u8);
__init[45].id = ((b"WCD_MBHC_MICB2_VOUT\0".as_ptr()) as *const u8);
__init[45].reg = (12323 as i32);
__init[45].mask = (((63 as i32)) as u8);
__init[45].offset = (0 as u8);
__init[45].invert = (0 as u8);
__init[46].id = ((b"WCD_MBHC_ADC_MODE\0".as_ptr()) as *const u8);
__init[46].reg = (12576 as i32);
__init[46].mask = (((16 as i32)) as u8);
__init[46].offset = (((4 as i32)) as u8);
__init[46].invert = (0 as u8);
__init[47].id = ((b"WCD_MBHC_DETECTION_DONE\0".as_ptr()) as *const u8);
__init[47].reg = (12576 as i32);
__init[47].mask = (((4 as i32)) as u8);
__init[47].offset = (((2 as i32)) as u8);
__init[47].invert = (0 as u8);
__init[48].id = ((b"WCD_MBHC_ELECT_ISRC_EN\0".as_ptr()) as *const u8);
__init[48].reg = (12310 as i32);
__init[48].mask = (((2 as i32)) as u8);
__init[48].offset = (((1 as i32)) as u8);
__init[48].invert = (0 as u8);
__init } };
    pub static intr_ids: wcd_mbhc_intr = unsafe { { let mut __init: wcd_mbhc_intr = core::mem::zeroed();
__init.mbhc_sw_intr = (4 as i32);
__init.mbhc_btn_press_intr = (0 as i32);
__init.mbhc_btn_release_intr = (1 as i32);
__init.mbhc_hs_ins_intr = (3 as i32);
__init.mbhc_hs_rem_intr = (2 as i32);
__init.hph_left_ocp = (7 as i32);
__init.hph_right_ocp = (5 as i32);
__init } };
    pub static mbhc_cb: wcd_mbhc_cb = unsafe { { let mut __init: wcd_mbhc_cb = core::mem::zeroed();
__init.request_irq = Some(wcd938x_mbhc_request_irq);
__init.irq_control = Some(wcd938x_mbhc_irq_control);
__init.free_irq = Some(wcd938x_mbhc_free_irq);
__init.clk_setup = Some(wcd938x_mbhc_clk_setup);
__init.map_btn_code_to_num = Some(wcd938x_mbhc_btn_to_num);
__init.mbhc_bias = Some(wcd938x_mbhc_mbhc_bias_control);
__init.set_btn_thr = Some(wcd938x_mbhc_program_btn_thr);
__init.lock_sleep = Some(wcd938x_mbhc_lock_sleep);
__init.register_notifier = Some(wcd938x_mbhc_register_notifier);
__init.micbias_enable_status = Some(wcd938x_mbhc_micb_en_status);
__init.hph_pa_on_status = Some(wcd938x_mbhc_hph_pa_on_status);
__init.hph_pull_up_control_v2 = Some(wcd938x_mbhc_hph_l_pull_up_control);
__init.mbhc_micbias_control = Some(wcd938x_mbhc_request_micbias);
__init.mbhc_micb_ramp_control = Some(wcd938x_mbhc_micb_ramp_control);
__init.get_hwdep_fw_cal = Some(wcd938x_get_hwdep_fw_cal);
__init.mbhc_micb_ctrl_thr_mic = Some(wcd938x_mbhc_micb_ctrl_threshold_mic);
__init.compute_impedance = Some(wcd938x_wcd_mbhc_calc_impedance);
__init.mbhc_gnd_det_ctrl = Some(wcd938x_mbhc_gnd_det_ctrl);
__init.hph_pull_down_ctrl = Some(wcd938x_mbhc_hph_pull_down_ctrl);
__init.mbhc_moisture_config = Some(wcd938x_mbhc_moisture_config);
__init.mbhc_get_moisture_status = Some(wcd938x_mbhc_get_moisture_status);
__init.mbhc_moisture_polling_ctrl = Some(wcd938x_mbhc_moisture_polling_ctrl);
__init.mbhc_moisture_detect_en = Some(wcd938x_mbhc_moisture_detect_en);
__init.bcs_enable = Some(wcd938x_mbhc_bcs_enable);
__init } };
    pub static mut __kforge_cl_0: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (((!((0 as u32)))) as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static hph_type_detect_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"HPH Type\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(wcd938x_get_hph_type);
(*__p)[0].put = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut __kforge_cl_1: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (((!((0 as u32)))) as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_2: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (((1 as i32)) as u32);
__init.rshift = (((1 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (((!((0 as u32)))) as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static impedance_detect_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 2]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 2]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"HPHL Impedance\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(wcd938x_hph_impedance_get);
(*__p)[0].put = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"HPHR Impedance\0".as_ptr()) as *const u8);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(wcd938x_hph_impedance_get);
(*__p)[1].put = (Option::<unsafe extern "C" fn(*mut snd_kcontrol, *mut snd_ctl_elem_value) -> i32>::None);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
}
use __globals::wcd_mbhc_registers;
use __globals::intr_ids;
use __globals::mbhc_cb;
use __globals::__kforge_cl_0;
use __globals::hph_type_detect_controls;
use __globals::__kforge_cl_1;
use __globals::__kforge_cl_2;
use __globals::impedance_detect_controls;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd938x_mbhc_get_impedance: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd938x_mbhc_get_impedance ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd938x_mbhc_hs_detect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd938x_mbhc_hs_detect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd938x_mbhc_hs_detect_exit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd938x_mbhc_hs_detect_exit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd938x_mbhc_ssr_down: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd938x_mbhc_ssr_down ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd938x_mbhc_post_ssr_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd938x_mbhc_post_ssr_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd938x_mbhc_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd938x_mbhc_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd938x_mbhc_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd938x_mbhc_deinit ; .previous");

// source line 162
unsafe extern "C" fn wcd938x_mbhc_request_irq(mut component: *mut snd_soc_component, mut irq: i32, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut name: *const u8, mut data: *mut core::ffi::c_void) -> i32 {
    let mut wcd938x: *mut wcd938x_priv = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd938x_priv);
    return wcd_request_irq((((&raw mut (*(wcd938x)).irq_info)) as *mut wcd_irq_info), irq, name, handler, data);
}

// source line 171
unsafe extern "C" fn wcd938x_mbhc_irq_control(mut component: *mut snd_soc_component, mut irq: i32, mut enable: bool) {
    let mut wcd938x: *mut wcd938x_priv = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd938x_priv);
    if enable {
        wcd_enable_irq((((&raw mut (*(wcd938x)).irq_info)) as *mut wcd_irq_info), irq);
    } else {
        wcd_disable_irq((((&raw mut (*(wcd938x)).irq_info)) as *mut wcd_irq_info), irq);
    }
}

// source line 182
unsafe extern "C" fn wcd938x_mbhc_free_irq(mut component: *mut snd_soc_component, mut irq: i32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut wcd938x: *mut wcd938x_priv = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd938x_priv);
    wcd_free_irq((((&raw mut (*(wcd938x)).irq_info)) as *mut wcd_irq_info), irq, data);
    return (0 as i32);
}

// source line 192
unsafe extern "C" fn wcd938x_mbhc_clk_setup(mut component: *mut snd_soc_component, mut enable: bool) {
    if enable {
        snd_soc_component_update_bits(component, (((12576 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((12576 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
    }
}

// source line 203
unsafe extern "C" fn wcd938x_mbhc_btn_to_num(mut component: *mut snd_soc_component) -> i32 {
    return ((((snd_soc_component_read(component, (((12313 as i32)) as u32))) & ((((7 as i32)) as u32)))) as i32);
}

// source line 208
unsafe extern "C" fn wcd938x_mbhc_mbhc_bias_control(mut component: *mut snd_soc_component, mut enable: bool) {
    if enable {
        snd_soc_component_update_bits(component, (((12309 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((12309 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    }
}

// source line 219
unsafe extern "C" fn wcd938x_mbhc_program_btn_thr(mut component: *mut snd_soc_component, mut btn_low: *mut i16, mut btn_high: *mut i16, mut num_btn: i32, mut is_micbias: bool) {
    let mut i: i32 = 0 as i32;
    let mut vth: i32 = 0 as i32;
    if ((num_btn) > ((8 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_mbhc_program_btn_thr\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: invalid number of buttons: %d\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_program_btn_thr\0".as_ptr()) as *const u8), num_btn);
 };
            }
        }
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_btn))) { break '__kf_loop_1; }
            vth = (({ let __a: i32 = (((((*(btn_high).wrapping_offset((i) as isize))) as i32)).wrapping_mul((2 as i32))); let __b: i32 = (25 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) & ((63 as i32)));
            snd_soc_component_update_bits(component, (((((12314 as i32)).wrapping_add(i))) as u32), (((252 as i32)) as u32), ((((vth) << (((2 as i32)) as u32))) as u32));
            {  };
        }
    }
}

// source line 241
unsafe extern "C" fn wcd938x_mbhc_lock_sleep(mut mbhc: *mut wcd_mbhc, mut lock: bool) -> bool {
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    let mut wcd938x: *mut wcd938x_priv = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd938x_priv);
    (((*(wcd938x)).wakeup).unwrap_unchecked())(((wcd938x) as *mut core::ffi::c_void), lock);
    return ((1 as i32)) != 0;
}

// source line 251
unsafe extern "C" fn wcd938x_mbhc_register_notifier(mut mbhc: *mut wcd_mbhc, mut nblock: *mut notifier_block, mut enable: bool) -> i32 {
    let mut wcd938x_mbhc: *mut wcd938x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_mbhc);
    wcd938x_mbhc = { {
}
(((((((mbhc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wcd938x_mbhc) };
    if enable {
        return blocking_notifier_chain_register((((&raw mut (*(wcd938x_mbhc)).notifier)) as *mut blocking_notifier_head), nblock);
    } else {
        return blocking_notifier_chain_unregister((((&raw mut (*(wcd938x_mbhc)).notifier)) as *mut blocking_notifier_head), nblock);
    }
    0 as i32
}

// source line 267
unsafe extern "C" fn wcd938x_mbhc_micb_en_status(mut mbhc: *mut wcd_mbhc, mut micb_num: i32) -> bool {
    let mut val: u8 = (0 as u8);
    if ((micb_num) == ((2 as i32))) {
        val = ((((((snd_soc_component_read((*(mbhc)).component, (((12323 as i32)) as u32))) & ((((192 as i32)) as u32)))) >> (((6 as i32)) as u32))) as u8);
        if ((((val) as i32)) == ((1 as i32))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 281
unsafe extern "C" fn wcd938x_mbhc_hph_pa_on_status(mut component: *mut snd_soc_component) -> bool {
    return ((if (((snd_soc_component_read(component, (((12297 as i32)) as u32))) & ((((192 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 287
unsafe extern "C" fn wcd938x_mbhc_hph_l_pull_up_control(mut component: *mut snd_soc_component, mut pull_up_cur: i32) {
    if ((((((pull_up_cur) > ((24 as i32)))) || (((pull_up_cur) < ((0 as i32)))))) || (((pull_up_cur) == (((-1i128) as i32))))) {
        pull_up_cur = (8 as i32);
    }
    {  };
    snd_soc_component_update_bits(component, (((12721 as i32)) as u32), (((31 as i32)) as u32), ((pull_up_cur) as u32));
}

// source line 304
unsafe extern "C" fn wcd938x_mbhc_request_micbias(mut component: *mut snd_soc_component, mut micb_num: i32, mut req: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = wcd938x_micbias_control(component, micb_num, req, ((0 as i32)) != 0);
    return ret;
}

// source line 314
unsafe extern "C" fn wcd938x_mbhc_micb_ramp_control(mut component: *mut snd_soc_component, mut enable: bool) {
    if enable {
        snd_soc_component_update_bits(component, (((12324 as i32)) as u32), (((28 as i32)) as u32), (((12 as i32)) as u32));
        snd_soc_component_update_bits(component, (((12324 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((12324 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((12324 as i32)) as u32), (((28 as i32)) as u32), (0 as u32));
    }
}

// source line 330
unsafe extern "C" fn wcd938x_get_hwdep_fw_cal(mut mbhc: *mut wcd_mbhc, mut r#type: u32) -> *mut firmware_cal {
    let mut wcd938x_mbhc: *mut wcd938x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_mbhc);
    let mut hwdep_cal: *mut firmware_cal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware_cal);
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    wcd938x_mbhc = { {
}
(((((((mbhc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wcd938x_mbhc) };
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_get_hwdep_fw_cal\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: NULL component pointer\n\0".as_ptr()) as *const u8), ((b"wcd938x_get_hwdep_fw_cal\0".as_ptr()) as *const u8)) };
}
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware_cal);
    }
    hwdep_cal = wcdcal_get_fw_cal((*(wcd938x_mbhc)).fw_data, r#type);
    if (!(!(hwdep_cal).is_null())) {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_get_hwdep_fw_cal\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: cal not sent by %d\n\0".as_ptr()) as *const u8), ((b"wcd938x_get_hwdep_fw_cal\0".as_ptr()) as *const u8), r#type);
 };
        }
    }
    return hwdep_cal;
}

// source line 351
unsafe extern "C" fn wcd938x_mbhc_micb_ctrl_threshold_mic(mut component: *mut snd_soc_component, mut micb_num: i32, mut req_en: bool) -> i32 {
    let mut pdata: *mut wcd938x_pdata = ((dev_get_platdata((((*(component)).dev) as *const device))) as *mut wcd938x_pdata);
    let mut rc: i32 = 0 as i32;
    let mut micb_mv: i32 = 0 as i32;
    if ((micb_num) != ((2 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(pdata)).micbias).micb2_mv) >= ((((2700 as i32)) as u32))) {
        return (0 as i32);
    }
    micb_mv = (((if (((req_en) as i32)) != 0 { (((2700 as i32)) as u32) } else { ((*(pdata)).micbias).micb2_mv })) as i32);
    rc = wcd938x_mbhc_micb_adjust_voltage(component, micb_mv, (2 as i32));
    return rc;
}

// source line 375
#[inline(always)]
unsafe extern "C" fn wcd938x_mbhc_get_result_params(mut wcd938x: *mut wcd938x_priv, mut d1_a: *mut i16, mut noff: u16, mut zdet: *mut i32) {
    let mut i: i32 = 0 as i32;
    let mut val: i32 = 0 as i32;
    let mut val1: i32 = 0 as i32;
    let mut c1: i16 = 0 as i16;
    let mut x1: i32 = 0 as i32;
    let mut d1: i32 = 0 as i32;
    let mut denom: i32 = 0 as i32;
    let mut minCode_param: [i32; 8] = core::mem::zeroed::<[i32; 8]>();
    '__lbl_ramp_down: {
        minCode_param = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (3277 as i32);
__init[1] = (1639 as i32);
__init[2] = (820 as i32);
__init[3] = (410 as i32);
__init[4] = (205 as i32);
__init[5] = (103 as i32);
__init[6] = (52 as i32);
__init[7] = (26 as i32);
__init };
        regmap_update_bits((*(wcd938x)).regmap, (((12310 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((900 as i32)))) { break '__kf_loop_1; }
                regmap_read((*(wcd938x)).regmap, (((12312 as i32)) as u32), (((((&raw mut (val))) as *mut i32)) as *mut u32));
                if (((val) & ((128 as i32)))) != 0 {
                    break '__kf_loop_1;
                }
            }
        }
        val = ((val) << (((8 as i32)) as u32));
        regmap_read((*(wcd938x)).regmap, (((12311 as i32)) as u32), (((((&raw mut (val1))) as *mut i32)) as *mut u32));
        { let __old = val; let __nv = (__old | (val1)); val = __nv; __nv };
        regmap_update_bits((*(wcd938x)).regmap, (((12310 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
        x1 = ((val) & ((16383 as i32)));
        c1 = ((((((val) & ((49152 as i32)))) >> (((14 as i32)) as u32))) as i16);
        if ((((((c1) as i32)) < ((2 as i32)))) && ((x1) != 0)) {
            usleep_range((((5000 as i32)) as u64), (((5050 as i32)) as u64));
        }
        if (((!((c1) != 0))) || ((!((x1) != 0)))) {
            {  };
            break '__lbl_ramp_down;
        }
        d1 = (((*(d1_a).wrapping_offset((c1) as isize))) as i32);
        denom = ((((x1).wrapping_mul(d1))).wrapping_sub((((1 as i32)) << (((((14 as i32)).wrapping_sub(((noff) as i32)))) as u32))));
        if ((denom) > ((0 as i32))) {
            (*(zdet)) = { let __a: i32 = (1409024000 as i32); let __b: i32 = denom; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        } else {
            if ((x1) < ((*((((&raw mut (minCode_param))) as *mut i32)).wrapping_offset((noff) as isize)))) {
                (*(zdet)) = (268435454 as i32);
            }
        }
        {  };
    } // label: ramp_down
    i = (0 as i32);
    '__kf_loop_2: while (x1) != 0 {
        regmap_read((*(wcd938x)).regmap, (((12311 as i32)) as u32), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        regmap_read((*(wcd938x)).regmap, (((12312 as i32)) as u32), (((((&raw mut (val1))) as *mut i32)) as *mut u32));
        val = ((val) << (((8 as i32)) as u32));
        { let __old = val; let __nv = (__old | (val1)); val = __nv; __nv };
        x1 = ((val) & ((16383 as i32)));
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        if ((i) == ((900 as i32))) {
            break '__kf_loop_2;
        }
    }
}

// source line 435
unsafe extern "C" fn wcd938x_mbhc_zdet_ramp(mut component: *mut snd_soc_component, mut zdet_param: *mut wcd938x_mbhc_zdet_param, mut zl: *mut i32, mut zr: *mut i32, mut d1_a: *mut i16) {
    let mut wcd938x: *mut wcd938x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_priv);
    let mut zdet: i32 = 0 as i32;
    '__lbl_z_right: {
        wcd938x = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd938x_priv);
        zdet = (0 as i32);
        snd_soc_component_update_bits(component, (((12579 as i32)) as u32), (((112 as i32)) as u32), (((((((*(zdet_param)).ldo_ctl) as i32)) << (((4 as i32)) as u32))) as u32));
        snd_soc_component_update_bits(component, (((12319 as i32)) as u32), (((252 as i32)) as u32), (((*(zdet_param)).btn5) as u32));
        snd_soc_component_update_bits(component, (((12320 as i32)) as u32), (((252 as i32)) as u32), (((*(zdet_param)).btn6) as u32));
        snd_soc_component_update_bits(component, (((12321 as i32)) as u32), (((252 as i32)) as u32), (((*(zdet_param)).btn7) as u32));
        snd_soc_component_update_bits(component, (((12579 as i32)) as u32), (((15 as i32)) as u32), (((*(zdet_param)).noff) as u32));
        snd_soc_component_update_bits(component, (((12580 as i32)) as u32), (((15 as i32)) as u32), (((*(zdet_param)).nshift) as u32));
        if (!(!(zl).is_null())) {
            break '__lbl_z_right;
        }
        regmap_update_bits((*(wcd938x)).regmap, (((12310 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
        {  };
        wcd938x_mbhc_get_result_params(wcd938x, d1_a, (*(zdet_param)).noff, (((&raw mut (zdet))) as *mut i32));
        regmap_update_bits((*(wcd938x)).regmap, (((12310 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
        (*(zl)) = zdet;
    } // label: z_right
    if (!(!(zr).is_null())) {
        return;
    }
    regmap_update_bits((*(wcd938x)).regmap, (((12310 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
    {  };
    wcd938x_mbhc_get_result_params(wcd938x, d1_a, (*(zdet_param)).noff, (((&raw mut (zdet))) as *mut i32));
    regmap_update_bits((*(wcd938x)).regmap, (((12310 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
    (*(zr)) = zdet;
}

// source line 483
#[inline(always)]
unsafe extern "C" fn wcd938x_wcd_mbhc_qfuse_cal(mut component: *mut snd_soc_component, mut z_val: *mut i32, mut flag_l_r: i32) {
    let mut q1: i16 = 0 as i16;
    let mut q1_cal: i32 = 0 as i32;
    if (((*(z_val))) < ((400 as i32))) {
        q1 = ((snd_soc_component_read(component, (((((13511 as i32)).wrapping_add((((2 as i32)).wrapping_mul(flag_l_r))))) as u32))) as i16);
    } else {
        q1 = ((snd_soc_component_read(component, (((((13512 as i32)).wrapping_add((((2 as i32)).wrapping_mul(flag_l_r))))) as u32))) as i16);
    }
    if (((((q1) as i32)) & ((128 as i32)))) != 0 {
        q1_cal = (((10000 as i32)).wrapping_sub(((((((q1) as i32)) & ((127 as i32)))).wrapping_mul((25 as i32)))));
    } else {
        q1_cal = (((10000 as i32)).wrapping_add(((((q1) as i32)).wrapping_mul((25 as i32)))));
    }
    if ((q1_cal) > ((0 as i32))) {
        (*(z_val)) = { let __a: i32 = (((*(z_val))).wrapping_mul((10000 as i32))); let __b: i32 = q1_cal; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    }
}

// source line 504
unsafe extern "C" fn wcd938x_wcd_mbhc_calc_impedance(mut mbhc: *mut wcd_mbhc, mut zl: *mut u32, mut zr: *mut u32) {
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut wcd938x: *mut wcd938x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_priv);
    let mut reg0: i16 = 0 as i16;
    let mut reg1: i16 = 0 as i16;
    let mut reg2: i16 = 0 as i16;
    let mut reg3: i16 = 0 as i16;
    let mut reg4: i16 = 0 as i16;
    let mut z1L: i32 = 0 as i32;
    let mut z1R: i32 = 0 as i32;
    let mut z1Ls: i32 = 0 as i32;
    let mut zMono: i32 = 0 as i32;
    let mut z_diff1: i32 = 0 as i32;
    let mut z_diff2: i32 = 0 as i32;
    let mut is_fsm_disable: bool = false;
    let mut zdet_param: [wcd938x_mbhc_zdet_param; 4] = core::mem::zeroed::<[wcd938x_mbhc_zdet_param; 4]>();
    let mut zdet_param_ptr: *mut wcd938x_mbhc_zdet_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_mbhc_zdet_param);
    let mut d1_a: [[i16; 4]; 4] = core::mem::zeroed::<[[i16; 4]; 4]>();
    let mut d1: *mut i16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
    let mut __ret_do_once: bool = false;
    let mut __ret_once: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_zdet_complete: {
        '__lbl_right_ch_impedance: {
            '__lbl_left_ch_impedance: {
                component = (*(mbhc)).component;
                wcd938x = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd938x_priv);
                is_fsm_disable = ((0 as i32)) != 0;
                zdet_param = { let mut __init: [wcd938x_mbhc_zdet_param; 4] = core::mem::zeroed();
__init[0].ldo_ctl = (((4 as i32)) as u16);
__init[0].noff = (0 as u16);
__init[0].nshift = (((4 as i32)) as u16);
__init[0].btn5 = (((8 as i32)) as u16);
__init[0].btn6 = (((20 as i32)) as u16);
__init[0].btn7 = (((24 as i32)) as u16);
__init[1].ldo_ctl = (((2 as i32)) as u16);
__init[1].noff = (0 as u16);
__init[1].nshift = (((3 as i32)) as u16);
__init[1].btn5 = (((24 as i32)) as u16);
__init[1].btn6 = (((124 as i32)) as u16);
__init[1].btn7 = (((144 as i32)) as u16);
__init[2].ldo_ctl = (((1 as i32)) as u16);
__init[2].noff = (((4 as i32)) as u16);
__init[2].nshift = (((5 as i32)) as u16);
__init[2].btn5 = (((24 as i32)) as u16);
__init[2].btn6 = (((124 as i32)) as u16);
__init[2].btn7 = (((144 as i32)) as u16);
__init[3].ldo_ctl = (((1 as i32)) as u16);
__init[3].noff = (((6 as i32)) as u16);
__init[3].nshift = (((7 as i32)) as u16);
__init[3].btn5 = (((24 as i32)) as u16);
__init[3].btn6 = (((124 as i32)) as u16);
__init[3].btn7 = (((144 as i32)) as u16);
__init };
                zdet_param_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_mbhc_zdet_param);
                d1_a = { let mut __init: [[i16; 4]; 4] = core::mem::zeroed();
__init[0][0] = (0 as i16);
__init[0][1] = (((30 as i32)) as i16);
__init[0][2] = (((90 as i32)) as i16);
__init[0][3] = (((30 as i32)) as i16);
__init[1][0] = (0 as i16);
__init[1][1] = (((30 as i32)) as i16);
__init[1][2] = (((30 as i32)) as i16);
__init[1][3] = (((5 as i32)) as i16);
__init[2][0] = (0 as i16);
__init[2][1] = (((30 as i32)) as i16);
__init[2][2] = (((30 as i32)) as i16);
__init[2][3] = (((5 as i32)) as i16);
__init[3][0] = (0 as i16);
__init[3][1] = (((30 as i32)) as i16);
__init[3][2] = (((30 as i32)) as i16);
__init[3][3] = (((5 as i32)) as i16);
__init };
                d1 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i16);
                {
                    { let mut __ret_do_once: bool = (!((!((!(mutex_is_locked((((&raw mut (*(mbhc)).codec_resource_lock)) as *mut mutex))))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s: BCL should have acquired\n\0".as_ptr()) as *const u8), ((b"wcd938x_wcd_mbhc_calc_impedance\0".as_ptr()) as *const u8));
    __kabi_asm_wcd938x_dlkm_wcd938x_mbhc_1();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
                }
                reg0 = ((snd_soc_component_read(component, (((12319 as i32)) as u32))) as i16);
                reg1 = ((snd_soc_component_read(component, (((12320 as i32)) as u32))) as i16);
                reg2 = ((snd_soc_component_read(component, (((12321 as i32)) as u32))) as i16);
                reg3 = ((snd_soc_component_read(component, (((12374 as i32)) as u32))) as i16);
                reg4 = ((snd_soc_component_read(component, (((12579 as i32)) as u32))) as i16);
                if (((snd_soc_component_read(component, (((12309 as i32)) as u32))) & ((((128 as i32)) as u32)))) != 0 {
                    is_fsm_disable = ((1 as i32)) != 0;
                    regmap_update_bits((*(wcd938x)).regmap, (((12309 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
                }
                if (*(mbhc)).hphl_swh {
                    regmap_update_bits((*(wcd938x)).regmap, (((12308 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
                }
                regmap_update_bits((*(wcd938x)).regmap, (((12308 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                regmap_update_bits((*(wcd938x)).regmap, (((12514 as i32)) as u32), (((192 as i32)) as u32), (0 as u32));
                usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                d1 = (((((((&raw mut (d1_a))) as *mut [i16; 4])).wrapping_offset(((1 as i32)) as isize))) as *mut i16);
                zdet_param_ptr = (((((((&raw mut (zdet_param))) as *mut wcd938x_mbhc_zdet_param)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd938x_mbhc_zdet_param);
                wcd938x_mbhc_zdet_ramp(component, zdet_param_ptr, (((&raw mut (z1L))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), d1);
                if (!(((((z1L) > ((400000 as i32)))) || (((z1L) < ((32000 as i32))))))) {
                    break '__lbl_left_ch_impedance;
                }
                if ((z1L) < ((32000 as i32))) {
                    zdet_param_ptr = (((((((&raw mut (zdet_param))) as *mut wcd938x_mbhc_zdet_param)).wrapping_offset(((0 as i32)) as isize))) as *mut wcd938x_mbhc_zdet_param);
                    d1 = (((((((&raw mut (d1_a))) as *mut [i16; 4])).wrapping_offset(((0 as i32)) as isize))) as *mut i16);
                } else {
                    if ((((z1L) > ((400000 as i32)))) && (((z1L) <= ((1200000 as i32))))) {
                        zdet_param_ptr = (((((((&raw mut (zdet_param))) as *mut wcd938x_mbhc_zdet_param)).wrapping_offset(((2 as i32)) as isize))) as *mut wcd938x_mbhc_zdet_param);
                        d1 = (((((((&raw mut (d1_a))) as *mut [i16; 4])).wrapping_offset(((2 as i32)) as isize))) as *mut i16);
                    } else {
                        if ((z1L) > ((1200000 as i32))) {
                            zdet_param_ptr = (((((((&raw mut (zdet_param))) as *mut wcd938x_mbhc_zdet_param)).wrapping_offset(((3 as i32)) as isize))) as *mut wcd938x_mbhc_zdet_param);
                            d1 = (((((((&raw mut (d1_a))) as *mut [i16; 4])).wrapping_offset(((3 as i32)) as isize))) as *mut i16);
                        }
                    }
                }
                wcd938x_mbhc_zdet_ramp(component, zdet_param_ptr, (((&raw mut (z1L))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), d1);
            } // label: left_ch_impedance
            if ((((z1L) == ((268435454 as i32)))) || (((z1L) > ((100000000 as i32))))) {
                (*(zl)) = (((268435454 as i32)) as u32);
                zdet_param_ptr = (((((((&raw mut (zdet_param))) as *mut wcd938x_mbhc_zdet_param)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd938x_mbhc_zdet_param);
                d1 = (((((((&raw mut (d1_a))) as *mut [i16; 4])).wrapping_offset(((1 as i32)) as isize))) as *mut i16);
            } else {
                (*(zl)) = (({ let __a: i32 = z1L; let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                wcd938x_wcd_mbhc_qfuse_cal(component, ((zl) as *mut i32), (0 as i32));
            }
            {  };
            wcd938x_mbhc_zdet_ramp(component, zdet_param_ptr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), (((&raw mut (z1R))) as *mut i32), d1);
            if ((((z1R) > ((400000 as i32)))) || (((z1R) < ((32000 as i32))))) {
                if ((((((z1R) > ((1200000 as i32)))) && ((((((*(zdet_param_ptr)).noff) as i32)) == ((6 as i32)))))) || ((((*(zl))) != ((((268435454 as i32)) as u32))))) {
                    break '__lbl_right_ch_impedance;
                }
                if ((z1R) < ((32000 as i32))) {
                    zdet_param_ptr = (((((((&raw mut (zdet_param))) as *mut wcd938x_mbhc_zdet_param)).wrapping_offset(((0 as i32)) as isize))) as *mut wcd938x_mbhc_zdet_param);
                    d1 = (((((((&raw mut (d1_a))) as *mut [i16; 4])).wrapping_offset(((0 as i32)) as isize))) as *mut i16);
                } else {
                    if ((((z1R) > ((400000 as i32)))) && (((z1R) <= ((1200000 as i32))))) {
                        zdet_param_ptr = (((((((&raw mut (zdet_param))) as *mut wcd938x_mbhc_zdet_param)).wrapping_offset(((2 as i32)) as isize))) as *mut wcd938x_mbhc_zdet_param);
                        d1 = (((((((&raw mut (d1_a))) as *mut [i16; 4])).wrapping_offset(((2 as i32)) as isize))) as *mut i16);
                    } else {
                        if ((z1R) > ((1200000 as i32))) {
                            zdet_param_ptr = (((((((&raw mut (zdet_param))) as *mut wcd938x_mbhc_zdet_param)).wrapping_offset(((3 as i32)) as isize))) as *mut wcd938x_mbhc_zdet_param);
                            d1 = (((((((&raw mut (d1_a))) as *mut [i16; 4])).wrapping_offset(((3 as i32)) as isize))) as *mut i16);
                        }
                    }
                }
                wcd938x_mbhc_zdet_ramp(component, zdet_param_ptr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), (((&raw mut (z1R))) as *mut i32), d1);
            }
        } // label: right_ch_impedance
        if ((((z1R) == ((268435454 as i32)))) || (((z1R) > ((100000000 as i32))))) {
            (*(zr)) = (((268435454 as i32)) as u32);
        } else {
            (*(zr)) = (({ let __a: i32 = z1R; let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
            wcd938x_wcd_mbhc_qfuse_cal(component, ((zr) as *mut i32), (1 as i32));
        }
        {  };
        if (((((*(zl))) == ((((268435454 as i32)) as u32)))) && ((((*(zr))) == ((((268435454 as i32)) as u32))))) {
            {  };
            break '__lbl_zdet_complete;
        }
        if (((((((((*(zl))) == ((((268435454 as i32)) as u32)))) || ((((*(zr))) == ((((268435454 as i32)) as u32)))))) || ((((((*(zl))) < ((((2 as i32)) as u32)))) && ((((*(zr))) > ((((2 as i32)) as u32)))))))) || ((((((*(zl))) > ((((2 as i32)) as u32)))) && ((((*(zr))) < ((((2 as i32)) as u32))))))) {
            {  };
            (*(mbhc)).hph_type = (((1 as i32)) as u32);
            break '__lbl_zdet_complete;
        }
        snd_soc_component_update_bits(component, (((12504 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
        snd_soc_component_update_bits(component, (((12498 as i32)) as u32), (((64 as i32)) as u32), (((1 as i32)) as u32));
        if (((*(zl))) < ((((32 as i32)) as u32))) {
            wcd938x_mbhc_zdet_ramp(component, (((((((&raw mut (zdet_param))) as *mut wcd938x_mbhc_zdet_param)).wrapping_offset(((0 as i32)) as isize))) as *mut wcd938x_mbhc_zdet_param), (((&raw mut (z1Ls))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), d1);
        } else {
            wcd938x_mbhc_zdet_ramp(component, (((((((&raw mut (zdet_param))) as *mut wcd938x_mbhc_zdet_param)).wrapping_offset(((1 as i32)) as isize))) as *mut wcd938x_mbhc_zdet_param), (((&raw mut (z1Ls))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), d1);
        }
        snd_soc_component_update_bits(component, (((12498 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((12504 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
        { let __old = z1Ls; let __nv = { let __b: i32 = (1000 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; z1Ls = __nv; __nv };
        wcd938x_wcd_mbhc_qfuse_cal(component, (((&raw mut (z1Ls))) as *mut i32), (0 as i32));
        zMono = (({ let __a: u32 = (((*(zl))).wrapping_mul((((9 as i32)) as u32))); let __b: u32 = (((*(zl))).wrapping_add((((9 as i32)) as u32))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        z_diff1 = (if ((z1Ls) > (zMono)) { ((z1Ls).wrapping_sub(zMono)) } else { ((zMono).wrapping_sub(z1Ls)) });
        z_diff2 = (((if (((*(zl))) > (((z1Ls) as u32))) { (((*(zl))).wrapping_sub(((z1Ls) as u32))) } else { ((((z1Ls) as u32)).wrapping_sub((*(zl)))) })) as i32);
        if ((((((z_diff1) as u32)).wrapping_mul((((*(zl))).wrapping_add(((z1Ls) as u32)))))) > (((((z_diff2).wrapping_mul(((z1Ls).wrapping_add(zMono))))) as u32))) {
            {  };
            (*(mbhc)).hph_type = (((2 as i32)) as u32);
        } else {
            {  };
            (*(mbhc)).hph_type = (((1 as i32)) as u32);
        }
        regmap_update_bits((*(wcd938x)).regmap, (((12514 as i32)) as u32), (((192 as i32)) as u32), (((192 as i32)) as u32));
    } // label: zdet_complete
    snd_soc_component_write(component, (((12319 as i32)) as u32), ((reg0) as u32));
    snd_soc_component_write(component, (((12320 as i32)) as u32), ((reg1) as u32));
    snd_soc_component_write(component, (((12321 as i32)) as u32), ((reg2) as u32));
    regmap_update_bits((*(wcd938x)).regmap, (((12308 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    if (*(mbhc)).hphl_swh {
        regmap_update_bits((*(wcd938x)).regmap, (((12308 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    }
    snd_soc_component_write(component, (((12579 as i32)) as u32), ((reg4) as u32));
    snd_soc_component_write(component, (((12374 as i32)) as u32), ((reg3) as u32));
    if is_fsm_disable {
        regmap_update_bits((*(wcd938x)).regmap, (((12309 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    }
}

// source line 691
unsafe extern "C" fn wcd938x_mbhc_gnd_det_ctrl(mut component: *mut snd_soc_component, mut enable: bool) {
    if enable {
        snd_soc_component_update_bits(component, (((12308 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
        snd_soc_component_update_bits(component, (((12308 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((12308 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((12308 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
    }
}

// source line 707
unsafe extern "C" fn wcd938x_mbhc_hph_pull_down_ctrl(mut component: *mut snd_soc_component, mut enable: bool) {
    if enable {
        snd_soc_component_update_bits(component, (((12498 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
        snd_soc_component_update_bits(component, (((12498 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((12498 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((12498 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
    }
}

// source line 723
unsafe extern "C" fn wcd938x_mbhc_moisture_config(mut mbhc: *mut wcd_mbhc) {
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    if (((((*(mbhc)).moist_rref) == ((0 as u32)))) || (((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0)) {
        snd_soc_component_update_bits(component, (((12577 as i32)) as u32), (((12 as i32)) as u32), (0 as u32));
        return;
    }
    if (!((*(mbhc)).hphl_swh)) {
        {  };
        snd_soc_component_update_bits(component, (((12577 as i32)) as u32), (((12 as i32)) as u32), (0 as u32));
        return;
    }
    snd_soc_component_update_bits(component, (((12577 as i32)) as u32), (((12 as i32)) as u32), (((*(mbhc)).moist_rref) << (((2 as i32)) as u32)));
}

// source line 747
unsafe extern "C" fn wcd938x_mbhc_moisture_detect_en(mut mbhc: *mut wcd_mbhc, mut enable: bool) {
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    if enable {
        snd_soc_component_update_bits(component, (((12577 as i32)) as u32), (((12 as i32)) as u32), (((*(mbhc)).moist_rref) << (((2 as i32)) as u32)));
    } else {
        snd_soc_component_update_bits(component, (((12577 as i32)) as u32), (((12 as i32)) as u32), (0 as u32));
    }
}

// source line 759
unsafe extern "C" fn wcd938x_mbhc_get_moisture_status(mut mbhc: *mut wcd_mbhc) -> bool {
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut ret: bool = false;
    '__lbl_done: {
        component = (*(mbhc)).component;
        ret = ((0 as i32)) != 0;
        if (((((*(mbhc)).moist_rref) == ((0 as u32)))) || (((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0)) {
            snd_soc_component_update_bits(component, (((12577 as i32)) as u32), (((12 as i32)) as u32), (0 as u32));
            break '__lbl_done;
        }
        if (!((*(mbhc)).hphl_swh)) {
            {  };
            snd_soc_component_update_bits(component, (((12577 as i32)) as u32), (((12 as i32)) as u32), (0 as u32));
            break '__lbl_done;
        }
        if (((snd_soc_component_read(component, (((12577 as i32)) as u32))) & ((((12 as i32)) as u32)))) != 0 {
            break '__lbl_done;
        }
        wcd938x_mbhc_moisture_detect_en(mbhc, ((1 as i32)) != 0);
        ret = ((if (((snd_soc_component_read(component, (((12581 as i32)) as u32))) & ((((32 as i32)) as u32)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
    } // label: done
    return ret;
    false
}

// source line 797
unsafe extern "C" fn wcd938x_mbhc_moisture_polling_ctrl(mut mbhc: *mut wcd_mbhc, mut enable: bool) {
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    snd_soc_component_update_bits(component, (((12720 as i32)) as u32), (((4 as i32)) as u32), ((((((enable) as i32)) << (((2 as i32)) as u32))) as u32));
}

// source line 807
unsafe extern "C" fn wcd938x_mbhc_bcs_enable(mut mbhc: *mut wcd_mbhc, mut bcs_enable: bool) {
    if bcs_enable {
        wcd938x_disable_bcs_before_slow_insert((*(mbhc)).component, ((0 as i32)) != 0);
    } else {
        wcd938x_disable_bcs_before_slow_insert((*(mbhc)).component, ((1 as i32)) != 0);
    }
}

// source line 843
unsafe extern "C" fn wcd938x_get_hph_type(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd938x_mbhc: *mut wcd938x_mbhc = wcd938x_soc_get_mbhc(component);
    let mut mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    if (!(!(wcd938x_mbhc).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_get_hph_type\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc not initialized!\n\0".as_ptr()) as *const u8), ((b"wcd938x_get_hph_type\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mbhc = (((&raw mut (*(wcd938x_mbhc)).wcd_mbhc)) as *mut wcd_mbhc);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(mbhc)).hph_type) as i64);
    {  };
    return (0 as i32);
}

// source line 864
unsafe extern "C" fn wcd938x_hph_impedance_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut zl: u32 = 0 as u32;
    let mut zr: u32 = 0 as u32;
    let mut hphr: bool = false;
    let mut mc: *mut soc_mixer_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut soc_mixer_control);
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut wcd938x_mbhc: *mut wcd938x_mbhc = wcd938x_soc_get_mbhc(component);
    if (!(!(wcd938x_mbhc).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_hph_impedance_get\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc not initialized!\n\0".as_ptr()) as *const u8), ((b"wcd938x_hph_impedance_get\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mc = (((*(kcontrol)).private_value) as *mut soc_mixer_control);
    hphr = ((*(mc)).shift) != 0;
    wcd_mbhc_get_impedance((((&raw mut (*(wcd938x_mbhc)).wcd_mbhc)) as *mut wcd_mbhc), (((&raw mut (zl))) as *mut u32), (((&raw mut (zr))) as *mut u32));
    {  };
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((if (((hphr) as i32)) != 0 { zr } else { zl })) as i64);
    return (0 as i32);
}

// source line 908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd938x_mbhc_get_impedance(mut wcd938x_mbhc: *mut wcd938x_mbhc, mut zl: *mut u32, mut zr: *mut u32) -> i32 {
    if (!(!(wcd938x_mbhc).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_mbhc_get_impedance\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: mbhc not initialized!\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_get_impedance\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!(zl).is_null()))) || ((!(!(zr).is_null())))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_mbhc_get_impedance\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: zl or zr null!\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_get_impedance\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    return wcd_mbhc_get_impedance((((&raw mut (*(wcd938x_mbhc)).wcd_mbhc)) as *mut wcd_mbhc), zl, zr);
}

// source line 930
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd938x_mbhc_hs_detect(mut component: *mut snd_soc_component, mut mbhc_cfg: *mut wcd_mbhc_config) -> i32 {
    let mut wcd938x: *mut wcd938x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_priv);
    let mut wcd938x_mbhc: *mut wcd938x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_mbhc);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_mbhc_hs_detect\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_hs_detect\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    wcd938x = ((snd_soc_component_get_drvdata(component)) as *mut wcd938x_priv);
    if (!(!(wcd938x).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_mbhc_hs_detect\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd938x is NULL\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_hs_detect\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    wcd938x_mbhc = (*(wcd938x)).mbhc;
    if (!(!(wcd938x_mbhc).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_mbhc_hs_detect\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc not initialized!\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_hs_detect\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return wcd_mbhc_start((((&raw mut (*(wcd938x_mbhc)).wcd_mbhc)) as *mut wcd_mbhc), mbhc_cfg);
}

// source line 961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd938x_mbhc_hs_detect_exit(mut component: *mut snd_soc_component) {
    let mut wcd938x: *mut wcd938x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_priv);
    let mut wcd938x_mbhc: *mut wcd938x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_mbhc);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_mbhc_hs_detect_exit\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_hs_detect_exit\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    wcd938x = ((snd_soc_component_get_drvdata(component)) as *mut wcd938x_priv);
    if (!(!(wcd938x).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_mbhc_hs_detect_exit\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd938x is NULL\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_hs_detect_exit\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    wcd938x_mbhc = (*(wcd938x)).mbhc;
    if (!(!(wcd938x_mbhc).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_mbhc_hs_detect_exit\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc not initialized!\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_hs_detect_exit\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    wcd_mbhc_stop((((&raw mut (*(wcd938x_mbhc)).wcd_mbhc)) as *mut wcd_mbhc));
}

// source line 992
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd938x_mbhc_ssr_down(mut mbhc: *mut wcd938x_mbhc, mut component: *mut snd_soc_component) {
    let mut wcd_mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    if (((!(!(mbhc).is_null()))) || ((!(!(component).is_null())))) {
        return;
    }
    wcd_mbhc = (((&raw mut (*(mbhc)).wcd_mbhc)) as *mut wcd_mbhc);
    if (!(!(wcd_mbhc).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd938x_mbhc_ssr_down\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: wcd_mbhc is NULL\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_ssr_down\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    wcd938x_mbhc_hs_detect_exit(component);
    wcd_mbhc_deinit(wcd_mbhc);
}

// source line 1019
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd938x_mbhc_post_ssr_init(mut mbhc: *mut wcd938x_mbhc, mut component: *mut snd_soc_component) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut wcd_mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    '__lbl_done: {
        ret = (0 as i32);
        wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
        if (((!(!(mbhc).is_null()))) || ((!(!(component).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        wcd_mbhc = (((&raw mut (*(mbhc)).wcd_mbhc)) as *mut wcd_mbhc);
        if ((wcd_mbhc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc))) {
            { {
}
_printk(((b"\x013%s: wcd_mbhc is NULL\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_post_ssr_init\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        snd_soc_component_update_bits(component, (((12308 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
        ret = wcd_mbhc_init(wcd_mbhc, component, (((&raw const (mbhc_cb))) as *const wcd_mbhc_cb), (((&raw const (intr_ids))) as *const wcd_mbhc_intr), (((&raw mut (wcd_mbhc_registers))) as *mut wcd_mbhc_register), ((1 as i32)) != 0);
        if (ret) != 0 {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc initialization failed\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_post_ssr_init\0".as_ptr()) as *const u8));
 };
            break '__lbl_done;
        }
    } // label: done
    return ret;
    0 as i32
}

// source line 1058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd938x_mbhc_init(mut mbhc: *mut *mut wcd938x_mbhc, mut component: *mut snd_soc_component, mut fw_data: *mut fw_info) -> i32 {
    let mut wcd938x_mbhc: *mut wcd938x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_mbhc);
    let mut wcd_mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    let mut ret: i32 = 0 as i32;
    let mut pdata: *mut wcd938x_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_pdata);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        wcd938x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_mbhc);
        wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
        ret = (0 as i32);
        if (!(!(component).is_null())) {
            { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_init\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        wcd938x_mbhc = ((devm_kzalloc((*(component)).dev, (872u64), (3264 as u32))) as *mut wcd938x_mbhc);
        if (!(!(wcd938x_mbhc).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(wcd938x_mbhc)).fw_data = fw_data;
        {
            {
                __init_rwsem((((&raw mut (*((((&raw mut (*(wcd938x_mbhc)).notifier)) as *mut blocking_notifier_head))).rwsem)) as *mut rw_semaphore), ((b"&(&wcd938x_mbhc->notifier)->rwsem\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            (*((((&raw mut (*(wcd938x_mbhc)).notifier)) as *mut blocking_notifier_head))).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
        }
        wcd_mbhc = (((&raw mut (*(wcd938x_mbhc)).wcd_mbhc)) as *mut wcd_mbhc);
        if ((wcd_mbhc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc))) {
            { {
}
_printk(((b"\x013%s: wcd_mbhc is NULL\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_init\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(wcd_mbhc)).mbhc_detection_logic = (((1 as i32)) as u32);
        pdata = ((dev_get_platdata((((*(component)).dev) as *const device))) as *mut wcd938x_pdata);
        if (!(!(pdata).is_null())) {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: pdata pointer is NULL\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_init\0".as_ptr()) as *const u8));
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(wcd_mbhc)).micb_mv = ((*(pdata)).micbias).micb2_mv;
        ret = wcd_mbhc_init(wcd_mbhc, component, (((&raw const (mbhc_cb))) as *const wcd_mbhc_cb), (((&raw const (intr_ids))) as *const wcd_mbhc_intr), (((&raw mut (wcd_mbhc_registers))) as *mut wcd_mbhc_register), ((1 as i32)) != 0);
        if (ret) != 0 {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc initialization failed\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_init\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        (*(mbhc)) = wcd938x_mbhc;
        snd_soc_component_add_controls(component, (((((&raw const (impedance_detect_controls))) as *const [snd_kcontrol_new; 2])) as *const snd_kcontrol_new), (((2 as u64)) as u32));
        snd_soc_component_add_controls(component, (((((&raw const (hph_type_detect_controls))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new), (((1 as u64)) as u32));
        return (0 as i32);
    } // label: err
    devm_kfree((*(component)).dev, ((wcd938x_mbhc) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd938x_mbhc_deinit(mut component: *mut snd_soc_component) {
    let mut wcd938x: *mut wcd938x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_priv);
    let mut wcd938x_mbhc: *mut wcd938x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd938x_mbhc);
    if (!(!(component).is_null())) {
        { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_deinit\0".as_ptr()) as *const u8)) };
        return;
    }
    wcd938x = ((snd_soc_component_get_drvdata(component)) as *mut wcd938x_priv);
    if (!(!(wcd938x).is_null())) {
        { {
}
_printk(((b"\x013%s: wcd938x is NULL\n\0".as_ptr()) as *const u8), ((b"wcd938x_mbhc_deinit\0".as_ptr()) as *const u8)) };
        return;
    }
    wcd938x_mbhc = (*(wcd938x)).mbhc;
    if !(wcd938x_mbhc).is_null() {
        wcd_mbhc_deinit((((&raw mut (*(wcd938x_mbhc)).wcd_mbhc)) as *mut wcd_mbhc));
        devm_kfree((*(component)).dev, ((wcd938x_mbhc) as *const core::ffi::c_void));
    }
}

