// ===========================================================================
// LAYER 1: Module Core Logic — wcd939x_mbhc
// Source: qcom/opensource/audio-kernel/asoc/codecs/wcd939x/wcd939x-mbhc.c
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
    pub static zdet_dnl_table: [zdet_dnl_entry; 30] = unsafe { { let mut __init: [zdet_dnl_entry; 30] = core::mem::zeroed();
__init[0].base_val_ohms = (0 as u8);
__init[0].se_corr_mohms = (0 as i16);
__init[0].diff_corr_mohms = (0 as i16);
__init[1].base_val_ohms = (((5 as i32)) as u8);
__init[1].se_corr_mohms = (((56 as i32)) as i16);
__init[1].diff_corr_mohms = (((13 as i32)) as i16);
__init[2].base_val_ohms = (((10 as i32)) as u8);
__init[2].se_corr_mohms = (((60 as i32)) as i16);
__init[2].diff_corr_mohms = (((34 as i32)) as i16);
__init[3].base_val_ohms = (((15 as i32)) as u8);
__init[3].se_corr_mohms = (((13 as i32)) as i16);
__init[3].diff_corr_mohms = ((((4 as i32)).wrapping_neg()) as i16);
__init[4].base_val_ohms = (((20 as i32)) as u8);
__init[4].se_corr_mohms = (((21 as i32)) as i16);
__init[4].diff_corr_mohms = (((14 as i32)) as i16);
__init[5].base_val_ohms = (((25 as i32)) as u8);
__init[5].se_corr_mohms = ((((16 as i32)).wrapping_neg()) as i16);
__init[5].diff_corr_mohms = ((((20 as i32)).wrapping_neg()) as i16);
__init[6].base_val_ohms = (((30 as i32)) as u8);
__init[6].se_corr_mohms = (((5 as i32)) as i16);
__init[6].diff_corr_mohms = (((7 as i32)) as i16);
__init[7].base_val_ohms = (((35 as i32)) as u8);
__init[7].se_corr_mohms = ((((46 as i32)).wrapping_neg()) as i16);
__init[7].diff_corr_mohms = ((((90 as i32)).wrapping_neg()) as i16);
__init[8].base_val_ohms = (((40 as i32)) as u8);
__init[8].se_corr_mohms = ((((4 as i32)).wrapping_neg()) as i16);
__init[8].diff_corr_mohms = ((((17 as i32)).wrapping_neg()) as i16);
__init[9].base_val_ohms = (((45 as i32)) as u8);
__init[9].se_corr_mohms = ((((74 as i32)).wrapping_neg()) as i16);
__init[9].diff_corr_mohms = ((((40 as i32)).wrapping_neg()) as i16);
__init[10].base_val_ohms = (((50 as i32)) as u8);
__init[10].se_corr_mohms = ((((52 as i32)).wrapping_neg()) as i16);
__init[10].diff_corr_mohms = (((3 as i32)) as i16);
__init[11].base_val_ohms = (((55 as i32)) as u8);
__init[11].se_corr_mohms = ((((37 as i32)).wrapping_neg()) as i16);
__init[11].diff_corr_mohms = ((((5 as i32)).wrapping_neg()) as i16);
__init[12].base_val_ohms = (((60 as i32)) as u8);
__init[12].se_corr_mohms = (((4 as i32)) as i16);
__init[12].diff_corr_mohms = ((((79 as i32)).wrapping_neg()) as i16);
__init[13].base_val_ohms = (((65 as i32)) as u8);
__init[13].se_corr_mohms = ((((34 as i32)).wrapping_neg()) as i16);
__init[13].diff_corr_mohms = ((((82 as i32)).wrapping_neg()) as i16);
__init[14].base_val_ohms = (((70 as i32)) as u8);
__init[14].se_corr_mohms = ((((105 as i32)).wrapping_neg()) as i16);
__init[14].diff_corr_mohms = ((((33 as i32)).wrapping_neg()) as i16);
__init[15].base_val_ohms = (((75 as i32)) as u8);
__init[15].se_corr_mohms = ((((81 as i32)).wrapping_neg()) as i16);
__init[15].diff_corr_mohms = ((((55 as i32)).wrapping_neg()) as i16);
__init[16].base_val_ohms = (((80 as i32)) as u8);
__init[16].se_corr_mohms = ((((39 as i32)).wrapping_neg()) as i16);
__init[16].diff_corr_mohms = (((34 as i32)) as i16);
__init[17].base_val_ohms = (((85 as i32)) as u8);
__init[17].se_corr_mohms = ((((37 as i32)).wrapping_neg()) as i16);
__init[17].diff_corr_mohms = (((46 as i32)) as i16);
__init[18].base_val_ohms = (((90 as i32)) as u8);
__init[18].se_corr_mohms = ((((51 as i32)).wrapping_neg()) as i16);
__init[18].diff_corr_mohms = (((81 as i32)) as i16);
__init[19].base_val_ohms = (((95 as i32)) as u8);
__init[19].se_corr_mohms = (((14 as i32)) as i16);
__init[19].diff_corr_mohms = (((132 as i32)) as i16);
__init[20].base_val_ohms = (((100 as i32)) as u8);
__init[20].se_corr_mohms = (((101 as i32)) as i16);
__init[20].diff_corr_mohms = (((197 as i32)) as i16);
__init[21].base_val_ohms = (((105 as i32)) as u8);
__init[21].se_corr_mohms = (((150 as i32)) as i16);
__init[21].diff_corr_mohms = (((247 as i32)) as i16);
__init[22].base_val_ohms = (((110 as i32)) as u8);
__init[22].se_corr_mohms = (((217 as i32)) as i16);
__init[22].diff_corr_mohms = (((245 as i32)) as i16);
__init[23].base_val_ohms = (((115 as i32)) as u8);
__init[23].se_corr_mohms = (((232 as i32)) as i16);
__init[23].diff_corr_mohms = ((((189 as i32)).wrapping_neg()) as i16);
__init[24].base_val_ohms = (((120 as i32)) as u8);
__init[24].se_corr_mohms = (((201 as i32)) as i16);
__init[24].diff_corr_mohms = ((((146 as i32)).wrapping_neg()) as i16);
__init[25].base_val_ohms = (((125 as i32)) as u8);
__init[25].se_corr_mohms = ((((152 as i32)).wrapping_neg()) as i16);
__init[25].diff_corr_mohms = ((((121 as i32)).wrapping_neg()) as i16);
__init[26].base_val_ohms = (((130 as i32)) as u8);
__init[26].se_corr_mohms = ((((157 as i32)).wrapping_neg()) as i16);
__init[26].diff_corr_mohms = ((((69 as i32)).wrapping_neg()) as i16);
__init[27].base_val_ohms = (((135 as i32)) as u8);
__init[27].se_corr_mohms = ((((118 as i32)).wrapping_neg()) as i16);
__init[27].diff_corr_mohms = ((((72 as i32)).wrapping_neg()) as i16);
__init[28].base_val_ohms = (((140 as i32)) as u8);
__init[28].se_corr_mohms = ((((54 as i32)).wrapping_neg()) as i16);
__init[28].diff_corr_mohms = ((((24 as i32)).wrapping_neg()) as i16);
__init[29].base_val_ohms = (((145 as i32)) as u8);
__init[29].se_corr_mohms = ((((55 as i32)).wrapping_neg()) as i16);
__init[29].diff_corr_mohms = (((51 as i32)) as i16);
__init } };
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
    pub static mut usbcss_sysfs_files: [*mut u8; 20] = unsafe { { let mut __init: [*mut u8; 20] = core::mem::zeroed();
__init[0] = ((b"rdson_3p6v\0".as_ptr()) as *mut u8);
__init[1] = ((b"rdson_6v\0".as_ptr()) as *mut u8);
__init[2] = ((b"r1_l\0".as_ptr()) as *mut u8);
__init[3] = ((b"r1_r\0".as_ptr()) as *mut u8);
__init[4] = ((b"r3_l\0".as_ptr()) as *mut u8);
__init[5] = ((b"r3_r\0".as_ptr()) as *mut u8);
__init[6] = ((b"r4_sbu1\0".as_ptr()) as *mut u8);
__init[7] = ((b"r4_sbu2\0".as_ptr()) as *mut u8);
__init[8] = ((b"r5_sbu1\0".as_ptr()) as *mut u8);
__init[9] = ((b"r5_sbu2\0".as_ptr()) as *mut u8);
__init[10] = ((b"r6_sbu1\0".as_ptr()) as *mut u8);
__init[11] = ((b"r6_sbu2\0".as_ptr()) as *mut u8);
__init[12] = ((b"r7_sbu1\0".as_ptr()) as *mut u8);
__init[13] = ((b"r7_sbu2\0".as_ptr()) as *mut u8);
__init[14] = ((b"r_common_gnd_offset\0".as_ptr()) as *mut u8);
__init[15] = ((b"rcom_margin\0".as_ptr()) as *mut u8);
__init[16] = ((b"se_slope_factor_times_1000\0".as_ptr()) as *mut u8);
__init[17] = ((b"diff_slope_factor_times_1000\0".as_ptr()) as *mut u8);
__init[18] = ((b"lin_k_aud\0".as_ptr()) as *mut u8);
__init[19] = ((b"xtalk_config\0".as_ptr()) as *mut u8);
__init } };
    pub static mbhc_cb: wcd_mbhc_cb = unsafe { { let mut __init: wcd_mbhc_cb = core::mem::zeroed();
__init.request_irq = Some(wcd939x_mbhc_request_irq);
__init.irq_control = Some(wcd939x_mbhc_irq_control);
__init.free_irq = Some(wcd939x_mbhc_free_irq);
__init.clk_setup = Some(wcd939x_mbhc_clk_setup);
__init.map_btn_code_to_num = Some(wcd939x_mbhc_btn_to_num);
__init.mbhc_bias = Some(wcd939x_mbhc_mbhc_bias_control);
__init.set_btn_thr = Some(wcd939x_mbhc_program_btn_thr);
__init.lock_sleep = Some(wcd939x_mbhc_lock_sleep);
__init.register_notifier = Some(wcd939x_mbhc_register_notifier);
__init.micbias_enable_status = Some(wcd939x_mbhc_micb_en_status);
__init.hph_pa_on_status = Some(wcd939x_mbhc_hph_pa_on_status);
__init.hph_pull_up_control_v2 = Some(wcd939x_mbhc_hph_l_pull_up_control);
__init.mbhc_micbias_control = Some(wcd939x_mbhc_request_micbias);
__init.mbhc_micb_ramp_control = Some(wcd939x_mbhc_micb_ramp_control);
__init.get_hwdep_fw_cal = Some(wcd939x_get_hwdep_fw_cal);
__init.mbhc_micb_ctrl_thr_mic = Some(wcd939x_mbhc_micb_ctrl_threshold_mic);
__init.compute_impedance = Some(wcd939x_wcd_mbhc_calc_impedance);
__init.mbhc_gnd_det_ctrl = Some(wcd939x_mbhc_gnd_det_ctrl);
__init.hph_pull_down_ctrl = Some(wcd939x_mbhc_hph_pull_down_ctrl);
__init.mbhc_moisture_config = Some(wcd939x_mbhc_moisture_config);
__init.mbhc_get_moisture_status = Some(wcd939x_mbhc_get_moisture_status);
__init.mbhc_moisture_polling_ctrl = Some(wcd939x_mbhc_moisture_polling_ctrl);
__init.mbhc_moisture_detect_en = Some(wcd939x_mbhc_moisture_detect_en);
__init.bcs_enable = Some(wcd939x_mbhc_bcs_enable);
__init.surge_reset_routine = Some(wcd939x_surge_reset_routine);
__init.zdet_leakage_resistance = Some(wcd939x_mbhc_zdet_leakage_resistance);
__init } };
}
use __globals::zdet_dnl_table;
use __globals::wcd_mbhc_registers;
use __globals::intr_ids;
use __globals::usbcss_sysfs_files;
use __globals::mbhc_cb;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_mbhc_get_impedance: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_mbhc_get_impedance ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_mbhc_hs_detect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_mbhc_hs_detect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_mbhc_hs_detect_exit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_mbhc_hs_detect_exit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_mbhc_ssr_down: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_mbhc_ssr_down ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_mbhc_post_ssr_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_mbhc_post_ssr_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_mbhc_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_mbhc_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wcd939x_mbhc_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wcd939x_mbhc_deinit ; .previous");

// source line 242
unsafe extern "C" fn wcd939x_mbhc_request_irq(mut component: *mut snd_soc_component, mut irq: i32, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut name: *const u8, mut data: *mut core::ffi::c_void) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd939x_priv);
    return wcd_request_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), irq, name, handler, data);
}

// source line 251
unsafe extern "C" fn wcd939x_mbhc_irq_control(mut component: *mut snd_soc_component, mut irq: i32, mut enable: bool) {
    let mut wcd939x: *mut wcd939x_priv = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd939x_priv);
    if enable {
        wcd_enable_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), irq);
    } else {
        wcd_disable_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), irq);
    }
}

// source line 262
unsafe extern "C" fn wcd939x_mbhc_free_irq(mut component: *mut snd_soc_component, mut irq: i32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd939x_priv);
    wcd_free_irq((((&raw mut (*(wcd939x)).irq_info)) as *mut wcd_irq_info), irq, data);
    return (0 as i32);
}

// source line 272
unsafe extern "C" fn wcd939x_mbhc_clk_setup(mut component: *mut snd_soc_component, mut enable: bool) {
    if enable {
        snd_soc_component_update_bits(component, (((12576 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((12576 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
    }
}

// source line 283
unsafe extern "C" fn wcd939x_mbhc_btn_to_num(mut component: *mut snd_soc_component) -> i32 {
    return ((((snd_soc_component_read(component, (((12313 as i32)) as u32))) & ((((7 as i32)) as u32)))) as i32);
}

// source line 288
unsafe extern "C" fn wcd939x_mbhc_mbhc_bias_control(mut component: *mut snd_soc_component, mut enable: bool) {
    if enable {
        snd_soc_component_update_bits(component, (((12309 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((12309 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    }
}

// source line 299
unsafe extern "C" fn wcd939x_mbhc_program_btn_thr(mut component: *mut snd_soc_component, mut btn_low: *mut i16, mut btn_high: *mut i16, mut num_btn: i32, mut is_micbias: bool) {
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
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_mbhc_program_btn_thr\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: invalid number of buttons: %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_program_btn_thr\0".as_ptr()) as *const u8), num_btn);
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

// source line 321
unsafe extern "C" fn wcd939x_mbhc_lock_sleep(mut mbhc: *mut wcd_mbhc, mut lock: bool) -> bool {
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    let mut wcd939x: *mut wcd939x_priv = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd939x_priv);
    (((*(wcd939x)).wakeup).unwrap_unchecked())(((wcd939x) as *mut core::ffi::c_void), lock);
    return ((1 as i32)) != 0;
}

// source line 331
unsafe extern "C" fn wcd939x_mbhc_register_notifier(mut mbhc: *mut wcd_mbhc, mut nblock: *mut notifier_block, mut enable: bool) -> i32 {
    let mut wcd939x_mbhc: *mut wcd939x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_mbhc);
    wcd939x_mbhc = { {
}
(((((((mbhc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wcd939x_mbhc) };
    if enable {
        return blocking_notifier_chain_register((((&raw mut (*(wcd939x_mbhc)).notifier)) as *mut blocking_notifier_head), nblock);
    } else {
        return blocking_notifier_chain_unregister((((&raw mut (*(wcd939x_mbhc)).notifier)) as *mut blocking_notifier_head), nblock);
    }
    0 as i32
}

// source line 347
unsafe extern "C" fn wcd939x_mbhc_micb_en_status(mut mbhc: *mut wcd_mbhc, mut micb_num: i32) -> bool {
    let mut val: u8 = (0 as u8);
    if ((micb_num) == ((2 as i32))) {
        val = ((((((snd_soc_component_read((*(mbhc)).component, (((12323 as i32)) as u32))) & ((((192 as i32)) as u32)))) >> (((6 as i32)) as u32))) as u8);
        if ((((val) as i32)) == ((1 as i32))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 361
unsafe extern "C" fn wcd939x_mbhc_hph_pa_on_status(mut component: *mut snd_soc_component) -> bool {
    return ((if (((snd_soc_component_read(component, (((12297 as i32)) as u32))) & ((((192 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 367
unsafe extern "C" fn wcd939x_mbhc_hph_l_pull_up_control(mut component: *mut snd_soc_component, mut pull_up_cur: i32) {
    if ((((((pull_up_cur) > ((24 as i32)))) || (((pull_up_cur) < ((0 as i32)))))) || (((pull_up_cur) == (((-1i128) as i32))))) {
        pull_up_cur = (8 as i32);
    }
    {  };
    snd_soc_component_update_bits(component, (((12721 as i32)) as u32), (((31 as i32)) as u32), ((pull_up_cur) as u32));
}

// source line 384
unsafe extern "C" fn wcd939x_mbhc_request_micbias(mut component: *mut snd_soc_component, mut micb_num: i32, mut req: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = wcd939x_micbias_control(component, micb_num, req, ((0 as i32)) != 0);
    return ret;
}

// source line 394
unsafe extern "C" fn wcd939x_mbhc_micb_ramp_control(mut component: *mut snd_soc_component, mut enable: bool) {
    if enable {
        snd_soc_component_update_bits(component, (((12324 as i32)) as u32), (((28 as i32)) as u32), (((12 as i32)) as u32));
        snd_soc_component_update_bits(component, (((12324 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((12324 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((12324 as i32)) as u32), (((28 as i32)) as u32), (0 as u32));
    }
}

// source line 410
unsafe extern "C" fn wcd939x_get_hwdep_fw_cal(mut mbhc: *mut wcd_mbhc, mut r#type: u32) -> *mut firmware_cal {
    let mut wcd939x_mbhc: *mut wcd939x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_mbhc);
    let mut hwdep_cal: *mut firmware_cal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware_cal);
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    wcd939x_mbhc = { {
}
(((((((mbhc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wcd939x_mbhc) };
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_get_hwdep_fw_cal\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: NULL component pointer\n\0".as_ptr()) as *const u8), ((b"wcd939x_get_hwdep_fw_cal\0".as_ptr()) as *const u8)) };
}
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware_cal);
    }
    hwdep_cal = wcdcal_get_fw_cal((*(wcd939x_mbhc)).fw_data, r#type);
    if (!(!(hwdep_cal).is_null())) {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_get_hwdep_fw_cal\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: cal not sent by %d\n\0".as_ptr()) as *const u8), ((b"wcd939x_get_hwdep_fw_cal\0".as_ptr()) as *const u8), r#type);
 };
        }
    }
    return hwdep_cal;
}

// source line 431
unsafe extern "C" fn wcd939x_mbhc_micb_ctrl_threshold_mic(mut component: *mut snd_soc_component, mut micb_num: i32, mut req_en: bool) -> i32 {
    let mut pdata: *mut wcd939x_pdata = ((dev_get_platdata((((*(component)).dev) as *const device))) as *mut wcd939x_pdata);
    let mut rc: i32 = 0 as i32;
    let mut micb_mv: i32 = 0 as i32;
    if ((micb_num) != ((2 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(pdata)).micbias).micb2_mv) >= ((((2700 as i32)) as u32))) {
        return (0 as i32);
    }
    micb_mv = (((if (((req_en) as i32)) != 0 { (((2700 as i32)) as u32) } else { ((*(pdata)).micbias).micb2_mv })) as i32);
    rc = wcd939x_mbhc_micb_adjust_voltage(component, micb_mv, (2 as i32));
    return rc;
}

// source line 455
#[inline(always)]
unsafe extern "C" fn wcd939x_mbhc_get_result_params(mut wcd939x: *mut wcd939x_priv, mut d1_a: *mut i16, mut noff: u16, mut zdet: *mut i32) {
    let mut i: i32 = 0 as i32;
    let mut val: i32 = 0 as i32;
    let mut val1: i32 = 0 as i32;
    let mut c1: i16 = 0 as i16;
    let mut x1: i32 = 0 as i32;
    let mut d1: i32 = 0 as i32;
    let mut denom: i32 = 0 as i32;
    let mut minCode_param: [i32; 8] = core::mem::zeroed::<[i32; 8]>();
    let mut wcd939x_mbhc: *mut wcd939x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_mbhc);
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
        wcd939x_mbhc = (*(wcd939x)).mbhc;
        regmap_update_bits((*(wcd939x)).regmap, (((12310 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((900 as i32)))) { break '__kf_loop_1; }
                regmap_read((*(wcd939x)).regmap, (((12312 as i32)) as u32), (((((&raw mut (val))) as *mut i32)) as *mut u32));
                if (((val) & ((128 as i32)))) != 0 {
                    break '__kf_loop_1;
                }
            }
        }
        val = ((val) << (((8 as i32)) as u32));
        regmap_read((*(wcd939x)).regmap, (((12311 as i32)) as u32), (((((&raw mut (val1))) as *mut i32)) as *mut u32));
        { let __old = val; let __nv = (__old | (val1)); val = __nv; __nv };
        (*(wcd939x_mbhc)).rdown_prev_iter = val;
        regmap_update_bits((*(wcd939x)).regmap, (((12310 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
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
            (*(zdet)) = { let __a: i32 = (1096704000 as i32); let __b: i32 = denom; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        } else {
            if ((x1) < ((*((((&raw mut (minCode_param))) as *mut i32)).wrapping_offset((noff) as isize)))) {
                (*(zdet)) = (268435454 as i32);
            }
        }
        {  };
    } // label: ramp_down
    i = (0 as i32);
    (*(wcd939x_mbhc)).rdown_timer_complete = ((0 as i32)) != 0;
    mod_timer((((&raw mut (*(wcd939x_mbhc)).rdown_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((100 as i32)) as u32)))));
    '__kf_loop_2: while (x1) != 0 {
        regmap_read((*(wcd939x)).regmap, (((12311 as i32)) as u32), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        regmap_read((*(wcd939x)).regmap, (((12312 as i32)) as u32), (((((&raw mut (val1))) as *mut i32)) as *mut u32));
        val = ((val) << (((8 as i32)) as u32));
        { let __old = val; let __nv = (__old | (val1)); val = __nv; __nv };
        x1 = ((val) & ((16383 as i32)));
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        if ((i) == ((900 as i32))) {
            break '__kf_loop_2;
        }
        if ((((((*(wcd939x_mbhc)).rdown_timer_complete) as i32)) != 0) && ((((*(wcd939x_mbhc)).rdown_prev_iter) == (val)))) {
            break '__kf_loop_2;
        }
        (*(wcd939x_mbhc)).rdown_prev_iter = val;
    }
    timer_delete((((&raw mut (*(wcd939x_mbhc)).rdown_timer)) as *mut timer_list));
}

// source line 523
unsafe extern "C" fn wcd939x_mbhc_zdet_ramp(mut component: *mut snd_soc_component, mut zdet_param: *mut wcd939x_mbhc_zdet_param, mut zl: *mut i32, mut zr: *mut i32, mut d1_a: *mut i16) {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut zdet: i32 = 0 as i32;
    '__lbl_z_right: {
        wcd939x = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd939x_priv);
        zdet = (0 as i32);
        snd_soc_component_update_bits(component, (((12579 as i32)) as u32), (((240 as i32)) as u32), (((((128 as i32)) | ((((((*(zdet_param)).ldo_ctl) as i32)) << (((4 as i32)) as u32))))) as u32));
        snd_soc_component_update_bits(component, (((12319 as i32)) as u32), (((252 as i32)) as u32), (((*(zdet_param)).btn5) as u32));
        snd_soc_component_update_bits(component, (((12320 as i32)) as u32), (((252 as i32)) as u32), (((*(zdet_param)).btn6) as u32));
        snd_soc_component_update_bits(component, (((12321 as i32)) as u32), (((252 as i32)) as u32), (((*(zdet_param)).btn7) as u32));
        snd_soc_component_update_bits(component, (((12579 as i32)) as u32), (((15 as i32)) as u32), (((*(zdet_param)).noff) as u32));
        snd_soc_component_update_bits(component, (((12580 as i32)) as u32), (((15 as i32)) as u32), (((*(zdet_param)).nshift) as u32));
        snd_soc_component_update_bits(component, (((12580 as i32)) as u32), (((112 as i32)) as u32), (((96 as i32)) as u32));
        if (!(!(zl).is_null())) {
            break '__lbl_z_right;
        }
        regmap_update_bits((*(wcd939x)).regmap, (((12310 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
        {  };
        wcd939x_mbhc_get_result_params(wcd939x, d1_a, (*(zdet_param)).noff, (((&raw mut (zdet))) as *mut i32));
        regmap_update_bits((*(wcd939x)).regmap, (((12310 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
        (*(zl)) = zdet;
    } // label: z_right
    if (!(!(zr).is_null())) {
        return;
    }
    regmap_update_bits((*(wcd939x)).regmap, (((12310 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
    {  };
    wcd939x_mbhc_get_result_params(wcd939x, d1_a, (*(zdet_param)).noff, (((&raw mut (zdet))) as *mut i32));
    regmap_update_bits((*(wcd939x)).regmap, (((12310 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
    (*(zr)) = zdet;
}

// source line 573
#[inline(always)]
unsafe extern "C" fn wcd939x_wcd_mbhc_qfuse_cal(mut component: *mut snd_soc_component, mut z_val: *mut i32, mut flag_l_r: i32) {
    let mut q1: i16 = 0 as i16;
    let mut q1_cal: i32 = 0 as i32;
    q1 = ((snd_soc_component_read(component, (((((13509 as i32)).wrapping_add(flag_l_r))) as u32))) as i16);
    if (((((q1) as i32)) & ((128 as i32)))) != 0 {
        q1_cal = (((10000 as i32)).wrapping_sub(((((((q1) as i32)) & ((127 as i32)))).wrapping_mul((10 as i32)))));
    } else {
        q1_cal = (((10000 as i32)).wrapping_add(((((q1) as i32)).wrapping_mul((10 as i32)))));
    }
    if ((q1_cal) > ((0 as i32))) {
        if (((*(z_val))) < ((200000 as i32))) {
            (*(z_val)) = { let __a: i32 = (((*(z_val))).wrapping_mul((10000 as i32))); let __b: i32 = q1_cal; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        } else {
            if (((*(z_val))) < ((2000000 as i32))) {
                (*(z_val)) = (({ let __a: i32 = (((*(z_val))).wrapping_mul((1000 as i32))); let __b: i32 = q1_cal; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((10 as i32)));
            } else {
                if (((*(z_val))) < ((20000000 as i32))) {
                    (*(z_val)) = (({ let __a: i32 = (((*(z_val))).wrapping_mul((100 as i32))); let __b: i32 = q1_cal; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((100 as i32)));
                }
            }
        }
    }
}

// source line 597
unsafe extern "C" fn rdown_timer_callback(mut timer: *mut timer_list) {
    let mut wcd939x_mbhc: *mut wcd939x_mbhc = { {
}
(((((((timer) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((872 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wcd939x_mbhc) };
    (*(wcd939x_mbhc)).rdown_timer_complete = ((1 as i32)) != 0;
}

// source line 604
unsafe extern "C" fn update_hd2_codes(mut regmap: *mut regmap, mut r_gnd_res_tot_mohms: u32, mut r_load_eff_mohms: u32) {
    let mut hd2_delta: u64 = (0 as u64);
    if (!(!(regmap).is_null())) {
        return;
    }
    hd2_delta = { let __a: u64 = (((((((4201025 as i32)) as u64)).wrapping_mul(((r_gnd_res_tot_mohms) as u64)))).wrapping_add((((65536 as u64)).wrapping_mul((({ let __a: u32 = ((r_gnd_res_tot_mohms).wrapping_add(r_load_eff_mohms)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64))))); let __b: u64 = (((65536 as u64)).wrapping_mul(((((r_gnd_res_tot_mohms).wrapping_add(r_load_eff_mohms))) as u64))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((hd2_delta) >= ((((29 as i32)) as u64))) {
        regmap_update_bits(regmap, (((12608 as i32)) as u32), (((31 as i32)) as u32), (0 as u32));
        regmap_update_bits(regmap, (((12609 as i32)) as u32), (((31 as i32)) as u32), (0 as u32));
    } else {
        regmap_update_bits(regmap, (((12608 as i32)) as u32), (((31 as i32)) as u32), (((((((29 as i32)) as u64)).wrapping_sub(hd2_delta))) as u32));
        regmap_update_bits(regmap, (((12609 as i32)) as u32), (((31 as i32)) as u32), (((((((29 as i32)) as u64)).wrapping_sub(hd2_delta))) as u32));
    }
}

// source line 624
unsafe extern "C" fn get_xtalk_scale(mut gain: u32) -> u8 {
    let mut i: u8 = 0 as u8;
    let mut target: i32 = 0 as i32;
    let mut residue: i32 = 0 as i32;
    if ((gain) == ((0 as u32))) {
        return (((31 as i32)) as u8);
    }
    target = (({ let __a: u64 = (65536 as u64); let __b: u64 = ((((gain) as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    residue = target;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) <= ((31 as i32)))) { break '__kf_loop_1; }
            residue = ((target).wrapping_sub((((1 as i32)) << ((((((i) as u32)) as i32)) as u32))));
            if ((residue) < ((0 as i32))) {
                return i;
            }
        }
    }
    return (((31 as i32)) as u8);
}

// source line 643
unsafe extern "C" fn get_xtalk_alpha(mut gain: u32, mut scale: u8) -> u8 {
    let mut two_exp_scale: u32 = 0 as u32;
    let mut round_offset: u32 = 0 as u32;
    let mut alpha: u32 = 0 as u32;
    if ((gain) == ((0 as u32))) {
        return (0 as u8);
    }
    two_exp_scale = (((((1 as i32)) << ((((scale) as u32)) as u32))) as u32);
    round_offset = (((32768 as u64)) as u32);
    alpha = (({ let __a: u64 = ((((((((((gain).wrapping_mul(two_exp_scale))) as u64)).wrapping_sub((65536 as u64)))).wrapping_mul((((255 as i32)) as u64)))).wrapping_add(((round_offset) as u64))); let __b: u64 = (65536 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    return (((if ((alpha) <= ((((255 as i32)) as u32))) { ((((alpha) as u8)) as i32) } else { (255 as i32) })) as u8);
}

// source line 657
unsafe extern "C" fn update_xtalk_scale_and_alpha(mut wcd939x: *mut wcd939x_priv) {
    let mut r_gnd_res_tot_mohms: u32 = (0 as u32);
    let mut r_gnd_int_fet_mohms: u32 = (0 as u32);
    let mut r_gnd_par_route1_mohms: u32 = (0 as u32);
    let mut xtalk_gain_l: u32 = (0 as u32);
    let mut xtalk_gain_r: u32 = (0 as u32);
    let mut r_load_eff_mohms: u32 = (0 as u32);
    let mut xtalk_gain_denom_l: u32 = (0 as u32);
    let mut xtalk_gain_denom_r: u32 = (0 as u32);
    let mut r7: u32 = (0 as u32);
    let mut pdata: *mut wcd939x_pdata = ((dev_get_platdata((((*(wcd939x)).dev) as *const device))) as *mut wcd939x_pdata);
    if (((!(!(pdata).is_null()))) || ((((((*(pdata)).usbcss_hs).xtalk).xtalk_config) == ((0 as u32))))) {
        return;
    }
    (((*(pdata)).usbcss_hs).xtalk).scale_l = (((31 as i32)) as u8);
    (((*(pdata)).usbcss_hs).xtalk).alpha_l = (0 as u8);
    (((*(pdata)).usbcss_hs).xtalk).scale_r = (((31 as i32)) as u8);
    (((*(pdata)).usbcss_hs).xtalk).alpha_r = (0 as u8);
    if ((wcd_usbss_get_sbu_switch_orientation()) == ((((2 as i32)) as u32))) {
        r_gnd_res_tot_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu2).r_gnd_res_tot_mohms;
        r_gnd_int_fet_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu2).r_gnd_int_fet_mohms;
        r_gnd_par_route1_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu2).r_gnd_par_route1_mohms;
        r7 = ((((*(pdata)).usbcss_hs).gnd).sbu2).r7;
    } else {
        if ((wcd_usbss_get_sbu_switch_orientation()) == ((((1 as i32)) as u32))) {
            r_gnd_res_tot_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu1).r_gnd_res_tot_mohms;
            r_gnd_int_fet_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu1).r_gnd_int_fet_mohms;
            r_gnd_par_route1_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu1).r_gnd_par_route1_mohms;
            r7 = ((((*(pdata)).usbcss_hs).gnd).sbu1).r7;
        } else {
            {  };
            return;
        }
    }
    r_load_eff_mohms = { let __a: u32 = ((((((*(pdata)).usbcss_hs).aud).l).r_load_eff_mohms).wrapping_add(((((*(pdata)).usbcss_hs).aud).r).r_load_eff_mohms)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (((((*(pdata)).usbcss_hs).xtalk).xtalk_config) == ((((2 as i32)) as u32))) {
        update_hd2_codes((*(wcd939x)).regmap, r_gnd_res_tot_mohms, r_load_eff_mohms);
    }
    xtalk_gain_denom_l = ((((((((((*(pdata)).usbcss_hs).aud).l).zval).wrapping_sub(r_gnd_int_fet_mohms))).wrapping_sub(r_gnd_par_route1_mohms))).wrapping_add(((((*(pdata)).usbcss_hs).aud).l).r1));
    if ((xtalk_gain_denom_l) == ((0 as u32))) {
        {  };
    } else {
        xtalk_gain_l = (({ let __a: u64 = (((65536 as u64)).wrapping_mul((((((*(pdata)).usbcss_hs).gnd).r_common_gnd_mohms) as u64))); let __b: u64 = ((xtalk_gain_denom_l) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        (((*(pdata)).usbcss_hs).xtalk).scale_l = get_xtalk_scale(xtalk_gain_l);
        (((*(pdata)).usbcss_hs).xtalk).alpha_l = get_xtalk_alpha(xtalk_gain_l, (((*(pdata)).usbcss_hs).xtalk).scale_l);
    }
    xtalk_gain_denom_r = ((((((((((*(pdata)).usbcss_hs).aud).r).zval).wrapping_sub(r_gnd_int_fet_mohms))).wrapping_sub(r_gnd_par_route1_mohms))).wrapping_add(((((*(pdata)).usbcss_hs).aud).r).r1));
    if ((xtalk_gain_denom_r) == ((0 as u32))) {
        {  };
    } else {
        xtalk_gain_r = (({ let __a: u64 = (((65536 as u64)).wrapping_mul((((((*(pdata)).usbcss_hs).gnd).r_common_gnd_mohms) as u64))); let __b: u64 = ((xtalk_gain_denom_r) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        (((*(pdata)).usbcss_hs).xtalk).scale_r = get_xtalk_scale(xtalk_gain_r);
        (((*(pdata)).usbcss_hs).xtalk).alpha_r = get_xtalk_alpha(xtalk_gain_r, (((*(pdata)).usbcss_hs).xtalk).scale_r);
    }
    {  };
    {  };
    {  };
}

// source line 745
unsafe extern "C" fn update_ext_fet_res(mut pdata: *mut wcd939x_pdata, mut r_aud_ext_fet_mohms: u32, mut r_gnd_ext_fet_mohms: u32) {
    if (!(!(pdata).is_null())) {
        return;
    }
    (((*(pdata)).usbcss_hs).gnd).r_gnd_ext_fet_mohms = (if ((r_gnd_ext_fet_mohms) > ((((20000 as i32)) as u32))) { (((20000 as i32)) as u32) } else { r_gnd_ext_fet_mohms });
    ((((*(pdata)).usbcss_hs).aud).l).r_aud_ext_fet_mohms = (if ((r_aud_ext_fet_mohms) > ((((20000 as i32)) as u32))) { (((20000 as i32)) as u32) } else { r_aud_ext_fet_mohms });
    ((((*(pdata)).usbcss_hs).aud).r).r_aud_ext_fet_mohms = ((((*(pdata)).usbcss_hs).aud).l).r_aud_ext_fet_mohms;
    ((((*(pdata)).usbcss_hs).gnd).sbu1).r_gnd_res_tot_mohms = get_r_gnd_res_tot_mohms(((((*(pdata)).usbcss_hs).gnd).sbu1).r_gnd_int_fet_mohms, (((*(pdata)).usbcss_hs).gnd).r_gnd_ext_fet_mohms, ((((*(pdata)).usbcss_hs).gnd).sbu1).r_gnd_par_tot_mohms);
    ((((*(pdata)).usbcss_hs).gnd).sbu2).r_gnd_res_tot_mohms = get_r_gnd_res_tot_mohms(((((*(pdata)).usbcss_hs).gnd).sbu2).r_gnd_int_fet_mohms, (((*(pdata)).usbcss_hs).gnd).r_gnd_ext_fet_mohms, ((((*(pdata)).usbcss_hs).gnd).sbu2).r_gnd_par_tot_mohms);
    ((((*(pdata)).usbcss_hs).aud).l).r_aud_res_tot_mohms = get_r_aud_res_tot_mohms(((((*(pdata)).usbcss_hs).aud).l).r_aud_int_fet_mohms, ((((*(pdata)).usbcss_hs).aud).l).r_aud_ext_fet_mohms, ((((*(pdata)).usbcss_hs).aud).l).r_load_eff_mohms);
    ((((*(pdata)).usbcss_hs).aud).r).r_aud_res_tot_mohms = get_r_aud_res_tot_mohms(((((*(pdata)).usbcss_hs).aud).r).r_aud_int_fet_mohms, ((((*(pdata)).usbcss_hs).aud).r).r_aud_ext_fet_mohms, ((((*(pdata)).usbcss_hs).aud).r).r_load_eff_mohms);
}

// source line 778
unsafe extern "C" fn get_linearizer_taps(mut pdata: *mut wcd939x_pdata, mut aud_tap: *mut u32) {
    let mut r_gnd_res_tot_mohms: u32 = 0 as u32;
    let mut r_gnd_int_fet_mohms: u32 = 0 as u32;
    let mut r_gnd_par_tot_mohms: u32 = 0 as u32;
    let mut v_aud1: u32 = 0 as u32;
    let mut v_aud2: u32 = 0 as u32;
    let mut aud_denom: u32 = 0 as u32;
    let mut r_load_eff_mohms: u32 = 0 as u32;
    let mut r3: u32 = 0 as u32;
    let mut r_aud_ext_fet_mohms: u32 = 0 as u32;
    let mut r_aud_int_fet_mohms: u32 = 0 as u32;
    '__lbl_err_data: {
        r_gnd_res_tot_mohms = (0 as u32);
        r_gnd_int_fet_mohms = (0 as u32);
        r_gnd_par_tot_mohms = (0 as u32);
        v_aud1 = (0 as u32);
        v_aud2 = (0 as u32);
        aud_denom = (0 as u32);
        r_load_eff_mohms = (0 as u32);
        r3 = (0 as u32);
        r_aud_ext_fet_mohms = (0 as u32);
        r_aud_int_fet_mohms = (0 as u32);
        if (!(!(pdata).is_null())) {
            break '__lbl_err_data;
        }
        if ((wcd_usbss_get_sbu_switch_orientation()) == ((((2 as i32)) as u32))) {
            r_gnd_res_tot_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu2).r_gnd_res_tot_mohms;
            r_gnd_int_fet_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu2).r_gnd_int_fet_mohms;
        } else {
            if ((wcd_usbss_get_sbu_switch_orientation()) == ((((1 as i32)) as u32))) {
                r_gnd_res_tot_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu1).r_gnd_res_tot_mohms;
                r_gnd_int_fet_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu1).r_gnd_int_fet_mohms;
            } else {
                break '__lbl_err_data;
            }
        }
        r_load_eff_mohms = { let __a: u32 = ((((((*(pdata)).usbcss_hs).aud).l).r_load_eff_mohms).wrapping_add(((((*(pdata)).usbcss_hs).aud).r).r_load_eff_mohms)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        r3 = { let __a: u32 = ((((((*(pdata)).usbcss_hs).aud).l).r3).wrapping_add(((((*(pdata)).usbcss_hs).aud).r).r3)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        r_aud_ext_fet_mohms = { let __a: u32 = ((((((*(pdata)).usbcss_hs).aud).l).r_aud_ext_fet_mohms).wrapping_add(((((*(pdata)).usbcss_hs).aud).l).r_aud_ext_fet_mohms)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        r_aud_int_fet_mohms = { let __a: u32 = ((((((*(pdata)).usbcss_hs).aud).l).r_aud_int_fet_mohms).wrapping_add(((((*(pdata)).usbcss_hs).aud).l).r_aud_int_fet_mohms)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        aud_denom = (((((4096 as u64)).wrapping_add({ let __a: u64 = (((4096 as u64)).wrapping_mul((((((*(pdata)).usbcss_hs).aud).k_aud_times_100) as u64))); let __b: u64 = (((100 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u32);
        v_aud2 = ((((((((r_load_eff_mohms).wrapping_sub(r3))).wrapping_add(r_gnd_int_fet_mohms))).wrapping_add((((*(pdata)).usbcss_hs).gnd).r_gnd_ext_fet_mohms))).wrapping_add(r_gnd_par_tot_mohms));
        v_aud1 = ((v_aud2).wrapping_add(r_aud_ext_fet_mohms));
        v_aud1 = (({ let __a: u64 = (((4096 as u64)).wrapping_mul(((v_aud1) as u64))); let __b: u64 = ((((v_aud1).wrapping_add(r_aud_int_fet_mohms))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        v_aud2 = (({ let __a: u64 = (((4096 as u64)).wrapping_mul(((v_aud2) as u64))); let __b: u64 = ((((((v_aud2).wrapping_add(r_aud_ext_fet_mohms))).wrapping_add(r_aud_int_fet_mohms))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        (*(aud_tap)) = (((((({ let __a: u32 = (((((((((1000 as i32)) as u32)).wrapping_mul(v_aud1))).wrapping_add((((((((10 as i32)).wrapping_mul((((*(pdata)).usbcss_hs).aud).k_aud_times_100))) as u32)).wrapping_mul(v_aud2))))).wrapping_add({ let __a: u32 = aud_denom; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })); let __b: u32 = aud_denom; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32)).wrapping_add((((*(pdata)).usbcss_hs).aud).aud_tap_offset))) as u32);
        if (((*(aud_tap))) > ((((1023 as i32)) as u32))) {
            (*(aud_tap)) = (((1023 as i32)) as u32);
        } else {
            if (((*(aud_tap))) < ((0 as u32))) {
                (*(aud_tap)) = (0 as u32);
            }
        }
        return;
    } // label: err_data
    (*(aud_tap)) = (((232 as i32)) as u32);
}

// source line 832
unsafe extern "C" fn interpolate_zdet_val(mut z: *mut u32, mut z_meas_bias_removed: i64, mut z_val_slope_corrected: i64, mut lb: i32, mut flag_se_diff: i32) {
    let mut lb_to_z: i64 = 0 as i64;
    let mut lb_to_ub: i64 = 0 as i64;
    let mut z_to_ub: i64 = 0 as i64;
    let mut lb_corr: i64 = 0 as i64;
    let mut ub_corr: i64 = 0 as i64;
    let mut z_interp: i64 = 0 as i64;
    '__lbl_apply_interpolated_bias: {
        lb_to_z = (0 as i64);
        lb_to_ub = (0 as i64);
        z_to_ub = (0 as i64);
        lb_corr = (0 as i64);
        ub_corr = (0 as i64);
        z_interp = (0 as i64);
        if ((((((lb).wrapping_add((1 as i32)))) as u64)) >= ((30 as u64))) {
            z_interp = (((if (flag_se_diff) != 0 { ((((*((((&raw const (zdet_dnl_table))) as *const zdet_dnl_entry)).wrapping_offset((lb) as isize))).diff_corr_mohms) as i32) } else { ((((*((((&raw const (zdet_dnl_table))) as *const zdet_dnl_entry)).wrapping_offset((lb) as isize))).se_corr_mohms) as i32) })) as i64);
            break '__lbl_apply_interpolated_bias;
        }
        lb_to_ub = (((((1000 as i32)) as i64)).wrapping_mul(((((((((((*((((&raw const (zdet_dnl_table))) as *const zdet_dnl_entry)).wrapping_offset((((lb).wrapping_add((1 as i32)))) as isize))).base_val_ohms) as i32)).wrapping_sub(((((*((((&raw const (zdet_dnl_table))) as *const zdet_dnl_entry)).wrapping_offset((lb) as isize))).base_val_ohms) as i32)))) as u64)) as i64)));
        z_to_ub = (((((((1000 as i32)) as i64)).wrapping_mul(((((((*((((&raw const (zdet_dnl_table))) as *const zdet_dnl_entry)).wrapping_offset((((lb).wrapping_add((1 as i32)))) as isize))).base_val_ohms) as u64)) as i64)))).wrapping_sub(z_meas_bias_removed));
        lb_to_z = ((z_meas_bias_removed).wrapping_sub((((((1000 as i32)) as i64)).wrapping_mul(((((((*((((&raw const (zdet_dnl_table))) as *const zdet_dnl_entry)).wrapping_offset((lb) as isize))).base_val_ohms) as u64)) as i64)))));
        lb_corr = (((if (flag_se_diff) != 0 { ((((*((((&raw const (zdet_dnl_table))) as *const zdet_dnl_entry)).wrapping_offset((lb) as isize))).diff_corr_mohms) as i32) } else { ((((*((((&raw const (zdet_dnl_table))) as *const zdet_dnl_entry)).wrapping_offset((lb) as isize))).se_corr_mohms) as i32) })) as i64);
        ub_corr = (((if (flag_se_diff) != 0 { ((((*((((&raw const (zdet_dnl_table))) as *const zdet_dnl_entry)).wrapping_offset((((lb).wrapping_add((1 as i32)))) as isize))).diff_corr_mohms) as i32) } else { ((((*((((&raw const (zdet_dnl_table))) as *const zdet_dnl_entry)).wrapping_offset((((lb).wrapping_add((1 as i32)))) as isize))).se_corr_mohms) as i32) })) as i64);
        z_interp = { let __a: i64 = ((((lb_corr).wrapping_mul(z_to_ub))).wrapping_add(((ub_corr).wrapping_mul(lb_to_z)))); let __b: i64 = lb_to_ub; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    } // label: apply_interpolated_bias
    if ((z_interp) < (z_val_slope_corrected)) {
        (*(z)) = ((((((z_val_slope_corrected).wrapping_sub(z_interp))) as i32)) as u32);
    }
}

// source line 865
unsafe extern "C" fn get_lb_zdet_base_val_index(mut z_val: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((30 as u64)))) { break '__kf_loop_1; }
            if ((z_val) < ((((((1000 as i32)) as u32)).wrapping_mul(((((*((((&raw const (zdet_dnl_table))) as *const zdet_dnl_entry)).wrapping_offset((i) as isize))).base_val_ohms) as u32))))) {
                return ((i).wrapping_sub((1 as i32)));
            }
        }
    }
    return (((29 as u64)) as i32);
}

// source line 881
unsafe extern "C" fn apply_zdet_correction(mut z: *mut u32, mut flag_se_diff: i32, mut se_slope_factor_times_1000: u32, mut diff_slope_factor_times_1000: u32) {
    let mut z_val_slope_corrected: i64 = (0 as i64);
    let mut slope_corr: i64 = (0 as i64);
    let mut z_meas_bias_removed: u32 = (0 as u32);
    let mut lb: i32 = 0 as i32;
    slope_corr = (((if (flag_se_diff) != 0 { diff_slope_factor_times_1000 } else { se_slope_factor_times_1000 })) as i64);
    z_val_slope_corrected = (({ let __a: u64 = { let __a: u64 = (((((((((((*(z))) as u64)) as i64)) as u64)).wrapping_mul((65536 as u64)))).wrapping_mul(((slope_corr) as u64))); let __b: u64 = (((10000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u64 = (65536 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i64);
    z_meas_bias_removed = (if (flag_se_diff) != 0 { (((*(z))).wrapping_sub((((20000 as i32)) as u32))) } else { (((*(z))).wrapping_sub((((10000 as i32)) as u32))) });
    lb = get_lb_zdet_base_val_index(z_meas_bias_removed);
    interpolate_zdet_val(z, ((((z_meas_bias_removed) as u64)) as i64), z_val_slope_corrected, lb, flag_se_diff);
}

// source line 901
unsafe extern "C" fn get_r_common_gnd(mut wcd939x: *mut wcd939x_priv, mut r_gnd_res_tot_mohms: u32, mut r_gnd_int_fet_mohms: u32, mut r_gnd_par_route1_mohms: u32) {
    let mut r_common_gnd_mohms: u32 = (0 as u32);
    let mut r_accum: u32 = (0 as u32);
    let mut r_avg: u32 = (0 as u32);
    let mut i: u64 = 0 as u64;
    let mut pdata: *mut wcd939x_pdata = ((dev_get_platdata((((*(wcd939x)).dev) as *const device))) as *mut wcd939x_pdata);
    let mut index: u64 = ((((*(pdata)).usbcss_hs).gnd).r_cm_gnd_buffer).write_index;
    r_common_gnd_mohms = ((((r_gnd_res_tot_mohms).wrapping_sub(r_gnd_int_fet_mohms))).wrapping_sub(r_gnd_par_route1_mohms));
    {
        i = (0 as u64);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u64)))) { break '__kf_loop_1; }
            { let __old = r_accum; let __nv = __old.wrapping_add((*((((&raw mut ((((*(pdata)).usbcss_hs).gnd).r_cm_gnd_buffer).data)) as *mut u32)).wrapping_offset((i) as isize))); r_accum = __nv; __nv };
        }
    }
    r_avg = { let __a: u32 = r_accum; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((((r_common_gnd_mohms) > (((r_avg).wrapping_add((((*(pdata)).usbcss_hs).gnd).r_common_gnd_margin))))) || (((((r_avg) >= ((((*(pdata)).usbcss_hs).gnd).r_common_gnd_margin))) && (((r_common_gnd_mohms) < (((r_avg).wrapping_sub((((*(pdata)).usbcss_hs).gnd).r_common_gnd_margin)))))))) {
        {  };
        (((*(pdata)).usbcss_hs).gnd).r_common_gnd_mohms = r_avg;
        return;
    }
    (((*(pdata)).usbcss_hs).gnd).r_common_gnd_mohms = r_common_gnd_mohms;
    (*((((&raw mut ((((*(pdata)).usbcss_hs).gnd).r_cm_gnd_buffer).data)) as *mut u32)).wrapping_offset((index) as isize)) = r_common_gnd_mohms;
    ((((*(pdata)).usbcss_hs).gnd).r_cm_gnd_buffer).write_index = { let __a: u64 = ((index).wrapping_add((((1 as i32)) as u64))); let __b: u64 = (((4 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    {  };
}

// source line 965
unsafe extern "C" fn usbcss_sysfs_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut usbc_attr: *mut usbcss_hs_attr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut usbcss_hs_attr);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut pdata: *mut wcd939x_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    let mut usbcss_hs: *mut wcd939x_usbcss_hs_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_usbcss_hs_params);
    let mut val: i64 = 0 as i64;
    let mut rc: i32 = 0 as i32;
    let mut aud_tap: u32 = (0 as u32);
    let mut update_xtalk: bool = ((0 as i32)) != 0;
    let mut update_linearizer: bool = ((0 as i32)) != 0;
    usbc_attr = { {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut usbcss_hs_attr) };
    wcd939x = (*(usbc_attr)).r#priv;
    pdata = ((dev_get_platdata((((*(wcd939x)).dev) as *const device))) as *mut wcd939x_pdata);
    if (((!(!(wcd939x).is_null()))) || ((!(!(pdata).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    usbcss_hs = (((&raw mut (*(pdata)).usbcss_hs)) as *mut wcd939x_usbcss_hs_params);
    rc = kstrtol(buf, (0 as u32), (((&raw mut (val))) as *mut i64));
    if (rc) != 0 {
        return ((rc) as i64);
    }
    if ((strcmp(((*(attr)).attr).name, ((b"rdson_3p6v\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        if ((val) > ((((20000 as i32)) as i64))) {
            { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
            return ((count) as i64);
        }
        ((*(usbcss_hs)).gnd).rdson_3p6v_mohms = ((val) as u32);
        ((*(usbcss_hs)).gnd).gnd_ext_fet_delta_mohms = ((((((((*(usbcss_hs)).gnd).rdson_3p6v_mohms).wrapping_sub(((*(usbcss_hs)).gnd).rdson_mohms))) as i32)) as u32);
        update_linearizer = ((((*(usbcss_hs)).xtalk).xtalk_config) == ((((2 as i32)) as u32)));
    } else {
        if ((strcmp(((*(attr)).attr).name, ((b"rdson_6v\0".as_ptr()) as *const u8))) == ((0 as i32))) {
            if ((val) > ((((20000 as i32)) as i64))) {
                { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                return ((count) as i64);
            }
            ((*(usbcss_hs)).gnd).rdson_mohms = ((val) as u32);
            update_linearizer = ((((*(usbcss_hs)).xtalk).xtalk_config) == ((((2 as i32)) as u32)));
        } else {
            if ((strcmp(((*(attr)).attr).name, ((b"r1_l\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                if ((val) > ((((20000 as i32)) as i64))) {
                    { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                    return ((count) as i64);
                }
                (((*(usbcss_hs)).aud).l).r1 = ((val) as u32);
                update_xtalk = ((1 as i32)) != 0;
            } else {
                if ((strcmp(((*(attr)).attr).name, ((b"r1_r\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                    if ((val) > ((((20000 as i32)) as i64))) {
                        { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                        return ((count) as i64);
                    }
                    (((*(usbcss_hs)).aud).r).r1 = ((val) as u32);
                    update_xtalk = ((1 as i32)) != 0;
                } else {
                    if ((strcmp(((*(attr)).attr).name, ((b"r3_l\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                        if ((val) > ((((20000 as i32)) as i64))) {
                            { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                            return ((count) as i64);
                        }
                        (((*(usbcss_hs)).aud).l).r3 = ((val) as u32);
                        update_linearizer = ((1 as i32)) != 0;
                    } else {
                        if ((strcmp(((*(attr)).attr).name, ((b"r3_r\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                            if ((val) > ((((20000 as i32)) as i64))) {
                                { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                                return ((count) as i64);
                            }
                            (((*(usbcss_hs)).aud).r).r3 = ((val) as u32);
                            update_linearizer = ((1 as i32)) != 0;
                        } else {
                            if ((strcmp(((*(attr)).attr).name, ((b"r4_sbu1\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                if ((val) > ((((20000 as i32)) as i64))) {
                                    { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                                    return ((count) as i64);
                                }
                                (((*(usbcss_hs)).gnd).sbu1).r4 = ((val) as u32);
                                update_xtalk = ((1 as i32)) != 0;
                                update_linearizer = ((1 as i32)) != 0;
                            } else {
                                if ((strcmp(((*(attr)).attr).name, ((b"r4_sbu2\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                    if ((val) > ((((20000 as i32)) as i64))) {
                                        { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                                        return ((count) as i64);
                                    }
                                    (((*(usbcss_hs)).gnd).sbu2).r4 = ((val) as u32);
                                    update_xtalk = ((1 as i32)) != 0;
                                    update_linearizer = ((1 as i32)) != 0;
                                } else {
                                    if ((strcmp(((*(attr)).attr).name, ((b"r5_sbu1\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                        if ((val) > ((((20000 as i32)) as i64))) {
                                            { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                                            return ((count) as i64);
                                        }
                                        (((*(usbcss_hs)).gnd).sbu1).r5 = ((val) as u32);
                                        match ((((*(usbcss_hs)).xtalk).xtalk_config) as i128) {
                                            2 => '__kf_sw_1: {
                                                update_xtalk = ((1 as i32)) != 0;
                                                update_linearizer = ((1 as i32)) != 0;
                                                break '__kf_sw_1;
                                            },
                                            _ => '__kf_sw_1: {
                                                return ((count) as i64);
                                            },
                                        }
                                    } else {
                                        if ((strcmp(((*(attr)).attr).name, ((b"r5_sbu2\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                            if ((val) > ((((20000 as i32)) as i64))) {
                                                { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                                                return ((count) as i64);
                                            }
                                            (((*(usbcss_hs)).gnd).sbu2).r5 = ((val) as u32);
                                            match ((((*(usbcss_hs)).xtalk).xtalk_config) as i128) {
                                                2 => '__kf_sw_2: {
                                                    update_xtalk = ((1 as i32)) != 0;
                                                    update_linearizer = ((1 as i32)) != 0;
                                                    break '__kf_sw_2;
                                                },
                                                _ => '__kf_sw_2: {
                                                    return ((count) as i64);
                                                },
                                            }
                                        } else {
                                            if ((strcmp(((*(attr)).attr).name, ((b"r6_sbu1\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                if ((val) > ((((20000 as i32)) as i64))) {
                                                    { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                                                    return ((count) as i64);
                                                }
                                                (((*(usbcss_hs)).gnd).sbu1).r6 = ((val) as u32);
                                                match ((((*(usbcss_hs)).xtalk).xtalk_config) as i128) {
                                                    1 => '__kf_sw_3: {
                                                        update_xtalk = ((1 as i32)) != 0;
                                                        update_linearizer = ((1 as i32)) != 0;
                                                        break '__kf_sw_3;
                                                    },
                                                    _ => '__kf_sw_3: {
                                                        return ((count) as i64);
                                                    },
                                                }
                                            } else {
                                                if ((strcmp(((*(attr)).attr).name, ((b"r6_sbu2\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                    if ((val) > ((((20000 as i32)) as i64))) {
                                                        { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                                                        return ((count) as i64);
                                                    }
                                                    (((*(usbcss_hs)).gnd).sbu2).r6 = ((val) as u32);
                                                    match ((((*(usbcss_hs)).xtalk).xtalk_config) as i128) {
                                                        1 => '__kf_sw_4: {
                                                            update_xtalk = ((1 as i32)) != 0;
                                                            update_linearizer = ((1 as i32)) != 0;
                                                            break '__kf_sw_4;
                                                        },
                                                        _ => '__kf_sw_4: {
                                                            return ((count) as i64);
                                                        },
                                                    }
                                                } else {
                                                    if ((strcmp(((*(attr)).attr).name, ((b"r7_sbu1\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                        if ((val) > ((((20000 as i32)) as i64))) {
                                                            { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                                                            return ((count) as i64);
                                                        }
                                                        (((*(usbcss_hs)).gnd).sbu1).r7 = ((val) as u32);
                                                        match ((((*(usbcss_hs)).xtalk).xtalk_config) as i128) {
                                                            1 => '__kf_sw_5: {
                                                                update_xtalk = ((1 as i32)) != 0;
                                                                update_linearizer = ((1 as i32)) != 0;
                                                                break '__kf_sw_5;
                                                            },
                                                            _ => '__kf_sw_5: {
                                                                return ((count) as i64);
                                                            },
                                                        }
                                                    } else {
                                                        if ((strcmp(((*(attr)).attr).name, ((b"r7_sbu2\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                            if ((val) > ((((20000 as i32)) as i64))) {
                                                                { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                                                                return ((count) as i64);
                                                            }
                                                            (((*(usbcss_hs)).gnd).sbu2).r7 = ((val) as u32);
                                                            match ((((*(usbcss_hs)).xtalk).xtalk_config) as i128) {
                                                                1 => '__kf_sw_6: {
                                                                    update_xtalk = ((1 as i32)) != 0;
                                                                    update_linearizer = ((1 as i32)) != 0;
                                                                    break '__kf_sw_6;
                                                                },
                                                                _ => '__kf_sw_6: {
                                                                    return ((count) as i64);
                                                                },
                                                            }
                                                        } else {
                                                            if ((strcmp(((*(attr)).attr).name, ((b"r_common_gnd_offset\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                                if ((((val) < (((((20000 as i32)).wrapping_neg()) as i64)))) || (((val) > ((((20000 as i32)) as i64))))) {
                                                                    { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of bounds. Min: %d, Max: %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, ((20000 as i32)).wrapping_neg(), (20000 as i32));
 };
                                                                    return ((count) as i64);
                                                                }
                                                                ((*(usbcss_hs)).gnd).r_common_gnd_offset = ((val) as i32);
                                                                update_xtalk = ((1 as i32)) != 0;
                                                            } else {
                                                                if ((strcmp(((*(attr)).attr).name, ((b"rcom_margin\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                                    if ((val) > ((((20000 as i32)) as i64))) {
                                                                        { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                                                                        return ((count) as i64);
                                                                    }
                                                                    ((*(usbcss_hs)).gnd).r_common_gnd_margin = ((val) as u32);
                                                                } else {
                                                                    if ((strcmp(((*(attr)).attr).name, ((b"se_slope_factor_times_1000\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                                        if ((val) > ((((20000 as i32)) as i64))) {
                                                                            { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of HS impedance range %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (20000 as i32));
 };
                                                                            return ((count) as i64);
                                                                        }
                                                                        (*(usbcss_hs)).se_slope_factor_times_1000 = ((val) as u32);
                                                                    } else {
                                                                        if ((strcmp(((*(attr)).attr).name, ((b"diff_slope_factor_times_1000\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                                            if ((((val) > ((((10000 as i32)) as i64)))) || (((val) < ((((9800 as i32)) as i64))))) {
                                                                                { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of range of %d to %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, (9800 as i32), (10000 as i32));
 };
                                                                                return ((count) as i64);
                                                                            }
                                                                            (*(usbcss_hs)).diff_slope_factor_times_1000 = ((val) as u32);
                                                                        } else {
                                                                            if ((strcmp(((*(attr)).attr).name, ((b"lin_k_aud\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                                                if ((((val) < (((((90 as i32)).wrapping_neg()) as i64)))) || (((val) > ((((10000 as i32)) as i64))))) {
                                                                                    { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Value %ld out of bounds. Min: %d, Max: %d\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8), val, ((90 as i32)).wrapping_neg(), (10000 as i32));
 };
                                                                                    return ((count) as i64);
                                                                                }
                                                                                ((*(usbcss_hs)).aud).k_aud_times_100 = ((val) as i32);
                                                                                update_linearizer = ((1 as i32)) != 0;
                                                                            } else {
                                                                                if ((strcmp(((*(attr)).attr).name, ((b"xtalk_config\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                                                    (((*(pdata)).usbcss_hs).xtalk).xtalk_config = ((val) as u32);
                                                                                    update_xtalk = ((1 as i32)) != 0;
                                                                                    match ((val) as i128) {
                                                                                        0 => '__kf_sw_7: {
                                                                                            ((*(usbcss_hs)).xtalk).scale_l = (((31 as i32)) as u8);
                                                                                            ((*(usbcss_hs)).xtalk).scale_r = (((31 as i32)) as u8);
                                                                                            ((*(usbcss_hs)).xtalk).alpha_l = (0 as u8);
                                                                                            ((*(usbcss_hs)).xtalk).alpha_r = (0 as u8);
                                                                                            break '__kf_sw_7;
                                                                                        },
                                                                                        1 => '__kf_sw_7: {
                                                                                            update_linearizer = ((1 as i32)) != 0;
                                                                                            break '__kf_sw_7;
                                                                                        },
                                                                                        2 => '__kf_sw_7: {
                                                                                            update_linearizer = ((1 as i32)) != 0;
                                                                                            break '__kf_sw_7;
                                                                                        },
                                                                                        _ => '__kf_sw_7: {
                                                                                            return ((count) as i64);
                                                                                        },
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
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    match (((((*(pdata)).usbcss_hs).xtalk).xtalk_config) as i128) {
        0 | 1 => '__kf_sw_8: {
            (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route1_mohms = (((*(usbcss_hs)).gnd).sbu1).r7;
            (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route1_mohms = (((*(usbcss_hs)).gnd).sbu2).r7;
            (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route2_mohms = (((((*(usbcss_hs)).gnd).sbu1).r6).wrapping_add((((*(usbcss_hs)).gnd).sbu1).r4));
            (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route2_mohms = (((((*(usbcss_hs)).gnd).sbu2).r6).wrapping_add((((*(usbcss_hs)).gnd).sbu2).r4));
            break '__kf_sw_8;
        },
        2 => '__kf_sw_8: {
            (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route1_mohms = (((((*(usbcss_hs)).gnd).sbu1).r5).wrapping_add((((*(usbcss_hs)).gnd).sbu1).r4));
            (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route1_mohms = (((((*(usbcss_hs)).gnd).sbu2).r5).wrapping_add((((*(usbcss_hs)).gnd).sbu2).r4));
            (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route2_mohms = (((1 as i32)) as u32);
            (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route2_mohms = (((1 as i32)) as u32);
            break '__kf_sw_8;
        },
        _ => '__kf_sw_8: {
            return ((count) as i64);
        },
    }
    (((*(usbcss_hs)).gnd).sbu1).r_gnd_par_tot_mohms = (((((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route1_mohms).wrapping_add((((*(usbcss_hs)).gnd).sbu1).r_gnd_par_route2_mohms));
    (((*(usbcss_hs)).gnd).sbu2).r_gnd_par_tot_mohms = (((((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route1_mohms).wrapping_add((((*(usbcss_hs)).gnd).sbu2).r_gnd_par_route2_mohms));
    if update_xtalk {
        ((*(usbcss_hs)).gnd).r_common_gnd_mohms = (if ((((*(usbcss_hs)).gnd).r_common_gnd_offset) >= ((0 as i32))) { ((((*(usbcss_hs)).gnd).r_common_gnd_mohms).wrapping_add(((((*(usbcss_hs)).gnd).r_common_gnd_offset) as u32))) } else { ((((*(usbcss_hs)).gnd).r_common_gnd_mohms).wrapping_sub(((((((1 as i32)).wrapping_neg()).wrapping_mul(((*(usbcss_hs)).gnd).r_common_gnd_offset))) as u32))) });
        update_xtalk_scale_and_alpha(wcd939x);
        ((*(usbcss_hs)).gnd).r_common_gnd_mohms = (if ((((*(usbcss_hs)).gnd).r_common_gnd_offset) >= ((0 as i32))) { ((((*(usbcss_hs)).gnd).r_common_gnd_mohms).wrapping_sub(((((*(usbcss_hs)).gnd).r_common_gnd_offset) as u32))) } else { ((((*(usbcss_hs)).gnd).r_common_gnd_mohms).wrapping_add(((((((1 as i32)).wrapping_neg()).wrapping_mul(((*(usbcss_hs)).gnd).r_common_gnd_offset))) as u32))) });
        regmap_update_bits((*(wcd939x)).regmap, (((13601 as i32)) as u32), (((31 as i32)) as u32), (((((*(pdata)).usbcss_hs).xtalk).scale_l) as u32));
        regmap_update_bits((*(wcd939x)).regmap, (((13602 as i32)) as u32), (((255 as i32)) as u32), (((((*(pdata)).usbcss_hs).xtalk).alpha_l) as u32));
        regmap_update_bits((*(wcd939x)).regmap, (((13605 as i32)) as u32), (((31 as i32)) as u32), (((((*(pdata)).usbcss_hs).xtalk).scale_r) as u32));
        regmap_update_bits((*(wcd939x)).regmap, (((13606 as i32)) as u32), (((255 as i32)) as u32), (((((*(pdata)).usbcss_hs).xtalk).alpha_r) as u32));
        { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Updated xtalk thru sysfs\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8));
 };
        {  };
        {  };
    }
    if update_linearizer {
        get_linearizer_taps(pdata, (((&raw mut (aud_tap))) as *mut u32));
        wcd_usbss_set_linearizer_sw_tap(aud_tap, (0 as u32));
        { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Updated linearizer thru sysfs\n\0".as_ptr()) as *const u8), ((b"usbcss_sysfs_store\0".as_ptr()) as *const u8));
 };
        {  };
    }
    return ((count) as i64);
}

// source line 1317
unsafe extern "C" fn usbcss_sysfs_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut usbc_attr: *mut usbcss_hs_attr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut usbcss_hs_attr);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut pdata: *mut wcd939x_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    usbc_attr = { {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut usbcss_hs_attr) };
    wcd939x = (*(usbc_attr)).r#priv;
    pdata = ((dev_get_platdata((((*(wcd939x)).dev) as *const device))) as *mut wcd939x_pdata);
    if ((strcmp(((*(attr)).attr).name, ((b"rdson_3p6v\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(pdata)).usbcss_hs).gnd).rdson_3p6v_mohms)) as i64);
    } else {
        if ((strcmp(((*(attr)).attr).name, ((b"rdson_6v\0".as_ptr()) as *const u8))) == ((0 as i32))) {
            return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(pdata)).usbcss_hs).gnd).rdson_mohms)) as i64);
        } else {
            if ((strcmp(((*(attr)).attr).name, ((b"r1_l\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(pdata)).usbcss_hs).aud).l).r1)) as i64);
            } else {
                if ((strcmp(((*(attr)).attr).name, ((b"r1_r\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                    return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(pdata)).usbcss_hs).aud).r).r1)) as i64);
                } else {
                    if ((strcmp(((*(attr)).attr).name, ((b"r3_l\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                        return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(pdata)).usbcss_hs).aud).l).r3)) as i64);
                    } else {
                        if ((strcmp(((*(attr)).attr).name, ((b"r3_r\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                            return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(pdata)).usbcss_hs).aud).r).r3)) as i64);
                        } else {
                            if ((strcmp(((*(attr)).attr).name, ((b"r4_sbu1\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(pdata)).usbcss_hs).gnd).sbu1).r4)) as i64);
                            } else {
                                if ((strcmp(((*(attr)).attr).name, ((b"r4_sbu2\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                    return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(pdata)).usbcss_hs).gnd).sbu2).r4)) as i64);
                                } else {
                                    if ((strcmp(((*(attr)).attr).name, ((b"r5_sbu1\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                        return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(pdata)).usbcss_hs).gnd).sbu1).r5)) as i64);
                                    } else {
                                        if ((strcmp(((*(attr)).attr).name, ((b"r5_sbu2\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                            return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(pdata)).usbcss_hs).gnd).sbu2).r5)) as i64);
                                        } else {
                                            if ((strcmp(((*(attr)).attr).name, ((b"r6_sbu1\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(pdata)).usbcss_hs).gnd).sbu1).r6)) as i64);
                                            } else {
                                                if ((strcmp(((*(attr)).attr).name, ((b"r6_sbu2\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                    return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(pdata)).usbcss_hs).gnd).sbu2).r6)) as i64);
                                                } else {
                                                    if ((strcmp(((*(attr)).attr).name, ((b"r7_sbu1\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                        return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(pdata)).usbcss_hs).gnd).sbu1).r7)) as i64);
                                                    } else {
                                                        if ((strcmp(((*(attr)).attr).name, ((b"r7_sbu2\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                            return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(pdata)).usbcss_hs).gnd).sbu2).r7)) as i64);
                                                        } else {
                                                            if ((strcmp(((*(attr)).attr).name, ((b"r_common_gnd_offset\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                                return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(pdata)).usbcss_hs).gnd).r_common_gnd_offset)) as i64);
                                                            } else {
                                                                if ((strcmp(((*(attr)).attr).name, ((b"rcom_margin\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                                    return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(pdata)).usbcss_hs).gnd).r_common_gnd_margin)) as i64);
                                                                } else {
                                                                    if ((strcmp(((*(attr)).attr).name, ((b"se_slope_factor_times_1000\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                                        return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((*(pdata)).usbcss_hs).se_slope_factor_times_1000)) as i64);
                                                                    } else {
                                                                        if ((strcmp(((*(attr)).attr).name, ((b"diff_slope_factor_times_1000\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                                            return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((*(pdata)).usbcss_hs).diff_slope_factor_times_1000)) as i64);
                                                                        } else {
                                                                            if ((strcmp(((*(attr)).attr).name, ((b"lin_k_aud\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                                                return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(pdata)).usbcss_hs).aud).k_aud_times_100)) as i64);
                                                                            } else {
                                                                                if ((strcmp(((*(attr)).attr).name, ((b"xtalk_config\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                                                                                    return ((scnprintf(buf, (((10 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(pdata)).usbcss_hs).xtalk).xtalk_config)) as i64);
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
                            }
                        }
                    }
                }
            }
        }
    }
    return (0 as i64);
}

// source line 1371
unsafe extern "C" fn create_sysfs_entry_file(mut wcd939x: *mut wcd939x_priv, mut name: *mut u8, mut mode: i32, mut index: i32, mut parent: *mut kobject) -> i32 {
    let mut usbc_attr: *mut usbcss_hs_attr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut usbcss_hs_attr);
    let mut name_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    usbc_attr = ((devm_kmalloc((*(wcd939x)).dev, (48u64), (3264 as u32))) as *mut usbcss_hs_attr);
    if (!(!(usbc_attr).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    name_copy = devm_kstrdup((*(wcd939x)).dev, ((name) as *const u8), (3264 as u32));
    if (!(!(name_copy).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(usbc_attr)).r#priv = wcd939x;
    (*(usbc_attr)).index = index;
    (((*(usbc_attr)).attr).attr).name = ((name_copy) as *const u8);
    (((*(usbc_attr)).attr).attr).mode = ((mode) as u16);
    ((*(usbc_attr)).attr).show = Some(usbcss_sysfs_show);
    ((*(usbc_attr)).attr).store = Some(usbcss_sysfs_store);
    {
    }
    return sysfs_create_file(parent, (((((&raw mut ((*(usbc_attr)).attr).attr)) as *mut attribute)) as *const attribute));
}

// source line 1396
unsafe extern "C" fn usbcss_hs_sysfs_init(mut wcd939x: *mut wcd939x_priv) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut kobj: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    if (((!(!(wcd939x).is_null()))) || ((!(!((*(wcd939x)).dev).is_null())))) {
        { {
}
_printk(((b"\x013%s: Invalid wcd939x private data.\n\0".as_ptr()) as *const u8), ((b"usbcss_hs_sysfs_init\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    kobj = kobject_create_and_add(((b"usbcss_hs\0".as_ptr()) as *const u8), kernel_kobj);
    if (!(!(kobj).is_null())) {
        { {
}
_dev_err((((*(wcd939x)).dev) as *const device), ((b"%s: Could not create the USBC-SS HS kobj.\n\0".as_ptr()) as *const u8), ((b"usbcss_hs_sysfs_init\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((20 as u64)))) { break '__kf_loop_1; }
            rc = create_sysfs_entry_file(wcd939x, (*((((&raw mut (usbcss_sysfs_files))) as *mut *mut u8)).wrapping_offset((i) as isize)), (420 as i32), i, kobj);
        }
    }
    return (0 as i32);
}

// source line 1421
unsafe extern "C" fn wcd939x_wcd_mbhc_calc_impedance(mut mbhc: *mut wcd_mbhc, mut zl: *mut u32, mut zr: *mut u32) {
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut pdata: *mut wcd939x_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    let mut reg0: i16 = 0 as i16;
    let mut reg1: i16 = 0 as i16;
    let mut reg2: i16 = 0 as i16;
    let mut reg3: i16 = 0 as i16;
    let mut reg4: i16 = 0 as i16;
    let mut zdiff_val: u32 = 0 as u32;
    let mut r_gnd_int_fet_mohms: u32 = 0 as u32;
    let mut rl_eff_l_mohms: u32 = 0 as u32;
    let mut rl_eff_r_mohms: u32 = 0 as u32;
    let mut r_gnd_ext_fet_mohms: u32 = 0 as u32;
    let mut r_aud_ext_fet_mohms: u32 = 0 as u32;
    let mut r_gnd_res_tot_mohms: u32 = 0 as u32;
    let mut r_gnd_par_tot_mohms: u32 = 0 as u32;
    let mut r_gnd_par_route1_mohms: u32 = 0 as u32;
    let mut aud_tap: u32 = 0 as u32;
    let mut zdiff_counter: u32 = 0 as u32;
    let mut zdiff_sum: u32 = 0 as u32;
    let mut zdiff: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut z_L_R_delta_mohms: i32 = 0 as i32;
    let mut z1L: i32 = 0 as i32;
    let mut z1R: i32 = 0 as i32;
    let mut z1Ls: i32 = 0 as i32;
    let mut z1Diff: i32 = 0 as i32;
    let mut zMono: i32 = 0 as i32;
    let mut z_diff1: i32 = 0 as i32;
    let mut z_diff2: i32 = 0 as i32;
    let mut i: u64 = 0 as u64;
    let mut is_fsm_disable: bool = false;
    let mut calculate_lin_aud_tap: bool = false;
    let mut gnd_ext_fet_updated: bool = false;
    let mut zdet_param: wcd939x_mbhc_zdet_param = core::mem::zeroed::<wcd939x_mbhc_zdet_param>();
    let mut zdet_param_ptr: *mut wcd939x_mbhc_zdet_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_mbhc_zdet_param);
    let mut d1: [i16; 4] = core::mem::zeroed::<[i16; 4]>();
    let mut cached_regs: [[u32; 2]; 4] = core::mem::zeroed::<[[u32; 2]; 4]>();
    let mut l_3_6V_regs: [[u32; 2]; 4] = core::mem::zeroed::<[[u32; 2]; 4]>();
    let mut diff_regs: [[u32; 2]; 2] = core::mem::zeroed::<[[u32; 2]; 2]>();
    let mut __ret_do_once: bool = false;
    let mut __ret_once: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_zdet_complete: {
        '__lbl_default_vals: {
            '__lbl_mono_stereo_detection: {
                component = (*(mbhc)).component;
                wcd939x = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd939x_priv);
                pdata = ((dev_get_platdata((((*(wcd939x)).dev) as *const device))) as *mut wcd939x_pdata);
                zdiff_val = (0 as u32);
                r_gnd_int_fet_mohms = (0 as u32);
                rl_eff_l_mohms = (0 as u32);
                rl_eff_r_mohms = (0 as u32);
                r_gnd_ext_fet_mohms = (0 as u32);
                r_aud_ext_fet_mohms = (0 as u32);
                r_gnd_res_tot_mohms = (0 as u32);
                r_gnd_par_tot_mohms = (0 as u32);
                r_gnd_par_route1_mohms = (0 as u32);
                aud_tap = (((232 as i32)) as u32);
                zdiff_counter = (0 as u32);
                zdiff_sum = (0 as u32);
                zdiff = (((&raw mut (zdiff_val))) as *mut u32);
                z_L_R_delta_mohms = (0 as i32);
                is_fsm_disable = ((0 as i32)) != 0;
                calculate_lin_aud_tap = ((0 as i32)) != 0;
                gnd_ext_fet_updated = ((0 as i32)) != 0;
                zdet_param = { let mut __init: wcd939x_mbhc_zdet_param = core::mem::zeroed();
__init.ldo_ctl = (((4 as i32)) as u16);
__init.noff = (0 as u16);
__init.nshift = (((6 as i32)) as u16);
__init.btn5 = (((24 as i32)) as u16);
__init.btn6 = (((96 as i32)) as u16);
__init.btn7 = (((120 as i32)) as u16);
__init };
                zdet_param_ptr = (((&raw mut (zdet_param))) as *mut wcd939x_mbhc_zdet_param);
                d1 = { let mut __init: [i16; 4] = core::mem::zeroed();
__init[0] = (0 as i16);
__init[1] = (((30 as i32)) as i16);
__init[2] = (((30 as i32)) as i16);
__init[3] = (((6 as i32)) as i16);
__init };
                cached_regs = { let mut __init: [[u32; 2]; 4] = core::mem::zeroed();
__init[0][0] = (((61 as i32)) as u32);
__init[0][1] = (0 as u32);
__init[1][0] = (((67 as i32)) as u32);
__init[1][1] = (0 as u32);
__init[2][0] = (((37 as i32)) as u32);
__init[2][1] = (0 as u32);
__init[3][0] = (((41 as i32)) as u32);
__init[3][1] = (0 as u32);
__init };
                l_3_6V_regs = { let mut __init: [[u32; 2]; 4] = core::mem::zeroed();
__init[0][0] = (((61 as i32)) as u32);
__init[0][1] = (0 as u32);
__init[1][0] = (((67 as i32)) as u32);
__init[1][1] = (0 as u32);
__init[2][0] = (((37 as i32)) as u32);
__init[2][1] = (((14 as i32)) as u32);
__init[3][0] = (((41 as i32)) as u32);
__init[3][1] = (((14 as i32)) as u32);
__init };
                diff_regs = { let mut __init: [[u32; 2]; 2] = core::mem::zeroed();
__init[0][0] = (((61 as i32)) as u32);
__init[0][1] = (0 as u32);
__init[1][0] = (((67 as i32)) as u32);
__init[1][1] = (0 as u32);
__init };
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
    __warn_printk(((b"%s: BCL should have acquired\n\0".as_ptr()) as *const u8), ((b"wcd939x_wcd_mbhc_calc_impedance\0".as_ptr()) as *const u8));
    __kabi_asm_wcd939x_dlkm_wcd939x_mbhc_1();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
                }
                if (((*(wcd939x)).version) == ((((2 as i32)) as u32))) {
                    regmap_update_bits((*(wcd939x)).regmap, (((12376 as i32)) as u32), (((78 as i32)) as u32), (((78 as i32)) as u32));
                    usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
                    regmap_update_bits((*(wcd939x)).regmap, (((12376 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
                    usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
                    regmap_update_bits((*(wcd939x)).regmap, (((12376 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                    regmap_update_bits((*(wcd939x)).regmap, (((12376 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
                    usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
                }
                wcd_usbss_register_update((((&raw mut (cached_regs))) as *mut [u32; 2]), ((0 as i32)) != 0, (4 as u64));
                wcd_usbss_register_update((((&raw mut (l_3_6V_regs))) as *mut [u32; 2]), ((1 as i32)) != 0, (4 as u64));
                reg0 = ((snd_soc_component_read(component, (((12319 as i32)) as u32))) as i16);
                reg1 = ((snd_soc_component_read(component, (((12320 as i32)) as u32))) as i16);
                reg2 = ((snd_soc_component_read(component, (((12321 as i32)) as u32))) as i16);
                reg3 = ((snd_soc_component_read(component, (((12374 as i32)) as u32))) as i16);
                reg4 = ((snd_soc_component_read(component, (((12579 as i32)) as u32))) as i16);
                if (((snd_soc_component_read(component, (((12309 as i32)) as u32))) & ((((128 as i32)) as u32)))) != 0 {
                    is_fsm_disable = ((1 as i32)) != 0;
                    regmap_update_bits((*(wcd939x)).regmap, (((12309 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
                }
                if (*(mbhc)).hphl_swh {
                    regmap_update_bits((*(wcd939x)).regmap, (((12308 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
                }
                regmap_update_bits((*(wcd939x)).regmap, (((12308 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                regmap_update_bits((*(wcd939x)).regmap, (((12514 as i32)) as u32), (((192 as i32)) as u32), (0 as u32));
                usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
                if ((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0 {
                    wcd_usbss_set_switch_settings_enable((((2 as i32)) as u32), (0 as u32));
                    wcd_usbss_set_switch_settings_enable((((1 as i32)) as u32), (0 as u32));
                }
                wcd939x_mbhc_zdet_ramp(component, zdet_param_ptr, (((&raw mut (z1L))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), (((&raw mut (d1))) as *mut i16));
                if ((((z1L) == ((268435454 as i32)))) || (((z1L) > ((100000000 as i32))))) {
                    (*(zl)) = (((268435454 as i32)) as u32);
                } else {
                    (*(zl)) = ((z1L) as u32);
                    wcd939x_wcd_mbhc_qfuse_cal(component, ((zl) as *mut i32), (0 as i32));
                    {  };
                    apply_zdet_correction(zl, (0 as i32), ((*(pdata)).usbcss_hs).se_slope_factor_times_1000, ((*(pdata)).usbcss_hs).diff_slope_factor_times_1000);
                }
                ((((*(pdata)).usbcss_hs).aud).l).zval = (*(zl));
                if ((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0 {
                    {  };
                } else {
                    {  };
                }
                wcd939x_mbhc_zdet_ramp(component, zdet_param_ptr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), (((&raw mut (z1R))) as *mut i32), (((&raw mut (d1))) as *mut i16));
                if ((((z1R) == ((268435454 as i32)))) || (((z1R) > ((100000000 as i32))))) {
                    (*(zr)) = (((268435454 as i32)) as u32);
                } else {
                    (*(zr)) = ((z1R) as u32);
                    wcd939x_wcd_mbhc_qfuse_cal(component, ((zr) as *mut i32), (4 as i32));
                    {  };
                    apply_zdet_correction(zr, (0 as i32), ((*(pdata)).usbcss_hs).se_slope_factor_times_1000, ((*(pdata)).usbcss_hs).diff_slope_factor_times_1000);
                }
                ((((*(pdata)).usbcss_hs).aud).r).zval = (*(zr));
                if ((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0 {
                    {  };
                } else {
                    {  };
                    (*(zl)) = { let __a: u32 = (((*(zl))).wrapping_add((((500 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    (*(zr)) = { let __a: u32 = (((*(zr))).wrapping_add((((500 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    break '__lbl_mono_stereo_detection;
                }
                wcd_usbss_set_switch_settings_enable((0 as u32), (0 as u32));
                wcd_usbss_register_update((((&raw mut (diff_regs))) as *mut [u32; 2]), ((1 as i32)) != 0, (2 as u64));
                regmap_update_bits((*(wcd939x)).regmap, (((12515 as i32)) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
                usleep_range((((3000 as i32)) as u64), (((3010 as i32)) as u64));
                {
                    i = (0 as u64);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((2 as i32)) as u64)))) { break '__kf_loop_1; }
                        wcd939x_mbhc_zdet_ramp(component, zdet_param_ptr, (((&raw mut (z1Diff))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), (((&raw mut (d1))) as *mut i16));
                        if ((((z1Diff) == ((268435454 as i32)))) || (((z1Diff) > ((100000000 as i32))))) {
                        } else {
                            (*(zdiff)) = ((z1Diff) as u32);
                            wcd939x_wcd_mbhc_qfuse_cal(component, ((zdiff) as *mut i32), (0 as i32));
                            {  };
                            apply_zdet_correction(zdiff, (1 as i32), ((*(pdata)).usbcss_hs).se_slope_factor_times_1000, ((*(pdata)).usbcss_hs).diff_slope_factor_times_1000);
                            { let __old = zdiff_sum; let __nv = __old.wrapping_add((*(zdiff))); zdiff_sum = __nv; __nv };
                            { let __old = zdiff_counter; let __nv = (__old).wrapping_add(1); zdiff_counter = __nv; __old };
                        }
                        {  };
                    }
                }
                if ((zdiff_counter) == ((0 as u32))) {
                    (*(zdiff)) = (((268435454 as i32)) as u32);
                } else {
                    (*(zdiff)) = { let __a: u32 = zdiff_sum; let __b: u32 = zdiff_counter; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                }
                ((*(pdata)).usbcss_hs).zdiffval = (*(zdiff));
                {  };
                regmap_update_bits((*(wcd939x)).regmap, (((12515 as i32)) as u32), (((8 as i32)) as u32), (0 as u32));
                wcd_usbss_set_switch_settings_enable((0 as u32), (((1 as i32)) as u32));
                if ((wcd_usbss_get_sbu_switch_orientation()) == ((((2 as i32)) as u32))) {
                    r_gnd_int_fet_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu2).r_gnd_int_fet_mohms;
                    r_gnd_par_route1_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu2).r_gnd_par_route1_mohms;
                    r_gnd_par_tot_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu2).r_gnd_par_tot_mohms;
                } else {
                    if ((wcd_usbss_get_sbu_switch_orientation()) == ((((1 as i32)) as u32))) {
                        r_gnd_int_fet_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu1).r_gnd_int_fet_mohms;
                        r_gnd_par_route1_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu1).r_gnd_par_route1_mohms;
                        r_gnd_par_tot_mohms = ((((*(pdata)).usbcss_hs).gnd).sbu1).r_gnd_par_tot_mohms;
                    } else {
                        {  };
                        (*(zl)) = (0 as u32);
                        (*(zr)) = (0 as u32);
                        break '__lbl_default_vals;
                    }
                }
                z_L_R_delta_mohms = (((((*(zl))).wrapping_sub((*(zr))))) as i32);
                {  };
                if ((((((((*(pdata)).usbcss_hs).aud).l).zval) > ((((100000 as i32)) as u32)))) || (((((((*(pdata)).usbcss_hs).aud).r).zval) > ((((100000 as i32)) as u32))))) {
                    r_gnd_res_tot_mohms = (((((((*(pdata)).usbcss_hs).gnd).rdson_mohms).wrapping_add(r_gnd_par_tot_mohms))).wrapping_add(r_gnd_int_fet_mohms));
                    (((*(pdata)).usbcss_hs).gnd).r_common_gnd_mohms = ((((r_gnd_res_tot_mohms).wrapping_sub(r_gnd_int_fet_mohms))).wrapping_sub(r_gnd_par_route1_mohms));
                    {  };
                    calculate_lin_aud_tap = ((0 as i32)) != 0;
                } else {
                    r_gnd_res_tot_mohms = { let __a: u32 = (((((((*(zl))).wrapping_add((*(zr))))).wrapping_sub((*(zdiff))))).wrapping_add((((*(pdata)).usbcss_hs).aud).r_surge_mohms)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                    r_gnd_res_tot_mohms = (if (((((*(pdata)).usbcss_hs).gnd).gnd_ext_fet_delta_mohms) >= ((0 as u32))) { ((r_gnd_res_tot_mohms).wrapping_sub((((((((*(pdata)).usbcss_hs).gnd).gnd_ext_fet_delta_mohms) as i32)) as u32))) } else { ((r_gnd_res_tot_mohms).wrapping_add(((((((((((1 as i32)).wrapping_neg()) as u32)).wrapping_mul((((*(pdata)).usbcss_hs).gnd).gnd_ext_fet_delta_mohms))) as i32)) as u32))) });
                    get_r_common_gnd(wcd939x, r_gnd_res_tot_mohms, r_gnd_int_fet_mohms, r_gnd_par_route1_mohms);
                    r_gnd_res_tot_mohms = (((((((*(pdata)).usbcss_hs).gnd).r_common_gnd_mohms).wrapping_add(r_gnd_int_fet_mohms))).wrapping_add(r_gnd_par_route1_mohms));
                    calculate_lin_aud_tap = ((1 as i32)) != 0;
                }
                {  };
                {
                    i = (0 as u64);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((4 as i32)) as u64)))) { break '__kf_loop_2; }
                        {  };
                    }
                }
                (((*(pdata)).usbcss_hs).gnd).r_common_gnd_mohms = (if (((((*(pdata)).usbcss_hs).gnd).r_common_gnd_offset) >= ((0 as i32))) { (((((*(pdata)).usbcss_hs).gnd).r_common_gnd_mohms).wrapping_add((((((*(pdata)).usbcss_hs).gnd).r_common_gnd_offset) as u32))) } else { (((((*(pdata)).usbcss_hs).gnd).r_common_gnd_mohms).wrapping_sub(((((((1 as i32)).wrapping_neg()).wrapping_mul((((*(pdata)).usbcss_hs).gnd).r_common_gnd_offset))) as u32))) });
                r_gnd_ext_fet_mohms = ((((r_gnd_res_tot_mohms).wrapping_sub(r_gnd_par_tot_mohms))).wrapping_sub(r_gnd_int_fet_mohms));
                {  };
                r_aud_ext_fet_mohms = (if (((((*(pdata)).usbcss_hs).gnd).gnd_ext_fet_delta_mohms) >= ((0 as u32))) { ((r_gnd_ext_fet_mohms).wrapping_add((((((((*(pdata)).usbcss_hs).gnd).gnd_ext_fet_delta_mohms) as i32)) as u32))) } else { ((r_gnd_ext_fet_mohms).wrapping_sub(((((((((((1 as i32)).wrapping_neg()) as u32)).wrapping_mul((((*(pdata)).usbcss_hs).gnd).gnd_ext_fet_delta_mohms))) as i32)) as u32))) });
                {  };
                rl_eff_l_mohms = (((((((*(zl))).wrapping_sub(((((*(pdata)).usbcss_hs).aud).l).r_aud_int_fet_mohms))).wrapping_sub(r_aud_ext_fet_mohms))).wrapping_sub(r_gnd_res_tot_mohms));
                rl_eff_r_mohms = (((((((*(zr))).wrapping_sub(((((*(pdata)).usbcss_hs).aud).r).r_aud_int_fet_mohms))).wrapping_sub(r_aud_ext_fet_mohms))).wrapping_sub(r_gnd_res_tot_mohms));
                (*(zl)) = { let __a: u32 = ((((((rl_eff_l_mohms).wrapping_sub((((7895 as i32)) as u32)))).wrapping_sub(((((*(pdata)).usbcss_hs).aud).l).r3))).wrapping_add((((500 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                {  };
                (*(zr)) = { let __a: u32 = ((((((rl_eff_r_mohms).wrapping_sub((((7895 as i32)) as u32)))).wrapping_sub(((((*(pdata)).usbcss_hs).aud).r).r3))).wrapping_add((((500 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                {  };
                if ((rl_eff_l_mohms) > ((((900000 as i32)) as u32))) {
                    rl_eff_l_mohms = (((900000 as i32)) as u32);
                } else {
                    if ((rl_eff_l_mohms) < ((((1 as i32)) as u32))) {
                        rl_eff_l_mohms = (((1 as i32)) as u32);
                    }
                }
                ((((*(pdata)).usbcss_hs).aud).l).r_load_eff_mohms = rl_eff_l_mohms;
                if ((rl_eff_r_mohms) > ((((900000 as i32)) as u32))) {
                    rl_eff_r_mohms = (((900000 as i32)) as u32);
                } else {
                    if ((rl_eff_r_mohms) < ((((1 as i32)) as u32))) {
                        rl_eff_r_mohms = (((1 as i32)) as u32);
                    }
                }
                ((((*(pdata)).usbcss_hs).aud).r).r_load_eff_mohms = rl_eff_r_mohms;
                update_ext_fet_res(pdata, r_aud_ext_fet_mohms, r_gnd_ext_fet_mohms);
                if ((((((((*(pdata)).usbcss_hs).aud).l).zval) > ((((600000 as i32)) as u32)))) || (((((((*(pdata)).usbcss_hs).aud).r).zval) > ((((600000 as i32)) as u32))))) {
                    (((*(pdata)).usbcss_hs).xtalk).scale_l = (((31 as i32)) as u8);
                    (((*(pdata)).usbcss_hs).xtalk).scale_r = (((31 as i32)) as u8);
                    (((*(pdata)).usbcss_hs).xtalk).alpha_l = (0 as u8);
                    (((*(pdata)).usbcss_hs).xtalk).alpha_r = (0 as u8);
                    {  };
                } else {
                    update_xtalk_scale_and_alpha(wcd939x);
                    if calculate_lin_aud_tap {
                        if ((r_gnd_ext_fet_mohms) < ((((*(pdata)).usbcss_hs).gnd).gnd_ext_fet_min_mohms)) {
                            r_gnd_ext_fet_mohms = (((*(pdata)).usbcss_hs).gnd).gnd_ext_fet_min_mohms;
                            gnd_ext_fet_updated = ((1 as i32)) != 0;
                        }
                        if ((r_gnd_ext_fet_mohms) > ((((2000 as i32)) as u32))) {
                            r_gnd_ext_fet_mohms = (((2000 as i32)) as u32);
                            gnd_ext_fet_updated = ((1 as i32)) != 0;
                        }
                        if gnd_ext_fet_updated {
                            {  };
                            r_aud_ext_fet_mohms = (if (((((*(pdata)).usbcss_hs).gnd).gnd_ext_fet_delta_mohms) >= ((0 as u32))) { ((r_gnd_ext_fet_mohms).wrapping_add((((((((*(pdata)).usbcss_hs).gnd).gnd_ext_fet_delta_mohms) as i32)) as u32))) } else { ((r_gnd_ext_fet_mohms).wrapping_sub(((((((((((1 as i32)).wrapping_neg()) as u32)).wrapping_mul((((*(pdata)).usbcss_hs).gnd).gnd_ext_fet_delta_mohms))) as i32)) as u32))) });
                            {  };
                            update_ext_fet_res(pdata, r_aud_ext_fet_mohms, r_gnd_ext_fet_mohms);
                        }
                        get_linearizer_taps(pdata, (((&raw mut (aud_tap))) as *mut u32));
                    }
                }
                {  };
                {  };
                (((*(pdata)).usbcss_hs).gnd).r_common_gnd_mohms = (if (((((*(pdata)).usbcss_hs).gnd).r_common_gnd_offset) >= ((0 as i32))) { (((((*(pdata)).usbcss_hs).gnd).r_common_gnd_mohms).wrapping_sub((((((*(pdata)).usbcss_hs).gnd).r_common_gnd_offset) as u32))) } else { (((((*(pdata)).usbcss_hs).gnd).r_common_gnd_mohms).wrapping_add(((((((1 as i32)).wrapping_neg()).wrapping_mul((((*(pdata)).usbcss_hs).gnd).r_common_gnd_offset))) as u32))) });
            } // label: mono_stereo_detection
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
            wcd939x_mbhc_zdet_ramp(component, zdet_param_ptr, (((&raw mut (z1Ls))) as *mut i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32), (((&raw mut (d1))) as *mut i16));
            snd_soc_component_update_bits(component, (((12498 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((12504 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
            { let __old = z1Ls; let __nv = { let __b: i32 = (1000 as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; z1Ls = __nv; __nv };
            wcd939x_wcd_mbhc_qfuse_cal(component, (((&raw mut (z1Ls))) as *mut i32), (0 as i32));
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
            break '__lbl_zdet_complete;
        } // label: default_vals
        (((*(pdata)).usbcss_hs).xtalk).scale_l = (((31 as i32)) as u8);
        (((*(pdata)).usbcss_hs).xtalk).scale_r = (((31 as i32)) as u8);
        (((*(pdata)).usbcss_hs).xtalk).alpha_l = (0 as u8);
        (((*(pdata)).usbcss_hs).xtalk).alpha_r = (0 as u8);
        {  };
        {  };
    } // label: zdet_complete
    wcd_usbss_set_linearizer_sw_tap(aud_tap, (0 as u32));
    {  };
    if ((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0 {
        wcd_usbss_set_switch_settings_enable((((2 as i32)) as u32), (((1 as i32)) as u32));
        wcd_usbss_set_switch_settings_enable((((1 as i32)) as u32), (((1 as i32)) as u32));
    }
    if (!(((*((*(mbhc)).mbhc_cfg)).enable_usbc_analog) != 0)) {
        regmap_update_bits((*(wcd939x)).regmap, (((12514 as i32)) as u32), (((192 as i32)) as u32), (((192 as i32)) as u32));
    }
    snd_soc_component_write(component, (((12319 as i32)) as u32), ((reg0) as u32));
    snd_soc_component_write(component, (((12320 as i32)) as u32), ((reg1) as u32));
    snd_soc_component_write(component, (((12321 as i32)) as u32), ((reg2) as u32));
    regmap_update_bits((*(wcd939x)).regmap, (((12308 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    if (*(mbhc)).hphl_swh {
        regmap_update_bits((*(wcd939x)).regmap, (((12308 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    }
    snd_soc_component_write(component, (((12579 as i32)) as u32), ((reg4) as u32));
    snd_soc_component_write(component, (((12374 as i32)) as u32), ((reg3) as u32));
    if is_fsm_disable {
        regmap_update_bits((*(wcd939x)).regmap, (((12309 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    }
    wcd_usbss_register_update((((&raw mut (cached_regs))) as *mut [u32; 2]), ((1 as i32)) != 0, (4 as u64));
    if (((*(wcd939x)).version) == ((((2 as i32)) as u32))) {
        regmap_update_bits((*(wcd939x)).regmap, (((12376 as i32)) as u32), (((32 as i32)) as u32), (0 as u32));
        usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
        regmap_update_bits((*(wcd939x)).regmap, (((12376 as i32)) as u32), (((17 as i32)) as u32), (0 as u32));
        usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
        regmap_update_bits((*(wcd939x)).regmap, (((12376 as i32)) as u32), (((6 as i32)) as u32), (0 as u32));
        usleep_range((((100 as i32)) as u64), (((110 as i32)) as u64));
        regmap_update_bits((*(wcd939x)).regmap, (((12376 as i32)) as u32), (((72 as i32)) as u32), (0 as u32));
    }
}

// source line 1893
unsafe extern "C" fn wcd939x_mbhc_gnd_det_ctrl(mut component: *mut snd_soc_component, mut enable: bool) {
    if enable {
        snd_soc_component_update_bits(component, (((12308 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
        snd_soc_component_update_bits(component, (((12308 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((12308 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((12308 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
    }
}

// source line 1909
unsafe extern "C" fn wcd939x_mbhc_hph_pull_down_ctrl(mut component: *mut snd_soc_component, mut enable: bool) {
    if enable {
        snd_soc_component_update_bits(component, (((12498 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
        snd_soc_component_update_bits(component, (((12498 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((12498 as i32)) as u32), (((64 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((12498 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
    }
}

// source line 1925
unsafe extern "C" fn wcd939x_mbhc_moisture_config(mut mbhc: *mut wcd_mbhc) {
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

// source line 1949
unsafe extern "C" fn wcd939x_mbhc_moisture_detect_en(mut mbhc: *mut wcd_mbhc, mut enable: bool) {
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    if enable {
        snd_soc_component_update_bits(component, (((12577 as i32)) as u32), (((12 as i32)) as u32), (((*(mbhc)).moist_rref) << (((2 as i32)) as u32)));
    } else {
        snd_soc_component_update_bits(component, (((12577 as i32)) as u32), (((12 as i32)) as u32), (0 as u32));
    }
}

// source line 1961
unsafe extern "C" fn wcd939x_mbhc_get_moisture_status(mut mbhc: *mut wcd_mbhc) -> bool {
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
        wcd939x_mbhc_moisture_detect_en(mbhc, ((1 as i32)) != 0);
        ret = ((if (((snd_soc_component_read(component, (((12581 as i32)) as u32))) & ((((32 as i32)) as u32)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
    } // label: done
    return ret;
    false
}

// source line 1999
unsafe extern "C" fn wcd939x_mbhc_moisture_polling_ctrl(mut mbhc: *mut wcd_mbhc, mut enable: bool) {
    let mut component: *mut snd_soc_component = (*(mbhc)).component;
    snd_soc_component_update_bits(component, (((12720 as i32)) as u32), (((4 as i32)) as u32), ((((((enable) as i32)) << (((2 as i32)) as u32))) as u32));
}

// source line 2009
unsafe extern "C" fn wcd939x_mbhc_bcs_enable(mut mbhc: *mut wcd_mbhc, mut bcs_enable: bool) {
    if bcs_enable {
        wcd939x_disable_bcs_before_slow_insert((*(mbhc)).component, ((0 as i32)) != 0);
    } else {
        wcd939x_disable_bcs_before_slow_insert((*(mbhc)).component, ((1 as i32)) != 0);
    }
}

// source line 2018
unsafe extern "C" fn wcd939x_surge_reset_routine(mut mbhc: *mut wcd_mbhc) {
    let mut wcd939x: *mut wcd939x_priv = ((snd_soc_component_get_drvdata((*(mbhc)).component)) as *mut wcd939x_priv);
    regcache_mark_dirty((*(wcd939x)).regmap);
    regcache_sync((*(wcd939x)).regmap);
}

// source line 2026
unsafe extern "C" fn wcd939x_mbhc_zdet_leakage_resistance(mut mbhc: *mut wcd_mbhc, mut enable: bool) {
    if enable {
        snd_soc_component_update_bits((*(mbhc)).component, (((12377 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
    } else {
        snd_soc_component_update_bits((*(mbhc)).component, (((12377 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
    }
}

// source line 2131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_mbhc_get_impedance(mut wcd939x_mbhc: *mut wcd939x_mbhc, mut zl: *mut u32, mut zr: *mut u32) -> i32 {
    if (!(!(wcd939x_mbhc).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_mbhc_get_impedance\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: mbhc not initialized!\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_get_impedance\0".as_ptr()) as *const u8)) };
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
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_mbhc_get_impedance\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: zl or zr null!\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_get_impedance\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    return wcd_mbhc_get_impedance((((&raw mut (*(wcd939x_mbhc)).wcd_mbhc)) as *mut wcd_mbhc), zl, zr);
}

// source line 2153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_mbhc_hs_detect(mut component: *mut snd_soc_component, mut mbhc_cfg: *mut wcd_mbhc_config) -> i32 {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut wcd939x_mbhc: *mut wcd939x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_mbhc);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_mbhc_hs_detect\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_hs_detect\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_mbhc_hs_detect\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd939x is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_hs_detect\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    wcd939x_mbhc = (*(wcd939x)).mbhc;
    if (!(!(wcd939x_mbhc).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_mbhc_hs_detect\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc not initialized!\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_hs_detect\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return wcd_mbhc_start((((&raw mut (*(wcd939x_mbhc)).wcd_mbhc)) as *mut wcd_mbhc), mbhc_cfg);
}

// source line 2184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_mbhc_hs_detect_exit(mut component: *mut snd_soc_component) {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut wcd939x_mbhc: *mut wcd939x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_mbhc);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_mbhc_hs_detect_exit\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_hs_detect_exit\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_mbhc_hs_detect_exit\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: wcd939x is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_hs_detect_exit\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    wcd939x_mbhc = (*(wcd939x)).mbhc;
    if (!(!(wcd939x_mbhc).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_mbhc_hs_detect_exit\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc not initialized!\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_hs_detect_exit\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    wcd_mbhc_stop((((&raw mut (*(wcd939x_mbhc)).wcd_mbhc)) as *mut wcd_mbhc));
}

// source line 2215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_mbhc_ssr_down(mut mbhc: *mut wcd939x_mbhc, mut component: *mut snd_soc_component) {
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
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"wcd939x_mbhc_ssr_down\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: wcd_mbhc is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_ssr_down\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    wcd939x_mbhc_hs_detect_exit(component);
    wcd_mbhc_deinit(wcd_mbhc);
}

// source line 2242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_mbhc_post_ssr_init(mut mbhc: *mut wcd939x_mbhc, mut component: *mut snd_soc_component) -> i32 {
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
_printk(((b"\x013%s: wcd_mbhc is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_post_ssr_init\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        snd_soc_component_update_bits(component, (((12308 as i32)) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
        ret = wcd_mbhc_init(wcd_mbhc, component, (((&raw const (mbhc_cb))) as *const wcd_mbhc_cb), (((&raw const (intr_ids))) as *const wcd_mbhc_intr), (((&raw mut (wcd_mbhc_registers))) as *mut wcd_mbhc_register), ((1 as i32)) != 0);
        if (ret) != 0 {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc initialization failed\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_post_ssr_init\0".as_ptr()) as *const u8));
 };
            break '__lbl_done;
        }
    } // label: done
    return ret;
    0 as i32
}

// source line 2281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_mbhc_init(mut mbhc: *mut *mut wcd939x_mbhc, mut component: *mut snd_soc_component, mut fw_data: *mut fw_info) -> i32 {
    let mut wcd939x_mbhc: *mut wcd939x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_mbhc);
    let mut wcd_mbhc: *mut wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
    let mut ret: i32 = 0 as i32;
    let mut pdata: *mut wcd939x_pdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_pdata);
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        wcd939x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_mbhc);
        wcd_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc);
        ret = (0 as i32);
        if (!(!(component).is_null())) {
            { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_init\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        wcd939x_mbhc = ((devm_kzalloc((*(component)).dev, (920u64), (3264 as u32))) as *mut wcd939x_mbhc);
        if (!(!(wcd939x_mbhc).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(wcd939x_mbhc)).fw_data = fw_data;
        {
            {
                __init_rwsem((((&raw mut (*((((&raw mut (*(wcd939x_mbhc)).notifier)) as *mut blocking_notifier_head))).rwsem)) as *mut rw_semaphore), ((b"&(&wcd939x_mbhc->notifier)->rwsem\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            (*((((&raw mut (*(wcd939x_mbhc)).notifier)) as *mut blocking_notifier_head))).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
        }
        wcd_mbhc = (((&raw mut (*(wcd939x_mbhc)).wcd_mbhc)) as *mut wcd_mbhc);
        if ((wcd_mbhc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd_mbhc))) {
            { {
}
_printk(((b"\x013%s: wcd_mbhc is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_init\0".as_ptr()) as *const u8)) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(wcd_mbhc)).mbhc_detection_logic = (((1 as i32)) as u32);
        timer_init_key((((&raw mut (*(wcd939x_mbhc)).rdown_timer)) as *mut timer_list), Some(rdown_timer_callback), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
        (*(wcd939x_mbhc)).rdown_prev_iter = (0 as i32);
        (*(wcd939x_mbhc)).rdown_timer_complete = ((0 as i32)) != 0;
        pdata = ((dev_get_platdata((((*(component)).dev) as *const device))) as *mut wcd939x_pdata);
        if (!(!(pdata).is_null())) {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: pdata pointer is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_init\0".as_ptr()) as *const u8));
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(wcd_mbhc)).micb_mv = ((*(pdata)).micbias).micb2_mv;
        ret = wcd_mbhc_init(wcd_mbhc, component, (((&raw const (mbhc_cb))) as *const wcd_mbhc_cb), (((&raw const (intr_ids))) as *const wcd_mbhc_intr), (((&raw mut (wcd_mbhc_registers))) as *mut wcd_mbhc_register), ((1 as i32)) != 0);
        if (ret) != 0 {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: mbhc initialization failed\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_init\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        (*(mbhc)) = wcd939x_mbhc;
        wcd939x = ((dev_get_drvdata((((*(component)).dev) as *const device))) as *mut wcd939x_priv);
        if (!(!(wcd939x).is_null())) {
            { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: wcd939x pointer is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_init\0".as_ptr()) as *const u8));
 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        usbcss_hs_sysfs_init(wcd939x);
        return (0 as i32);
    } // label: err
    if !(wcd939x_mbhc).is_null() {
        timer_delete((((&raw mut (*(wcd939x_mbhc)).rdown_timer)) as *mut timer_list));
    }
    devm_kfree((*(component)).dev, ((wcd939x_mbhc) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wcd939x_mbhc_deinit(mut component: *mut snd_soc_component) {
    let mut wcd939x: *mut wcd939x_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_priv);
    let mut wcd939x_mbhc: *mut wcd939x_mbhc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wcd939x_mbhc);
    if (!(!(component).is_null())) {
        { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_deinit\0".as_ptr()) as *const u8)) };
        return;
    }
    wcd939x = ((snd_soc_component_get_drvdata(component)) as *mut wcd939x_priv);
    if (!(!(wcd939x).is_null())) {
        { {
}
_printk(((b"\x013%s: wcd939x is NULL\n\0".as_ptr()) as *const u8), ((b"wcd939x_mbhc_deinit\0".as_ptr()) as *const u8)) };
        return;
    }
    wcd939x_mbhc = (*(wcd939x)).mbhc;
    if !(wcd939x_mbhc).is_null() {
        timer_delete((((&raw mut (*(wcd939x_mbhc)).rdown_timer)) as *mut timer_list));
        wcd_mbhc_deinit((((&raw mut (*(wcd939x_mbhc)).wcd_mbhc)) as *mut wcd_mbhc));
        devm_kfree((*(component)).dev, ((wcd939x_mbhc) as *const core::ffi::c_void));
    }
}

