// ===========================================================================
// LAYER 1: Module Core Logic — lpass_cdc_rx_macro
// Source: qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc-rx-macro.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static imped_index: [wcd_imped_val; 10] = unsafe { { let mut __init: [wcd_imped_val; 10] = core::mem::zeroed();
__init[0].imped_val = (((4 as i32)) as u32);
__init[0].index = (0 as u8);
__init[1].imped_val = (((5 as i32)) as u32);
__init[1].index = (((1 as i32)) as u8);
__init[2].imped_val = (((6 as i32)) as u32);
__init[2].index = (((2 as i32)) as u8);
__init[3].imped_val = (((7 as i32)) as u32);
__init[3].index = (((3 as i32)) as u8);
__init[4].imped_val = (((8 as i32)) as u32);
__init[4].index = (((4 as i32)) as u8);
__init[5].imped_val = (((9 as i32)) as u32);
__init[5].index = (((5 as i32)) as u8);
__init[6].imped_val = (((10 as i32)) as u32);
__init[6].index = (((6 as i32)) as u8);
__init[7].imped_val = (((11 as i32)) as u32);
__init[7].index = (((7 as i32)) as u8);
__init[8].imped_val = (((12 as i32)) as u32);
__init[8].index = (((8 as i32)) as u8);
__init[9].imped_val = (((13 as i32)) as u32);
__init[9].index = (((9 as i32)) as u8);
__init } };
    pub static mut comp_coeff_table: [[comp_coeff_val; 25]; 2] = unsafe { { let mut __init: [[comp_coeff_val; 25]; 2] = core::mem::zeroed();
__init[0][0].lsb = (((64 as i32)) as u8);
__init[0][0].msb = (0 as u8);
__init[0][1].lsb = (((76 as i32)) as u8);
__init[0][1].msb = (0 as u8);
__init[0][2].lsb = (((90 as i32)) as u8);
__init[0][2].msb = (0 as u8);
__init[0][3].lsb = (((107 as i32)) as u8);
__init[0][3].msb = (0 as u8);
__init[0][4].lsb = (((127 as i32)) as u8);
__init[0][4].msb = (0 as u8);
__init[0][5].lsb = (((151 as i32)) as u8);
__init[0][5].msb = (0 as u8);
__init[0][6].lsb = (((179 as i32)) as u8);
__init[0][6].msb = (0 as u8);
__init[0][7].lsb = (((213 as i32)) as u8);
__init[0][7].msb = (0 as u8);
__init[0][8].lsb = (((253 as i32)) as u8);
__init[0][8].msb = (0 as u8);
__init[0][9].lsb = (((45 as i32)) as u8);
__init[0][9].msb = (((1 as i32)) as u8);
__init[0][10].lsb = (((102 as i32)) as u8);
__init[0][10].msb = (((1 as i32)) as u8);
__init[0][11].lsb = (((167 as i32)) as u8);
__init[0][11].msb = (((1 as i32)) as u8);
__init[0][12].lsb = (((248 as i32)) as u8);
__init[0][12].msb = (((1 as i32)) as u8);
__init[0][13].lsb = (((87 as i32)) as u8);
__init[0][13].msb = (((2 as i32)) as u8);
__init[0][14].lsb = (((199 as i32)) as u8);
__init[0][14].msb = (((2 as i32)) as u8);
__init[0][15].lsb = (((75 as i32)) as u8);
__init[0][15].msb = (((3 as i32)) as u8);
__init[0][16].lsb = (((233 as i32)) as u8);
__init[0][16].msb = (((3 as i32)) as u8);
__init[0][17].lsb = (((163 as i32)) as u8);
__init[0][17].msb = (((4 as i32)) as u8);
__init[0][18].lsb = (((125 as i32)) as u8);
__init[0][18].msb = (((5 as i32)) as u8);
__init[0][19].lsb = (((144 as i32)) as u8);
__init[0][19].msb = (((6 as i32)) as u8);
__init[0][20].lsb = (((209 as i32)) as u8);
__init[0][20].msb = (((7 as i32)) as u8);
__init[0][21].lsb = (((73 as i32)) as u8);
__init[0][21].msb = (((9 as i32)) as u8);
__init[0][22].lsb = (0 as u8);
__init[0][22].msb = (((11 as i32)) as u8);
__init[0][23].lsb = (((1 as i32)) as u8);
__init[0][23].msb = (((13 as i32)) as u8);
__init[0][24].lsb = (((89 as i32)) as u8);
__init[0][24].msb = (((15 as i32)) as u8);
__init[1][0].lsb = (((64 as i32)) as u8);
__init[1][0].msb = (0 as u8);
__init[1][1].lsb = (((76 as i32)) as u8);
__init[1][1].msb = (0 as u8);
__init[1][2].lsb = (((90 as i32)) as u8);
__init[1][2].msb = (0 as u8);
__init[1][3].lsb = (((107 as i32)) as u8);
__init[1][3].msb = (0 as u8);
__init[1][4].lsb = (((128 as i32)) as u8);
__init[1][4].msb = (0 as u8);
__init[1][5].lsb = (((152 as i32)) as u8);
__init[1][5].msb = (0 as u8);
__init[1][6].lsb = (((180 as i32)) as u8);
__init[1][6].msb = (0 as u8);
__init[1][7].lsb = (((213 as i32)) as u8);
__init[1][7].msb = (0 as u8);
__init[1][8].lsb = (((254 as i32)) as u8);
__init[1][8].msb = (0 as u8);
__init[1][9].lsb = (((46 as i32)) as u8);
__init[1][9].msb = (((1 as i32)) as u8);
__init[1][10].lsb = (((102 as i32)) as u8);
__init[1][10].msb = (((1 as i32)) as u8);
__init[1][11].lsb = (((169 as i32)) as u8);
__init[1][11].msb = (((1 as i32)) as u8);
__init[1][12].lsb = (((248 as i32)) as u8);
__init[1][12].msb = (((1 as i32)) as u8);
__init[1][13].lsb = (((86 as i32)) as u8);
__init[1][13].msb = (((2 as i32)) as u8);
__init[1][14].lsb = (((196 as i32)) as u8);
__init[1][14].msb = (((2 as i32)) as u8);
__init[1][15].lsb = (((79 as i32)) as u8);
__init[1][15].msb = (((3 as i32)) as u8);
__init[1][16].lsb = (((240 as i32)) as u8);
__init[1][16].msb = (((3 as i32)) as u8);
__init[1][17].lsb = (((174 as i32)) as u8);
__init[1][17].msb = (((4 as i32)) as u8);
__init[1][18].lsb = (((139 as i32)) as u8);
__init[1][18].msb = (((5 as i32)) as u8);
__init[1][19].lsb = (((142 as i32)) as u8);
__init[1][19].msb = (((6 as i32)) as u8);
__init[1][20].lsb = (((188 as i32)) as u8);
__init[1][20].msb = (((7 as i32)) as u8);
__init[1][21].lsb = (((86 as i32)) as u8);
__init[1][21].msb = (((9 as i32)) as u8);
__init[1][22].lsb = (((15 as i32)) as u8);
__init[1][22].msb = (((11 as i32)) as u8);
__init[1][23].lsb = (((19 as i32)) as u8);
__init[1][23].msb = (((13 as i32)) as u8);
__init[1][24].lsb = (((111 as i32)) as u8);
__init[1][24].msb = (((15 as i32)) as u8);
__init } };
    pub static mut comp_setting_table: [lpass_cdc_comp_setting; 3] = unsafe { { let mut __init: [lpass_cdc_comp_setting; 3] = core::mem::zeroed();
__init[0].upper_gain_int = (12 as i32);
__init[0].lower_gain_int = ((60 as i32)).wrapping_neg();
__init[0].ana_addr_map = (12 as i32);
__init[1].upper_gain_int = (0 as i32);
__init[1].lower_gain_int = ((60 as i32)).wrapping_neg();
__init[1].ana_addr_map = (12 as i32);
__init[2].upper_gain_int = (12 as i32);
__init[2].lower_gain_int = ((36 as i32)).wrapping_neg();
__init[2].ana_addr_map = (12 as i32);
__init } };
    pub static imped_table: [[lpass_cdc_rx_macro_reg_mask_val; 6]; 9] = unsafe { { let mut __init: [[lpass_cdc_rx_macro_reg_mask_val; 6]; 9] = core::mem::zeroed();
__init[0][0].reg = (((5140 as i32)) as u16);
__init[0][0].mask = (((255 as i32)) as u8);
__init[0][0].val = (((242 as i32)) as u8);
__init[0][1].reg = (((5152 as i32)) as u16);
__init[0][1].mask = (((255 as i32)) as u8);
__init[0][1].val = (((242 as i32)) as u8);
__init[0][2].reg = (((5156 as i32)) as u16);
__init[0][2].mask = (((1 as i32)) as u8);
__init[0][2].val = (0 as u8);
__init[0][3].reg = (((5332 as i32)) as u16);
__init[0][3].mask = (((255 as i32)) as u8);
__init[0][3].val = (((242 as i32)) as u8);
__init[0][4].reg = (((5344 as i32)) as u16);
__init[0][4].mask = (((255 as i32)) as u8);
__init[0][4].val = (((242 as i32)) as u8);
__init[0][5].reg = (((5348 as i32)) as u16);
__init[0][5].mask = (((1 as i32)) as u8);
__init[0][5].val = (0 as u8);
__init[1][0].reg = (((5140 as i32)) as u16);
__init[1][0].mask = (((255 as i32)) as u8);
__init[1][0].val = (((244 as i32)) as u8);
__init[1][1].reg = (((5152 as i32)) as u16);
__init[1][1].mask = (((255 as i32)) as u8);
__init[1][1].val = (((244 as i32)) as u8);
__init[1][2].reg = (((5156 as i32)) as u16);
__init[1][2].mask = (((1 as i32)) as u8);
__init[1][2].val = (0 as u8);
__init[1][3].reg = (((5332 as i32)) as u16);
__init[1][3].mask = (((255 as i32)) as u8);
__init[1][3].val = (((244 as i32)) as u8);
__init[1][4].reg = (((5344 as i32)) as u16);
__init[1][4].mask = (((255 as i32)) as u8);
__init[1][4].val = (((244 as i32)) as u8);
__init[1][5].reg = (((5348 as i32)) as u16);
__init[1][5].mask = (((1 as i32)) as u8);
__init[1][5].val = (0 as u8);
__init[2][0].reg = (((5140 as i32)) as u16);
__init[2][0].mask = (((255 as i32)) as u8);
__init[2][0].val = (((247 as i32)) as u8);
__init[2][1].reg = (((5152 as i32)) as u16);
__init[2][1].mask = (((255 as i32)) as u8);
__init[2][1].val = (((247 as i32)) as u8);
__init[2][2].reg = (((5156 as i32)) as u16);
__init[2][2].mask = (((1 as i32)) as u8);
__init[2][2].val = (((1 as i32)) as u8);
__init[2][3].reg = (((5332 as i32)) as u16);
__init[2][3].mask = (((255 as i32)) as u8);
__init[2][3].val = (((247 as i32)) as u8);
__init[2][4].reg = (((5344 as i32)) as u16);
__init[2][4].mask = (((255 as i32)) as u8);
__init[2][4].val = (((247 as i32)) as u8);
__init[2][5].reg = (((5348 as i32)) as u16);
__init[2][5].mask = (((1 as i32)) as u8);
__init[2][5].val = (((1 as i32)) as u8);
__init[3][0].reg = (((5140 as i32)) as u16);
__init[3][0].mask = (((255 as i32)) as u8);
__init[3][0].val = (((249 as i32)) as u8);
__init[3][1].reg = (((5152 as i32)) as u16);
__init[3][1].mask = (((255 as i32)) as u8);
__init[3][1].val = (((249 as i32)) as u8);
__init[3][2].reg = (((5156 as i32)) as u16);
__init[3][2].mask = (((1 as i32)) as u8);
__init[3][2].val = (0 as u8);
__init[3][3].reg = (((5332 as i32)) as u16);
__init[3][3].mask = (((255 as i32)) as u8);
__init[3][3].val = (((249 as i32)) as u8);
__init[3][4].reg = (((5344 as i32)) as u16);
__init[3][4].mask = (((255 as i32)) as u8);
__init[3][4].val = (((249 as i32)) as u8);
__init[3][5].reg = (((5348 as i32)) as u16);
__init[3][5].mask = (((1 as i32)) as u8);
__init[3][5].val = (0 as u8);
__init[4][0].reg = (((5140 as i32)) as u16);
__init[4][0].mask = (((255 as i32)) as u8);
__init[4][0].val = (((250 as i32)) as u8);
__init[4][1].reg = (((5152 as i32)) as u16);
__init[4][1].mask = (((255 as i32)) as u8);
__init[4][1].val = (((250 as i32)) as u8);
__init[4][2].reg = (((5156 as i32)) as u16);
__init[4][2].mask = (((1 as i32)) as u8);
__init[4][2].val = (0 as u8);
__init[4][3].reg = (((5332 as i32)) as u16);
__init[4][3].mask = (((255 as i32)) as u8);
__init[4][3].val = (((250 as i32)) as u8);
__init[4][4].reg = (((5344 as i32)) as u16);
__init[4][4].mask = (((255 as i32)) as u8);
__init[4][4].val = (((250 as i32)) as u8);
__init[4][5].reg = (((5348 as i32)) as u16);
__init[4][5].mask = (((1 as i32)) as u8);
__init[4][5].val = (0 as u8);
__init[5][0].reg = (((5140 as i32)) as u16);
__init[5][0].mask = (((255 as i32)) as u8);
__init[5][0].val = (((251 as i32)) as u8);
__init[5][1].reg = (((5152 as i32)) as u16);
__init[5][1].mask = (((255 as i32)) as u8);
__init[5][1].val = (((251 as i32)) as u8);
__init[5][2].reg = (((5156 as i32)) as u16);
__init[5][2].mask = (((1 as i32)) as u8);
__init[5][2].val = (0 as u8);
__init[5][3].reg = (((5332 as i32)) as u16);
__init[5][3].mask = (((255 as i32)) as u8);
__init[5][3].val = (((251 as i32)) as u8);
__init[5][4].reg = (((5344 as i32)) as u16);
__init[5][4].mask = (((255 as i32)) as u8);
__init[5][4].val = (((251 as i32)) as u8);
__init[5][5].reg = (((5348 as i32)) as u16);
__init[5][5].mask = (((1 as i32)) as u8);
__init[5][5].val = (0 as u8);
__init[6][0].reg = (((5140 as i32)) as u16);
__init[6][0].mask = (((255 as i32)) as u8);
__init[6][0].val = (((252 as i32)) as u8);
__init[6][1].reg = (((5152 as i32)) as u16);
__init[6][1].mask = (((255 as i32)) as u8);
__init[6][1].val = (((252 as i32)) as u8);
__init[6][2].reg = (((5156 as i32)) as u16);
__init[6][2].mask = (((1 as i32)) as u8);
__init[6][2].val = (0 as u8);
__init[6][3].reg = (((5332 as i32)) as u16);
__init[6][3].mask = (((255 as i32)) as u8);
__init[6][3].val = (((252 as i32)) as u8);
__init[6][4].reg = (((5344 as i32)) as u16);
__init[6][4].mask = (((255 as i32)) as u8);
__init[6][4].val = (((252 as i32)) as u8);
__init[6][5].reg = (((5348 as i32)) as u16);
__init[6][5].mask = (((1 as i32)) as u8);
__init[6][5].val = (0 as u8);
__init[7][0].reg = (((5140 as i32)) as u16);
__init[7][0].mask = (((255 as i32)) as u8);
__init[7][0].val = (((253 as i32)) as u8);
__init[7][1].reg = (((5152 as i32)) as u16);
__init[7][1].mask = (((255 as i32)) as u8);
__init[7][1].val = (((253 as i32)) as u8);
__init[7][2].reg = (((5156 as i32)) as u16);
__init[7][2].mask = (((1 as i32)) as u8);
__init[7][2].val = (0 as u8);
__init[7][3].reg = (((5332 as i32)) as u16);
__init[7][3].mask = (((255 as i32)) as u8);
__init[7][3].val = (((253 as i32)) as u8);
__init[7][4].reg = (((5344 as i32)) as u16);
__init[7][4].mask = (((255 as i32)) as u8);
__init[7][4].val = (((253 as i32)) as u8);
__init[7][5].reg = (((5348 as i32)) as u16);
__init[7][5].mask = (((1 as i32)) as u8);
__init[7][5].val = (0 as u8);
__init[8][0].reg = (((5140 as i32)) as u16);
__init[8][0].mask = (((255 as i32)) as u8);
__init[8][0].val = (((253 as i32)) as u8);
__init[8][1].reg = (((5152 as i32)) as u16);
__init[8][1].mask = (((255 as i32)) as u8);
__init[8][1].val = (((253 as i32)) as u8);
__init[8][2].reg = (((5156 as i32)) as u16);
__init[8][2].mask = (((1 as i32)) as u8);
__init[8][2].val = (((1 as i32)) as u8);
__init[8][3].reg = (((5332 as i32)) as u16);
__init[8][3].mask = (((255 as i32)) as u8);
__init[8][3].val = (((253 as i32)) as u8);
__init[8][4].reg = (((5344 as i32)) as u16);
__init[8][4].mask = (((255 as i32)) as u8);
__init[8][4].val = (((253 as i32)) as u8);
__init[8][5].reg = (((5348 as i32)) as u16);
__init[8][5].mask = (((1 as i32)) as u8);
__init[8][5].val = (((1 as i32)) as u8);
__init } };
    pub static mut sr_val_tbl: [interp_sample_rate; 11] = unsafe { { let mut __init: [interp_sample_rate; 11] = core::mem::zeroed();
__init[0].sample_rate = (8000 as i32);
__init[0].rate_val = (0 as i32);
__init[1].sample_rate = (16000 as i32);
__init[1].rate_val = (1 as i32);
__init[2].sample_rate = (32000 as i32);
__init[2].rate_val = (3 as i32);
__init[3].sample_rate = (48000 as i32);
__init[3].rate_val = (4 as i32);
__init[4].sample_rate = (96000 as i32);
__init[4].rate_val = (5 as i32);
__init[5].sample_rate = (192000 as i32);
__init[5].rate_val = (6 as i32);
__init[6].sample_rate = (384000 as i32);
__init[6].rate_val = (7 as i32);
__init[7].sample_rate = (44100 as i32);
__init[7].rate_val = (9 as i32);
__init[8].sample_rate = (88200 as i32);
__init[8].rate_val = (10 as i32);
__init[9].sample_rate = (176400 as i32);
__init[9].rate_val = (11 as i32);
__init[10].sample_rate = (352800 as i32);
__init[10].rate_val = (12 as i32);
__init } };
    pub static mut lpass_cdc_rx_macro_dai: [snd_soc_dai_driver; 7] = unsafe { { let mut __init: [snd_soc_dai_driver; 7] = core::mem::zeroed();
__init[0].name = ((b"rx_macro_rx1\0".as_ptr()) as *const u8);
__init[0].id = (((1 as i32)) as u32);
__init[0].playback.stream_name = ((b"RX_MACRO_AIF1 Playback\0".as_ptr()) as *const u8);
__init[0].playback.rates = (32490 as u32);
__init[0].playback.formats = (4294968388 as u64);
__init[0].playback.rate_max = (((384000 as i32)) as u32);
__init[0].playback.rate_min = (((8000 as i32)) as u32);
__init[0].playback.channels_min = (((1 as i32)) as u32);
__init[0].playback.channels_max = (((2 as i32)) as u32);
__init[0].ops = (((((&raw mut (lpass_cdc_rx_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[1].name = ((b"rx_macro_rx2\0".as_ptr()) as *const u8);
__init[1].id = (((2 as i32)) as u32);
__init[1].playback.stream_name = ((b"RX_MACRO_AIF2 Playback\0".as_ptr()) as *const u8);
__init[1].playback.rates = (32490 as u32);
__init[1].playback.formats = (4294968388 as u64);
__init[1].playback.rate_max = (((384000 as i32)) as u32);
__init[1].playback.rate_min = (((8000 as i32)) as u32);
__init[1].playback.channels_min = (((1 as i32)) as u32);
__init[1].playback.channels_max = (((2 as i32)) as u32);
__init[1].ops = (((((&raw mut (lpass_cdc_rx_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[2].name = ((b"rx_macro_rx3\0".as_ptr()) as *const u8);
__init[2].id = (((3 as i32)) as u32);
__init[2].playback.stream_name = ((b"RX_MACRO_AIF3 Playback\0".as_ptr()) as *const u8);
__init[2].playback.rates = (32490 as u32);
__init[2].playback.formats = (4294968388 as u64);
__init[2].playback.rate_max = (((384000 as i32)) as u32);
__init[2].playback.rate_min = (((8000 as i32)) as u32);
__init[2].playback.channels_min = (((1 as i32)) as u32);
__init[2].playback.channels_max = (((2 as i32)) as u32);
__init[2].ops = (((((&raw mut (lpass_cdc_rx_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[3].name = ((b"rx_macro_rx4\0".as_ptr()) as *const u8);
__init[3].id = (((4 as i32)) as u32);
__init[3].playback.stream_name = ((b"RX_MACRO_AIF4 Playback\0".as_ptr()) as *const u8);
__init[3].playback.rates = (32490 as u32);
__init[3].playback.formats = (4294968388 as u64);
__init[3].playback.rate_max = (((384000 as i32)) as u32);
__init[3].playback.rate_min = (((8000 as i32)) as u32);
__init[3].playback.channels_min = (((1 as i32)) as u32);
__init[3].playback.channels_max = (((2 as i32)) as u32);
__init[3].ops = (((((&raw mut (lpass_cdc_rx_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[4].name = ((b"rx_macro_echo\0".as_ptr()) as *const u8);
__init[4].id = (((5 as i32)) as u32);
__init[4].capture.stream_name = ((b"RX_AIF_ECHO Capture\0".as_ptr()) as *const u8);
__init[4].capture.rates = (138 as u32);
__init[4].capture.formats = (4294967364 as u64);
__init[4].capture.rate_max = (((48000 as i32)) as u32);
__init[4].capture.rate_min = (((8000 as i32)) as u32);
__init[4].capture.channels_min = (((1 as i32)) as u32);
__init[4].capture.channels_max = (((3 as i32)) as u32);
__init[4].ops = (((((&raw mut (lpass_cdc_rx_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[5].name = ((b"rx_macro_rx5\0".as_ptr()) as *const u8);
__init[5].id = (((6 as i32)) as u32);
__init[5].playback.stream_name = ((b"RX_MACRO_AIF5 Playback\0".as_ptr()) as *const u8);
__init[5].playback.rates = (32490 as u32);
__init[5].playback.formats = (4294968388 as u64);
__init[5].playback.rate_max = (((384000 as i32)) as u32);
__init[5].playback.rate_min = (((8000 as i32)) as u32);
__init[5].playback.channels_min = (((1 as i32)) as u32);
__init[5].playback.channels_max = (((4 as i32)) as u32);
__init[5].ops = (((((&raw mut (lpass_cdc_rx_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init[6].name = ((b"rx_macro_rx6\0".as_ptr()) as *const u8);
__init[6].id = (((7 as i32)) as u32);
__init[6].playback.stream_name = ((b"RX_MACRO_AIF6 Playback\0".as_ptr()) as *const u8);
__init[6].playback.rates = (32490 as u32);
__init[6].playback.formats = (4294968388 as u64);
__init[6].playback.rate_max = (((384000 as i32)) as u32);
__init[6].playback.rate_min = (((8000 as i32)) as u32);
__init[6].playback.channels_min = (((1 as i32)) as u32);
__init[6].playback.channels_max = (((4 as i32)) as u32);
__init[6].ops = (((((&raw mut (lpass_cdc_rx_macro_dai_ops))) as *mut snd_soc_dai_ops)) as *const snd_soc_dai_ops);
__init } };
    pub static digital_gain: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((8u64)) as u32);
__init[2] = (0 as u32);
__init[3] = (((1 as i32)) as u32);
__init } };
    pub static mut rx_int_mix_mux_text: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX0\0".as_ptr()) as *const u8);
__init[2] = ((b"RX1\0".as_ptr()) as *const u8);
__init[3] = ((b"RX2\0".as_ptr()) as *const u8);
__init[4] = ((b"RX3\0".as_ptr()) as *const u8);
__init[5] = ((b"RX4\0".as_ptr()) as *const u8);
__init[6] = ((b"RX5\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_prim_mix_text: [*const u8; 11] = unsafe { { let mut __init: [*const u8; 11] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"DEC0\0".as_ptr()) as *const u8);
__init[2] = ((b"DEC1\0".as_ptr()) as *const u8);
__init[3] = ((b"IIR0\0".as_ptr()) as *const u8);
__init[4] = ((b"IIR1\0".as_ptr()) as *const u8);
__init[5] = ((b"RX0\0".as_ptr()) as *const u8);
__init[6] = ((b"RX1\0".as_ptr()) as *const u8);
__init[7] = ((b"RX2\0".as_ptr()) as *const u8);
__init[8] = ((b"RX3\0".as_ptr()) as *const u8);
__init[9] = ((b"RX4\0".as_ptr()) as *const u8);
__init[10] = ((b"RX5\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_sidetone_mix_text: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"SRC0\0".as_ptr()) as *const u8);
__init[2] = ((b"SRC1\0".as_ptr()) as *const u8);
__init[3] = ((b"SRC_SUM\0".as_ptr()) as *const u8);
__init } };
    pub static mut iir_inp_mux_text: [*const u8; 11] = unsafe { { let mut __init: [*const u8; 11] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"DEC0\0".as_ptr()) as *const u8);
__init[2] = ((b"DEC1\0".as_ptr()) as *const u8);
__init[3] = ((b"DEC2\0".as_ptr()) as *const u8);
__init[4] = ((b"DEC3\0".as_ptr()) as *const u8);
__init[5] = ((b"RX0\0".as_ptr()) as *const u8);
__init[6] = ((b"RX1\0".as_ptr()) as *const u8);
__init[7] = ((b"RX2\0".as_ptr()) as *const u8);
__init[8] = ((b"RX3\0".as_ptr()) as *const u8);
__init[9] = ((b"RX4\0".as_ptr()) as *const u8);
__init[10] = ((b"RX5\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_int_dem_inp_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"NORMAL_DSM_OUT\0".as_ptr()) as *const u8);
__init[1] = ((b"CLSH_DSM_OUT\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_int0_1_interp_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX INT0_1 MIX1\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_int1_1_interp_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX INT1_1 MIX1\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_int2_1_interp_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX INT2_1 MIX1\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_int0_2_interp_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX INT0_2 MUX\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_int1_2_interp_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX INT1_2 MUX\0".as_ptr()) as *const u8);
__init } };
    pub static mut rx_int2_2_interp_mux_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX INT2_2 MUX\0".as_ptr()) as *const u8);
__init } };
    pub static mut lpass_cdc_rx_macro_mux_text: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[2] = ((b"AIF2_PB\0".as_ptr()) as *const u8);
__init[3] = ((b"AIF3_PB\0".as_ptr()) as *const u8);
__init[4] = ((b"AIF4_PB\0".as_ptr()) as *const u8);
__init } };
    pub static mut lpass_cdc_rx_macro_ear_mode_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"OFF\0".as_ptr()) as *const u8);
__init[1] = ((b"ON\0".as_ptr()) as *const u8);
__init } };
    pub static lpass_cdc_rx_macro_ear_mode_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((2 as i32)) as u32);
__init.texts = (((&raw mut (lpass_cdc_rx_macro_ear_mode_text))) as *const *const u8);
__init } };
    pub static mut lpass_cdc_rx_macro_hph_hd2_mode_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"OFF\0".as_ptr()) as *const u8);
__init[1] = ((b"ON\0".as_ptr()) as *const u8);
__init } };
    pub static lpass_cdc_rx_macro_hph_hd2_mode_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((2 as i32)) as u32);
__init.texts = (((&raw mut (lpass_cdc_rx_macro_hph_hd2_mode_text))) as *const *const u8);
__init } };
    pub static mut lpass_cdc_rx_macro_hph_pwr_mode_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"ULP\0".as_ptr()) as *const u8);
__init[1] = ((b"LOHIFI\0".as_ptr()) as *const u8);
__init } };
    pub static lpass_cdc_rx_macro_hph_pwr_mode_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((2 as i32)) as u32);
__init.texts = (((&raw mut (lpass_cdc_rx_macro_hph_pwr_mode_text))) as *const *const u8);
__init } };
    pub static mut lpass_cdc_rx_macro_vbat_bcl_gsm_mode_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"OFF\0".as_ptr()) as *const u8);
__init[1] = ((b"ON\0".as_ptr()) as *const u8);
__init } };
    pub static lpass_cdc_rx_macro_vbat_bcl_gsm_mode_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((2 as i32)) as u32);
__init.texts = (((&raw mut (lpass_cdc_rx_macro_vbat_bcl_gsm_mode_text))) as *const *const u8);
__init } };
    pub static mut lpass_cdc_rx_macro_fir_filter_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"OFF\0".as_ptr()) as *const u8);
__init[1] = ((b"ON\0".as_ptr()) as *const u8);
__init } };
    pub static lpass_cdc_rx_macro_fir_filter_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((2 as i32)) as u32);
__init.texts = (((&raw mut (lpass_cdc_rx_macro_fir_filter_text))) as *const *const u8);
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
    pub static rx_int2_1_vbat_mix_switch: core::mem::MaybeUninit<[snd_kcontrol_new; 1]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 1]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"RX AUX VBAT Enable\0".as_ptr()) as *const u8);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_dapm_get_volsw);
(*__p)[0].put = Some(snd_soc_dapm_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_0))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut hph_idle_detect_text: [*const u8; 2] = unsafe { { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"OFF\0".as_ptr()) as *const u8);
__init[1] = ((b"ON\0".as_ptr()) as *const u8);
__init } };
    pub static hph_idle_detect_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (hph_idle_detect_text))) as *const *const u8);
__init } };
    pub static rx_int0_2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4484 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((7 as u64)) as u32);
__init.texts = (((&raw mut (rx_int_mix_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static rx_int0_2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int0_2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int0_2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int1_2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4492 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((7 as u64)) as u32);
__init.texts = (((&raw mut (rx_int_mix_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static rx_int1_2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int1_2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int1_2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int2_2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4500 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((7 as u64)) as u32);
__init.texts = (((&raw mut (rx_int_mix_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static rx_int2_2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int2_2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int2_2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int0_1_mix_inp0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4480 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (rx_prim_mix_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx_int0_1_mix_inp0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int0_1_mix_inp0\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int0_1_mix_inp0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int0_1_mix_inp1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4480 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (rx_prim_mix_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx_int0_1_mix_inp1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int0_1_mix_inp1\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int0_1_mix_inp1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int0_1_mix_inp2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4484 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (rx_prim_mix_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx_int0_1_mix_inp2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int0_1_mix_inp2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int0_1_mix_inp2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int1_1_mix_inp0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4488 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (rx_prim_mix_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx_int1_1_mix_inp0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int1_1_mix_inp0\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int1_1_mix_inp0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int1_1_mix_inp1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4488 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (rx_prim_mix_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx_int1_1_mix_inp1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int1_1_mix_inp1\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int1_1_mix_inp1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int1_1_mix_inp2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4492 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (rx_prim_mix_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx_int1_1_mix_inp2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int1_1_mix_inp2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int1_1_mix_inp2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int2_1_mix_inp0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4496 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (rx_prim_mix_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx_int2_1_mix_inp0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int2_1_mix_inp0\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int2_1_mix_inp0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int2_1_mix_inp1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4496 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (rx_prim_mix_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx_int2_1_mix_inp1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int2_1_mix_inp1\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int2_1_mix_inp1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int2_1_mix_inp2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4500 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (rx_prim_mix_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static rx_int2_1_mix_inp2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int2_1_mix_inp2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int2_1_mix_inp2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int0_mix2_inp_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4512 as i32);
__init.shift_l = (((2 as i32)) as u8);
__init.shift_r = (((2 as i32)) as u8);
__init.items = (((4 as u64)) as u32);
__init.texts = (((&raw mut (rx_sidetone_mix_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static rx_int0_mix2_inp_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int0_mix2_inp\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int0_mix2_inp_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int1_mix2_inp_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4512 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((4 as u64)) as u32);
__init.texts = (((&raw mut (rx_sidetone_mix_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static rx_int1_mix2_inp_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int1_mix2_inp\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int1_mix2_inp_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int2_mix2_inp_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4512 as i32);
__init.shift_l = (((6 as i32)) as u8);
__init.shift_r = (((6 as i32)) as u8);
__init.items = (((4 as u64)) as u32);
__init.texts = (((&raw mut (rx_sidetone_mix_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static rx_int2_mix2_inp_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int2_mix2_inp\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int2_mix2_inp_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static iir0_inp0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (6912 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (iir_inp_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static iir0_inp0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"iir0_inp0\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (iir0_inp0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static iir0_inp1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (6916 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (iir_inp_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static iir0_inp1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"iir0_inp1\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (iir0_inp1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static iir0_inp2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (6920 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (iir_inp_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static iir0_inp2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"iir0_inp2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (iir0_inp2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static iir0_inp3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (6924 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (iir_inp_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static iir0_inp3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"iir0_inp3\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (iir0_inp3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static iir1_inp0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (6928 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (iir_inp_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static iir1_inp0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"iir1_inp0\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (iir1_inp0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static iir1_inp1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (6932 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (iir_inp_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static iir1_inp1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"iir1_inp1\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (iir1_inp1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static iir1_inp2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (6936 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (iir_inp_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static iir1_inp2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"iir1_inp2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (iir1_inp2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static iir1_inp3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (6940 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((11 as u64)) as u32);
__init.texts = (((&raw mut (iir_inp_mux_text))) as *const *const u8);
__init.mask = (((15 as u64)) as u32);
__init } };
    pub static iir1_inp3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"iir1_inp3\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (iir1_inp3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int0_1_interp_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (rx_int0_1_interp_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static rx_int0_1_interp_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int0_1_interp\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int0_1_interp_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int1_1_interp_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (rx_int1_1_interp_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static rx_int1_1_interp_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int1_1_interp\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int1_1_interp_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int2_1_interp_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (rx_int2_1_interp_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static rx_int2_1_interp_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int2_1_interp\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int2_1_interp_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int0_2_interp_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (rx_int0_2_interp_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static rx_int0_2_interp_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int0_2_interp\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int0_2_interp_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int1_2_interp_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (rx_int1_2_interp_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static rx_int1_2_interp_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int1_2_interp\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int1_2_interp_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int2_2_interp_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (rx_int2_2_interp_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static rx_int2_2_interp_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int2_2_interp\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int2_2_interp_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int0_dem_inp_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (5128 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (rx_int_dem_inp_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static rx_int0_dem_inp_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int0_dem_inp\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_rx_macro_int_dem_inp_mux_put);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int0_dem_inp_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_int1_dem_inp_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (5320 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((2 as u64)) as u32);
__init.texts = (((&raw mut (rx_int_dem_inp_mux_text))) as *const *const u8);
__init.mask = (((1 as u64)) as u32);
__init } };
    pub static rx_int1_dem_inp_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"rx_int1_dem_inp\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(lpass_cdc_rx_macro_int_dem_inp_mux_put);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_int1_dem_inp_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_rx_macro_rx0_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((5 as u64)) as u32);
__init.texts = (((&raw mut (lpass_cdc_rx_macro_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static lpass_cdc_rx_macro_rx0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"lpass_cdc_rx_macro_rx0\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(lpass_cdc_rx_macro_mux_get);
(*__p).put = Some(lpass_cdc_rx_macro_mux_put);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_rx_macro_rx0_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_rx_macro_rx1_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((5 as u64)) as u32);
__init.texts = (((&raw mut (lpass_cdc_rx_macro_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static lpass_cdc_rx_macro_rx1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"lpass_cdc_rx_macro_rx1\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(lpass_cdc_rx_macro_mux_get);
(*__p).put = Some(lpass_cdc_rx_macro_mux_put);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_rx_macro_rx1_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_rx_macro_rx2_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((5 as u64)) as u32);
__init.texts = (((&raw mut (lpass_cdc_rx_macro_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static lpass_cdc_rx_macro_rx2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"lpass_cdc_rx_macro_rx2\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(lpass_cdc_rx_macro_mux_get);
(*__p).put = Some(lpass_cdc_rx_macro_mux_put);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_rx_macro_rx2_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_rx_macro_rx3_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((5 as u64)) as u32);
__init.texts = (((&raw mut (lpass_cdc_rx_macro_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static lpass_cdc_rx_macro_rx3_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"lpass_cdc_rx_macro_rx3\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(lpass_cdc_rx_macro_mux_get);
(*__p).put = Some(lpass_cdc_rx_macro_mux_put);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_rx_macro_rx3_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_rx_macro_rx4_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((5 as u64)) as u32);
__init.texts = (((&raw mut (lpass_cdc_rx_macro_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static lpass_cdc_rx_macro_rx4_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"lpass_cdc_rx_macro_rx4\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(lpass_cdc_rx_macro_mux_get);
(*__p).put = Some(lpass_cdc_rx_macro_mux_put);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_rx_macro_rx4_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_rx_macro_rx5_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((5 as u64)) as u32);
__init.texts = (((&raw mut (lpass_cdc_rx_macro_mux_text))) as *const *const u8);
__init.mask = (((7 as u64)) as u32);
__init } };
    pub static lpass_cdc_rx_macro_rx5_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"lpass_cdc_rx_macro_rx5\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(lpass_cdc_rx_macro_mux_get);
(*__p).put = Some(lpass_cdc_rx_macro_mux_put);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_rx_macro_rx5_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut rx_echo_mux_text: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"ZERO\0".as_ptr()) as *const u8);
__init[1] = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[2] = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[3] = ((b"RX_MIX2\0".as_ptr()) as *const u8);
__init } };
    pub static rx_mix_tx2_mux_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4508 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((4 as i32)) as u32);
__init.texts = (((&raw mut (rx_echo_mux_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static rx_mix_tx2_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"RX MIX TX2_MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_mix_tx2_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_mix_tx1_mux_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4504 as i32);
__init.shift_l = (0 as u8);
__init.shift_r = (0 as u8);
__init.items = (((4 as i32)) as u32);
__init.texts = (((&raw mut (rx_echo_mux_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static rx_mix_tx1_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"RX MIX TX1_MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_mix_tx1_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static rx_mix_tx0_mux_enum: soc_enum = unsafe { { let mut __init: soc_enum = core::mem::zeroed();
__init.reg = (4504 as i32);
__init.shift_l = (((4 as i32)) as u8);
__init.shift_r = (((4 as i32)) as u8);
__init.items = (((4 as i32)) as u32);
__init.texts = (((&raw mut (rx_echo_mux_text))) as *const *const u8);
__init.mask = (((3 as u64)) as u32);
__init } };
    pub static rx_mix_tx0_mux: core::mem::MaybeUninit<snd_kcontrol_new> = unsafe { { let mut __init = core::mem::MaybeUninit::<snd_kcontrol_new>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).iface = (2 as i32);
(*__p).name = ((b"RX MIX TX0_MUX Mux\0".as_ptr()) as *const u8);
(*__p).info = Some(snd_soc_info_enum_double);
(*__p).get = Some(snd_soc_dapm_get_enum_double);
(*__p).put = Some(snd_soc_dapm_put_enum_double);
*((&raw mut (*__p).private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (rx_mix_tx0_mux_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static mut lpass_cdc_rx_macro_dai_ops: snd_soc_dai_ops = unsafe { { let mut __init: snd_soc_dai_ops = core::mem::zeroed();
__init.hw_params = Some(lpass_cdc_rx_macro_hw_params);
__init.get_channel_map = Some(lpass_cdc_rx_macro_get_channel_map);
__init } };
    pub static mut __kforge_cl_1: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (5140 as i32);
__init.rreg = (5140 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_2: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (5332 as i32);
__init.rreg = (5332 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_3: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (5524 as i32);
__init.rreg = (5524 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_4: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (5152 as i32);
__init.rreg = (5152 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_5: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (5344 as i32);
__init.rreg = (5344 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_6: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (5536 as i32);
__init.rreg = (5536 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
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
    pub static mut __kforge_cl_8: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_10: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = ((1 as i32)).wrapping_neg();
__init.rreg = ((1 as i32)).wrapping_neg();
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (200 as i32);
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
__init.max = (200 as i32);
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
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_14: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (6660 as i32);
__init.rreg = (6660 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_15: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (6664 as i32);
__init.rreg = (6664 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_16: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (6668 as i32);
__init.rreg = (6668 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_17: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (6672 as i32);
__init.rreg = (6672 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_18: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (6788 as i32);
__init.rreg = (6788 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_19: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (6792 as i32);
__init.rreg = (6792 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_20: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (6796 as i32);
__init.rreg = (6796 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_21: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (6800 as i32);
__init.rreg = (6800 as i32);
__init.min = ((84 as i32)).wrapping_neg();
__init.max = (40 as i32);
__init.sign_bit = (((7 as i32)) as u32);
__init } };
    pub static mut __kforge_cl_22: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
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
    pub static mut __kforge_cl_23: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (((1 as i32)) as u32);
__init.rshift = (((1 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_24: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (((2 as i32)) as u32);
__init.rshift = (((2 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_25: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (((3 as i32)) as u32);
__init.rshift = (((3 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_26: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (0 as i32);
__init.rreg = (0 as i32);
__init.shift = (((4 as i32)) as u32);
__init.rshift = (((4 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_27: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1 as i32);
__init.rreg = (1 as i32);
__init.shift = (0 as u32);
__init.rshift = (0 as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_28: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1 as i32);
__init.rreg = (1 as i32);
__init.shift = (((1 as i32)) as u32);
__init.rshift = (((1 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_29: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1 as i32);
__init.rreg = (1 as i32);
__init.shift = (((2 as i32)) as u32);
__init.rshift = (((2 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_30: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1 as i32);
__init.rreg = (1 as i32);
__init.shift = (((3 as i32)) as u32);
__init.rshift = (((3 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_31: soc_mixer_control = unsafe { { let mut __init: soc_mixer_control = core::mem::zeroed();
__init.reg = (1 as i32);
__init.rreg = (1 as i32);
__init.shift = (((4 as i32)) as u32);
__init.rshift = (((4 as i32)) as u32);
__init.min = (0 as i32);
__init.max = (1 as i32);
__init.sign_bit = (0 as u32);
soc_mixer_control::__bf_set_invert(&raw mut __init, (0 as u32));
soc_mixer_control::__bf_set_autodisable(&raw mut __init, (0 as u32));
__init } };
    pub static mut __kforge_cl_32: lpass_cdc_rx_macro_iir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_iir_filter_ctl = core::mem::zeroed();
__init.iir_idx = (0 as u32);
__init.band_idx = (0 as u32);
__init.bytes_ext.max = (((20 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_33: lpass_cdc_rx_macro_iir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_iir_filter_ctl = core::mem::zeroed();
__init.iir_idx = (0 as u32);
__init.band_idx = (((1 as i32)) as u32);
__init.bytes_ext.max = (((20 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_34: lpass_cdc_rx_macro_iir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_iir_filter_ctl = core::mem::zeroed();
__init.iir_idx = (0 as u32);
__init.band_idx = (((2 as i32)) as u32);
__init.bytes_ext.max = (((20 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_35: lpass_cdc_rx_macro_iir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_iir_filter_ctl = core::mem::zeroed();
__init.iir_idx = (0 as u32);
__init.band_idx = (((3 as i32)) as u32);
__init.bytes_ext.max = (((20 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_36: lpass_cdc_rx_macro_iir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_iir_filter_ctl = core::mem::zeroed();
__init.iir_idx = (0 as u32);
__init.band_idx = (((4 as i32)) as u32);
__init.bytes_ext.max = (((20 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_37: lpass_cdc_rx_macro_iir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_iir_filter_ctl = core::mem::zeroed();
__init.iir_idx = (((1 as i32)) as u32);
__init.band_idx = (0 as u32);
__init.bytes_ext.max = (((20 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_38: lpass_cdc_rx_macro_iir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_iir_filter_ctl = core::mem::zeroed();
__init.iir_idx = (((1 as i32)) as u32);
__init.band_idx = (((1 as i32)) as u32);
__init.bytes_ext.max = (((20 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_39: lpass_cdc_rx_macro_iir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_iir_filter_ctl = core::mem::zeroed();
__init.iir_idx = (((1 as i32)) as u32);
__init.band_idx = (((2 as i32)) as u32);
__init.bytes_ext.max = (((20 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_40: lpass_cdc_rx_macro_iir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_iir_filter_ctl = core::mem::zeroed();
__init.iir_idx = (((1 as i32)) as u32);
__init.band_idx = (((3 as i32)) as u32);
__init.bytes_ext.max = (((20 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_41: lpass_cdc_rx_macro_iir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_iir_filter_ctl = core::mem::zeroed();
__init.iir_idx = (((1 as i32)) as u32);
__init.band_idx = (((4 as i32)) as u32);
__init.bytes_ext.max = (((20 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_42: lpass_cdc_rx_macro_fir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_fir_filter_ctl = core::mem::zeroed();
__init.path_idx = (0 as u32);
__init.grp_idx = (0 as u32);
__init.bytes_ext.max = (((404 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_43: lpass_cdc_rx_macro_fir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_fir_filter_ctl = core::mem::zeroed();
__init.path_idx = (0 as u32);
__init.grp_idx = (((1 as i32)) as u32);
__init.bytes_ext.max = (((404 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_44: lpass_cdc_rx_macro_fir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_fir_filter_ctl = core::mem::zeroed();
__init.path_idx = (((1 as i32)) as u32);
__init.grp_idx = (0 as u32);
__init.bytes_ext.max = (((404 as u64)) as i32);
__init } };
    pub static mut __kforge_cl_45: lpass_cdc_rx_macro_fir_filter_ctl = unsafe { { let mut __init: lpass_cdc_rx_macro_fir_filter_ctl = core::mem::zeroed();
__init.path_idx = (((1 as i32)) as u32);
__init.grp_idx = (((1 as i32)) as u32);
__init.bytes_ext.max = (((404 as u64)) as i32);
__init } };
    pub static lpass_cdc_rx_macro_snd_controls: core::mem::MaybeUninit<[snd_kcontrol_new; 51]> = unsafe { { let mut __init = core::mem::MaybeUninit::<[snd_kcontrol_new; 51]>::zeroed(); let __p = __init.as_mut_ptr();
(*__p)[0].iface = (2 as i32);
(*__p)[0].name = ((b"RX_RX0 Digital Volume\0".as_ptr()) as *const u8);
(*__p)[0].access = (((19 as i32)) as u32);
(*__p)[0].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[0].info = Some(snd_soc_info_volsw);
(*__p)[0].get = Some(snd_soc_get_volsw);
(*__p)[0].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[0].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_1))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[1].iface = (2 as i32);
(*__p)[1].name = ((b"RX_RX1 Digital Volume\0".as_ptr()) as *const u8);
(*__p)[1].access = (((19 as i32)) as u32);
(*__p)[1].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[1].info = Some(snd_soc_info_volsw);
(*__p)[1].get = Some(snd_soc_get_volsw);
(*__p)[1].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[1].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_2))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[2].iface = (2 as i32);
(*__p)[2].name = ((b"RX_RX2 Digital Volume\0".as_ptr()) as *const u8);
(*__p)[2].access = (((19 as i32)) as u32);
(*__p)[2].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[2].info = Some(snd_soc_info_volsw);
(*__p)[2].get = Some(snd_soc_get_volsw);
(*__p)[2].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[2].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_3))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[3].iface = (2 as i32);
(*__p)[3].name = ((b"RX_RX0 Mix Digital Volume\0".as_ptr()) as *const u8);
(*__p)[3].access = (((19 as i32)) as u32);
(*__p)[3].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[3].info = Some(snd_soc_info_volsw);
(*__p)[3].get = Some(snd_soc_get_volsw);
(*__p)[3].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[3].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_4))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[4].iface = (2 as i32);
(*__p)[4].name = ((b"RX_RX1 Mix Digital Volume\0".as_ptr()) as *const u8);
(*__p)[4].access = (((19 as i32)) as u32);
(*__p)[4].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[4].info = Some(snd_soc_info_volsw);
(*__p)[4].get = Some(snd_soc_get_volsw);
(*__p)[4].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[4].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_5))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[5].iface = (2 as i32);
(*__p)[5].name = ((b"RX_RX2 Mix Digital Volume\0".as_ptr()) as *const u8);
(*__p)[5].access = (((19 as i32)) as u32);
(*__p)[5].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[5].info = Some(snd_soc_info_volsw);
(*__p)[5].get = Some(snd_soc_get_volsw);
(*__p)[5].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[5].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_6))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[6].iface = (2 as i32);
(*__p)[6].name = ((b"RX_COMP1 Switch\0".as_ptr()) as *const u8);
(*__p)[6].info = Some(snd_soc_info_volsw);
(*__p)[6].get = Some(lpass_cdc_rx_macro_get_compander);
(*__p)[6].put = Some(lpass_cdc_rx_macro_set_compander);
*((&raw mut (*__p)[6].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_7))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[7].iface = (2 as i32);
(*__p)[7].name = ((b"RX_COMP2 Switch\0".as_ptr()) as *const u8);
(*__p)[7].info = Some(snd_soc_info_volsw);
(*__p)[7].get = Some(lpass_cdc_rx_macro_get_compander);
(*__p)[7].put = Some(lpass_cdc_rx_macro_set_compander);
*((&raw mut (*__p)[7].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_8))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[8].iface = (2 as i32);
(*__p)[8].name = ((b"RX_HPH PCM\0".as_ptr()) as *const u8);
(*__p)[8].info = Some(snd_soc_info_volsw);
(*__p)[8].get = Some(lpass_cdc_rx_macro_get_pcm_path);
(*__p)[8].put = Some(lpass_cdc_rx_macro_put_pcm_path);
*((&raw mut (*__p)[8].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_9))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[9].iface = (2 as i32);
(*__p)[9].name = ((b"RX0 FIR Coeff Num\0".as_ptr()) as *const u8);
(*__p)[9].info = Some(snd_soc_info_volsw);
(*__p)[9].get = Some(lpass_cdc_rx_macro_fir_coeff_num_get);
(*__p)[9].put = Some(lpass_cdc_rx_macro_fir_coeff_num_put);
*((&raw mut (*__p)[9].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_10))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[10].iface = (2 as i32);
(*__p)[10].name = ((b"RX1 FIR Coeff Num\0".as_ptr()) as *const u8);
(*__p)[10].info = Some(snd_soc_info_volsw);
(*__p)[10].get = Some(lpass_cdc_rx_macro_fir_coeff_num_get);
(*__p)[10].put = Some(lpass_cdc_rx_macro_fir_coeff_num_put);
*((&raw mut (*__p)[10].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_11))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[11].iface = (2 as i32);
(*__p)[11].name = ((b"HPH Idle Detect\0".as_ptr()) as *const u8);
(*__p)[11].info = Some(snd_soc_info_enum_double);
(*__p)[11].get = Some(lpass_cdc_rx_macro_hph_idle_detect_get);
(*__p)[11].put = Some(lpass_cdc_rx_macro_hph_idle_detect_put);
*((&raw mut (*__p)[11].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (hph_idle_detect_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[12].iface = (2 as i32);
(*__p)[12].name = ((b"RX_EAR Mode\0".as_ptr()) as *const u8);
(*__p)[12].info = Some(snd_soc_info_enum_double);
(*__p)[12].get = Some(lpass_cdc_rx_macro_get_ear_mode);
(*__p)[12].put = Some(lpass_cdc_rx_macro_put_ear_mode);
*((&raw mut (*__p)[12].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_rx_macro_ear_mode_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[13].iface = (2 as i32);
(*__p)[13].name = ((b"RX_FIR Filter\0".as_ptr()) as *const u8);
(*__p)[13].info = Some(snd_soc_info_enum_double);
(*__p)[13].get = Some(lpass_cdc_rx_macro_fir_filter_enable_get);
(*__p)[13].put = Some(lpass_cdc_rx_macro_fir_filter_enable_put);
*((&raw mut (*__p)[13].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_rx_macro_fir_filter_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[14].iface = (2 as i32);
(*__p)[14].name = ((b"RX_HPH HD2 Mode\0".as_ptr()) as *const u8);
(*__p)[14].info = Some(snd_soc_info_enum_double);
(*__p)[14].get = Some(lpass_cdc_rx_macro_get_hph_hd2_mode);
(*__p)[14].put = Some(lpass_cdc_rx_macro_put_hph_hd2_mode);
*((&raw mut (*__p)[14].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_rx_macro_hph_hd2_mode_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[15].iface = (2 as i32);
(*__p)[15].name = ((b"RX_HPH_PWR_MODE\0".as_ptr()) as *const u8);
(*__p)[15].info = Some(snd_soc_info_enum_double);
(*__p)[15].get = Some(lpass_cdc_rx_macro_get_hph_pwr_mode);
(*__p)[15].put = Some(lpass_cdc_rx_macro_put_hph_pwr_mode);
*((&raw mut (*__p)[15].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_rx_macro_hph_pwr_mode_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[16].iface = (2 as i32);
(*__p)[16].name = ((b"RX_GSM mode Enable\0".as_ptr()) as *const u8);
(*__p)[16].info = Some(snd_soc_info_enum_double);
(*__p)[16].get = Some(lpass_cdc_rx_macro_vbat_bcl_gsm_mode_func_get);
(*__p)[16].put = Some(lpass_cdc_rx_macro_vbat_bcl_gsm_mode_func_put);
*((&raw mut (*__p)[16].private_value) as *mut *const core::ffi::c_void) = (((((((&raw const (lpass_cdc_rx_macro_vbat_bcl_gsm_mode_enum))) as *const soc_enum)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[17].iface = (2 as i32);
(*__p)[17].name = ((b"RX_Softclip Enable\0".as_ptr()) as *const u8);
(*__p)[17].info = Some(snd_soc_info_volsw);
(*__p)[17].get = Some(lpass_cdc_rx_macro_soft_clip_enable_get);
(*__p)[17].put = Some(lpass_cdc_rx_macro_soft_clip_enable_put);
*((&raw mut (*__p)[17].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_12))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[18].iface = (2 as i32);
(*__p)[18].name = ((b"AUX_HPF Enable\0".as_ptr()) as *const u8);
(*__p)[18].info = Some(snd_soc_info_volsw);
(*__p)[18].get = Some(lpass_cdc_rx_macro_aux_hpf_mode_get);
(*__p)[18].put = Some(lpass_cdc_rx_macro_aux_hpf_mode_put);
*((&raw mut (*__p)[18].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_13))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[19].iface = (2 as i32);
(*__p)[19].name = ((b"IIR0 INP0 Volume\0".as_ptr()) as *const u8);
(*__p)[19].access = (((19 as i32)) as u32);
(*__p)[19].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[19].info = Some(snd_soc_info_volsw);
(*__p)[19].get = Some(snd_soc_get_volsw);
(*__p)[19].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[19].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_14))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[20].iface = (2 as i32);
(*__p)[20].name = ((b"IIR0 INP1 Volume\0".as_ptr()) as *const u8);
(*__p)[20].access = (((19 as i32)) as u32);
(*__p)[20].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[20].info = Some(snd_soc_info_volsw);
(*__p)[20].get = Some(snd_soc_get_volsw);
(*__p)[20].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[20].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_15))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[21].iface = (2 as i32);
(*__p)[21].name = ((b"IIR0 INP2 Volume\0".as_ptr()) as *const u8);
(*__p)[21].access = (((19 as i32)) as u32);
(*__p)[21].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[21].info = Some(snd_soc_info_volsw);
(*__p)[21].get = Some(snd_soc_get_volsw);
(*__p)[21].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[21].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_16))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[22].iface = (2 as i32);
(*__p)[22].name = ((b"IIR0 INP3 Volume\0".as_ptr()) as *const u8);
(*__p)[22].access = (((19 as i32)) as u32);
(*__p)[22].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[22].info = Some(snd_soc_info_volsw);
(*__p)[22].get = Some(snd_soc_get_volsw);
(*__p)[22].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[22].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_17))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[23].iface = (2 as i32);
(*__p)[23].name = ((b"IIR1 INP0 Volume\0".as_ptr()) as *const u8);
(*__p)[23].access = (((19 as i32)) as u32);
(*__p)[23].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[23].info = Some(snd_soc_info_volsw);
(*__p)[23].get = Some(snd_soc_get_volsw);
(*__p)[23].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[23].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_18))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[24].iface = (2 as i32);
(*__p)[24].name = ((b"IIR1 INP1 Volume\0".as_ptr()) as *const u8);
(*__p)[24].access = (((19 as i32)) as u32);
(*__p)[24].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[24].info = Some(snd_soc_info_volsw);
(*__p)[24].get = Some(snd_soc_get_volsw);
(*__p)[24].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[24].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_19))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[25].iface = (2 as i32);
(*__p)[25].name = ((b"IIR1 INP2 Volume\0".as_ptr()) as *const u8);
(*__p)[25].access = (((19 as i32)) as u32);
(*__p)[25].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[25].info = Some(snd_soc_info_volsw);
(*__p)[25].get = Some(snd_soc_get_volsw);
(*__p)[25].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[25].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_20))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[26].iface = (2 as i32);
(*__p)[26].name = ((b"IIR1 INP3 Volume\0".as_ptr()) as *const u8);
(*__p)[26].access = (((19 as i32)) as u32);
(*__p)[26].tlv.p = (((&raw const (digital_gain))) as *const u32);
(*__p)[26].info = Some(snd_soc_info_volsw);
(*__p)[26].get = Some(snd_soc_get_volsw);
(*__p)[26].put = Some(snd_soc_put_volsw);
*((&raw mut (*__p)[26].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_21))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[27].iface = (2 as i32);
(*__p)[27].name = ((b"IIR0 Enable Band1\0".as_ptr()) as *const u8);
(*__p)[27].info = Some(snd_soc_info_volsw);
(*__p)[27].get = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_get);
(*__p)[27].put = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_put);
*((&raw mut (*__p)[27].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_22))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[28].iface = (2 as i32);
(*__p)[28].name = ((b"IIR0 Enable Band2\0".as_ptr()) as *const u8);
(*__p)[28].info = Some(snd_soc_info_volsw);
(*__p)[28].get = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_get);
(*__p)[28].put = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_put);
*((&raw mut (*__p)[28].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_23))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[29].iface = (2 as i32);
(*__p)[29].name = ((b"IIR0 Enable Band3\0".as_ptr()) as *const u8);
(*__p)[29].info = Some(snd_soc_info_volsw);
(*__p)[29].get = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_get);
(*__p)[29].put = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_put);
*((&raw mut (*__p)[29].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_24))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[30].iface = (2 as i32);
(*__p)[30].name = ((b"IIR0 Enable Band4\0".as_ptr()) as *const u8);
(*__p)[30].info = Some(snd_soc_info_volsw);
(*__p)[30].get = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_get);
(*__p)[30].put = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_put);
*((&raw mut (*__p)[30].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_25))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[31].iface = (2 as i32);
(*__p)[31].name = ((b"IIR0 Enable Band5\0".as_ptr()) as *const u8);
(*__p)[31].info = Some(snd_soc_info_volsw);
(*__p)[31].get = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_get);
(*__p)[31].put = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_put);
*((&raw mut (*__p)[31].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_26))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[32].iface = (2 as i32);
(*__p)[32].name = ((b"IIR1 Enable Band1\0".as_ptr()) as *const u8);
(*__p)[32].info = Some(snd_soc_info_volsw);
(*__p)[32].get = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_get);
(*__p)[32].put = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_put);
*((&raw mut (*__p)[32].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_27))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[33].iface = (2 as i32);
(*__p)[33].name = ((b"IIR1 Enable Band2\0".as_ptr()) as *const u8);
(*__p)[33].info = Some(snd_soc_info_volsw);
(*__p)[33].get = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_get);
(*__p)[33].put = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_put);
*((&raw mut (*__p)[33].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_28))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[34].iface = (2 as i32);
(*__p)[34].name = ((b"IIR1 Enable Band3\0".as_ptr()) as *const u8);
(*__p)[34].info = Some(snd_soc_info_volsw);
(*__p)[34].get = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_get);
(*__p)[34].put = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_put);
*((&raw mut (*__p)[34].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_29))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[35].iface = (2 as i32);
(*__p)[35].name = ((b"IIR1 Enable Band4\0".as_ptr()) as *const u8);
(*__p)[35].info = Some(snd_soc_info_volsw);
(*__p)[35].get = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_get);
(*__p)[35].put = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_put);
*((&raw mut (*__p)[35].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_30))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[36].iface = (2 as i32);
(*__p)[36].name = ((b"IIR1 Enable Band5\0".as_ptr()) as *const u8);
(*__p)[36].info = Some(snd_soc_info_volsw);
(*__p)[36].get = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_get);
(*__p)[36].put = Some(lpass_cdc_rx_macro_iir_enable_audio_mixer_put);
*((&raw mut (*__p)[36].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_31))) as *mut soc_mixer_control)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[37].iface = (2 as i32);
(*__p)[37].name = ((b"IIR0 Band1\0".as_ptr()) as *const u8);
(*__p)[37].info = Some(lpass_cdc_rx_macro_iir_filter_info);
(*__p)[37].get = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_get);
(*__p)[37].put = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_put);
*((&raw mut (*__p)[37].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_32))) as *mut lpass_cdc_rx_macro_iir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[38].iface = (2 as i32);
(*__p)[38].name = ((b"IIR0 Band2\0".as_ptr()) as *const u8);
(*__p)[38].info = Some(lpass_cdc_rx_macro_iir_filter_info);
(*__p)[38].get = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_get);
(*__p)[38].put = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_put);
*((&raw mut (*__p)[38].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_33))) as *mut lpass_cdc_rx_macro_iir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[39].iface = (2 as i32);
(*__p)[39].name = ((b"IIR0 Band3\0".as_ptr()) as *const u8);
(*__p)[39].info = Some(lpass_cdc_rx_macro_iir_filter_info);
(*__p)[39].get = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_get);
(*__p)[39].put = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_put);
*((&raw mut (*__p)[39].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_34))) as *mut lpass_cdc_rx_macro_iir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[40].iface = (2 as i32);
(*__p)[40].name = ((b"IIR0 Band4\0".as_ptr()) as *const u8);
(*__p)[40].info = Some(lpass_cdc_rx_macro_iir_filter_info);
(*__p)[40].get = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_get);
(*__p)[40].put = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_put);
*((&raw mut (*__p)[40].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_35))) as *mut lpass_cdc_rx_macro_iir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[41].iface = (2 as i32);
(*__p)[41].name = ((b"IIR0 Band5\0".as_ptr()) as *const u8);
(*__p)[41].info = Some(lpass_cdc_rx_macro_iir_filter_info);
(*__p)[41].get = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_get);
(*__p)[41].put = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_put);
*((&raw mut (*__p)[41].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_36))) as *mut lpass_cdc_rx_macro_iir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[42].iface = (2 as i32);
(*__p)[42].name = ((b"IIR1 Band1\0".as_ptr()) as *const u8);
(*__p)[42].info = Some(lpass_cdc_rx_macro_iir_filter_info);
(*__p)[42].get = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_get);
(*__p)[42].put = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_put);
*((&raw mut (*__p)[42].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_37))) as *mut lpass_cdc_rx_macro_iir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[43].iface = (2 as i32);
(*__p)[43].name = ((b"IIR1 Band2\0".as_ptr()) as *const u8);
(*__p)[43].info = Some(lpass_cdc_rx_macro_iir_filter_info);
(*__p)[43].get = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_get);
(*__p)[43].put = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_put);
*((&raw mut (*__p)[43].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_38))) as *mut lpass_cdc_rx_macro_iir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[44].iface = (2 as i32);
(*__p)[44].name = ((b"IIR1 Band3\0".as_ptr()) as *const u8);
(*__p)[44].info = Some(lpass_cdc_rx_macro_iir_filter_info);
(*__p)[44].get = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_get);
(*__p)[44].put = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_put);
*((&raw mut (*__p)[44].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_39))) as *mut lpass_cdc_rx_macro_iir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[45].iface = (2 as i32);
(*__p)[45].name = ((b"IIR1 Band4\0".as_ptr()) as *const u8);
(*__p)[45].info = Some(lpass_cdc_rx_macro_iir_filter_info);
(*__p)[45].get = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_get);
(*__p)[45].put = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_put);
*((&raw mut (*__p)[45].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_40))) as *mut lpass_cdc_rx_macro_iir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[46].iface = (2 as i32);
(*__p)[46].name = ((b"IIR1 Band5\0".as_ptr()) as *const u8);
(*__p)[46].info = Some(lpass_cdc_rx_macro_iir_filter_info);
(*__p)[46].get = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_get);
(*__p)[46].put = Some(lpass_cdc_rx_macro_iir_band_audio_mixer_put);
*((&raw mut (*__p)[46].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_41))) as *mut lpass_cdc_rx_macro_iir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[47].iface = (2 as i32);
(*__p)[47].name = ((b"RX0 FIR Coeff Group0\0".as_ptr()) as *const u8);
(*__p)[47].info = Some(lpass_cdc_rx_macro_fir_filter_info);
(*__p)[47].get = Some(lpass_cdc_rx_macro_fir_audio_mixer_get);
(*__p)[47].put = Some(lpass_cdc_rx_macro_fir_audio_mixer_put);
*((&raw mut (*__p)[47].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_42))) as *mut lpass_cdc_rx_macro_fir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[48].iface = (2 as i32);
(*__p)[48].name = ((b"RX0 FIR Coeff Group1\0".as_ptr()) as *const u8);
(*__p)[48].info = Some(lpass_cdc_rx_macro_fir_filter_info);
(*__p)[48].get = Some(lpass_cdc_rx_macro_fir_audio_mixer_get);
(*__p)[48].put = Some(lpass_cdc_rx_macro_fir_audio_mixer_put);
*((&raw mut (*__p)[48].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_43))) as *mut lpass_cdc_rx_macro_fir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[49].iface = (2 as i32);
(*__p)[49].name = ((b"RX1 FIR Coeff Group0\0".as_ptr()) as *const u8);
(*__p)[49].info = Some(lpass_cdc_rx_macro_fir_filter_info);
(*__p)[49].get = Some(lpass_cdc_rx_macro_fir_audio_mixer_get);
(*__p)[49].put = Some(lpass_cdc_rx_macro_fir_audio_mixer_put);
*((&raw mut (*__p)[49].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_44))) as *mut lpass_cdc_rx_macro_fir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
(*__p)[50].iface = (2 as i32);
(*__p)[50].name = ((b"RX1 FIR Coeff Group1\0".as_ptr()) as *const u8);
(*__p)[50].info = Some(lpass_cdc_rx_macro_fir_filter_info);
(*__p)[50].get = Some(lpass_cdc_rx_macro_fir_audio_mixer_get);
(*__p)[50].put = Some(lpass_cdc_rx_macro_fir_audio_mixer_put);
*((&raw mut (*__p)[50].private_value) as *mut *const core::ffi::c_void) = (((((((&raw mut (__kforge_cl_45))) as *mut lpass_cdc_rx_macro_fir_filter_ctl)) as *const core::ffi::c_void)) as *const core::ffi::c_void);
__init } };
    pub static lpass_cdc_rx_macro_dapm_widgets: [snd_soc_dapm_widget; 76] = unsafe { { let mut __init: [snd_soc_dapm_widget; 76] = core::mem::zeroed();
__init[0].id = (((24 as i32)) as u32);
__init[0].name = ((b"RX AIF1 PB\0".as_ptr()) as *const u8);
__init[0].sname = ((b"RX_MACRO_AIF1 Playback\0".as_ptr()) as *const u8);
__init[0].channel = (0 as i32);
__init[0].reg = ((1 as i32)).wrapping_neg();
__init[0].mask = (((1 as i32)) as u32);
__init[0].shift = (0 as u8);
__init[0].on_val = (((1 as i32)) as u32);
__init[0].off_val = (0 as u32);
__init[1].id = (((24 as i32)) as u32);
__init[1].name = ((b"RX AIF2 PB\0".as_ptr()) as *const u8);
__init[1].sname = ((b"RX_MACRO_AIF2 Playback\0".as_ptr()) as *const u8);
__init[1].channel = (0 as i32);
__init[1].reg = ((1 as i32)).wrapping_neg();
__init[1].mask = (((1 as i32)) as u32);
__init[1].shift = (0 as u8);
__init[1].on_val = (((1 as i32)) as u32);
__init[1].off_val = (0 as u32);
__init[2].id = (((24 as i32)) as u32);
__init[2].name = ((b"RX AIF3 PB\0".as_ptr()) as *const u8);
__init[2].sname = ((b"RX_MACRO_AIF3 Playback\0".as_ptr()) as *const u8);
__init[2].channel = (0 as i32);
__init[2].reg = ((1 as i32)).wrapping_neg();
__init[2].mask = (((1 as i32)) as u32);
__init[2].shift = (0 as u8);
__init[2].on_val = (((1 as i32)) as u32);
__init[2].off_val = (0 as u32);
__init[3].id = (((24 as i32)) as u32);
__init[3].name = ((b"RX AIF4 PB\0".as_ptr()) as *const u8);
__init[3].sname = ((b"RX_MACRO_AIF4 Playback\0".as_ptr()) as *const u8);
__init[3].channel = (0 as i32);
__init[3].reg = ((1 as i32)).wrapping_neg();
__init[3].mask = (((1 as i32)) as u32);
__init[3].shift = (0 as u8);
__init[3].on_val = (((1 as i32)) as u32);
__init[3].off_val = (0 as u32);
__init[4].id = (((25 as i32)) as u32);
__init[4].name = ((b"RX AIF_ECHO\0".as_ptr()) as *const u8);
__init[4].sname = ((b"RX_AIF_ECHO Capture\0".as_ptr()) as *const u8);
__init[4].channel = (0 as i32);
__init[4].reg = ((1 as i32)).wrapping_neg();
__init[4].mask = (((1 as i32)) as u32);
__init[4].shift = (0 as u8);
__init[4].on_val = (((1 as i32)) as u32);
__init[4].off_val = (0 as u32);
__init[5].id = (((24 as i32)) as u32);
__init[5].name = ((b"RX AIF5 PB\0".as_ptr()) as *const u8);
__init[5].sname = ((b"RX_MACRO_AIF5 Playback\0".as_ptr()) as *const u8);
__init[5].channel = (0 as i32);
__init[5].reg = ((1 as i32)).wrapping_neg();
__init[5].mask = (((1 as i32)) as u32);
__init[5].shift = (0 as u8);
__init[5].on_val = (((1 as i32)) as u32);
__init[5].off_val = (0 as u32);
__init[6].id = (((24 as i32)) as u32);
__init[6].name = ((b"RX AIF6 PB\0".as_ptr()) as *const u8);
__init[6].sname = ((b"RX_MACRO_AIF6 Playback\0".as_ptr()) as *const u8);
__init[6].channel = (0 as i32);
__init[6].reg = ((1 as i32)).wrapping_neg();
__init[6].mask = (((1 as i32)) as u32);
__init[6].shift = (0 as u8);
__init[6].on_val = (((1 as i32)) as u32);
__init[6].off_val = (0 as u32);
__init[7].id = (((2 as i32)) as u32);
__init[7].name = ((b"RX_MACRO RX0 MUX\0".as_ptr()) as *const u8);
__init[7].reg = ((1 as i32)).wrapping_neg();
__init[7].mask = (((1 as i32)) as u32);
__init[7].shift = (0 as u8);
__init[7].on_val = (((1 as i32)) as u32);
__init[7].off_val = (0 as u32);
__init[7].kcontrol_news = (((((&raw const (lpass_cdc_rx_macro_rx0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[7].num_kcontrols = (1 as i32);
__init[8].id = (((2 as i32)) as u32);
__init[8].name = ((b"RX_MACRO RX1 MUX\0".as_ptr()) as *const u8);
__init[8].reg = ((1 as i32)).wrapping_neg();
__init[8].mask = (((1 as i32)) as u32);
__init[8].shift = (((1 as i32)) as u8);
__init[8].on_val = (((1 as i32)) as u32);
__init[8].off_val = (0 as u32);
__init[8].kcontrol_news = (((((&raw const (lpass_cdc_rx_macro_rx1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[8].num_kcontrols = (1 as i32);
__init[9].id = (((2 as i32)) as u32);
__init[9].name = ((b"RX_MACRO RX2 MUX\0".as_ptr()) as *const u8);
__init[9].reg = ((1 as i32)).wrapping_neg();
__init[9].mask = (((1 as i32)) as u32);
__init[9].shift = (((2 as i32)) as u8);
__init[9].on_val = (((1 as i32)) as u32);
__init[9].off_val = (0 as u32);
__init[9].kcontrol_news = (((((&raw const (lpass_cdc_rx_macro_rx2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[9].num_kcontrols = (1 as i32);
__init[10].id = (((2 as i32)) as u32);
__init[10].name = ((b"RX_MACRO RX3 MUX\0".as_ptr()) as *const u8);
__init[10].reg = ((1 as i32)).wrapping_neg();
__init[10].mask = (((1 as i32)) as u32);
__init[10].shift = (((3 as i32)) as u8);
__init[10].on_val = (((1 as i32)) as u32);
__init[10].off_val = (0 as u32);
__init[10].kcontrol_news = (((((&raw const (lpass_cdc_rx_macro_rx3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[10].num_kcontrols = (1 as i32);
__init[11].id = (((2 as i32)) as u32);
__init[11].name = ((b"RX_MACRO RX4 MUX\0".as_ptr()) as *const u8);
__init[11].reg = ((1 as i32)).wrapping_neg();
__init[11].mask = (((1 as i32)) as u32);
__init[11].shift = (((4 as i32)) as u8);
__init[11].on_val = (((1 as i32)) as u32);
__init[11].off_val = (0 as u32);
__init[11].kcontrol_news = (((((&raw const (lpass_cdc_rx_macro_rx4_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[11].num_kcontrols = (1 as i32);
__init[12].id = (((2 as i32)) as u32);
__init[12].name = ((b"RX_MACRO RX5 MUX\0".as_ptr()) as *const u8);
__init[12].reg = ((1 as i32)).wrapping_neg();
__init[12].mask = (((1 as i32)) as u32);
__init[12].shift = (((5 as i32)) as u8);
__init[12].on_val = (((1 as i32)) as u32);
__init[12].off_val = (0 as u32);
__init[12].kcontrol_news = (((((&raw const (lpass_cdc_rx_macro_rx5_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[12].num_kcontrols = (1 as i32);
__init[13].id = (((5 as i32)) as u32);
__init[13].name = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[13].reg = ((1 as i32)).wrapping_neg();
__init[13].mask = (((1 as i32)) as u32);
__init[13].shift = (0 as u8);
__init[13].on_val = (((1 as i32)) as u32);
__init[13].off_val = (0 as u32);
__init[13].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[13].num_kcontrols = (0 as i32);
__init[14].id = (((5 as i32)) as u32);
__init[14].name = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[14].reg = ((1 as i32)).wrapping_neg();
__init[14].mask = (((1 as i32)) as u32);
__init[14].shift = (0 as u8);
__init[14].on_val = (((1 as i32)) as u32);
__init[14].off_val = (0 as u32);
__init[14].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[14].num_kcontrols = (0 as i32);
__init[15].id = (((5 as i32)) as u32);
__init[15].name = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[15].reg = ((1 as i32)).wrapping_neg();
__init[15].mask = (((1 as i32)) as u32);
__init[15].shift = (0 as u8);
__init[15].on_val = (((1 as i32)) as u32);
__init[15].off_val = (0 as u32);
__init[15].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[15].num_kcontrols = (0 as i32);
__init[16].id = (((5 as i32)) as u32);
__init[16].name = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[16].reg = ((1 as i32)).wrapping_neg();
__init[16].mask = (((1 as i32)) as u32);
__init[16].shift = (0 as u8);
__init[16].on_val = (((1 as i32)) as u32);
__init[16].off_val = (0 as u32);
__init[16].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[16].num_kcontrols = (0 as i32);
__init[17].id = (((5 as i32)) as u32);
__init[17].name = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[17].reg = ((1 as i32)).wrapping_neg();
__init[17].mask = (((1 as i32)) as u32);
__init[17].shift = (0 as u8);
__init[17].on_val = (((1 as i32)) as u32);
__init[17].off_val = (0 as u32);
__init[17].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[17].num_kcontrols = (0 as i32);
__init[18].id = (((5 as i32)) as u32);
__init[18].name = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[18].reg = ((1 as i32)).wrapping_neg();
__init[18].mask = (((1 as i32)) as u32);
__init[18].shift = (0 as u8);
__init[18].on_val = (((1 as i32)) as u32);
__init[18].off_val = (0 as u32);
__init[18].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[18].num_kcontrols = (0 as i32);
__init[19].id = (((2 as i32)) as u32);
__init[19].name = ((b"IIR0 INP0 MUX\0".as_ptr()) as *const u8);
__init[19].reg = ((1 as i32)).wrapping_neg();
__init[19].mask = (((1 as i32)) as u32);
__init[19].shift = (0 as u8);
__init[19].on_val = (((1 as i32)) as u32);
__init[19].off_val = (0 as u32);
__init[19].kcontrol_news = (((((&raw const (iir0_inp0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[19].num_kcontrols = (1 as i32);
__init[20].id = (((2 as i32)) as u32);
__init[20].name = ((b"IIR0 INP1 MUX\0".as_ptr()) as *const u8);
__init[20].reg = ((1 as i32)).wrapping_neg();
__init[20].mask = (((1 as i32)) as u32);
__init[20].shift = (0 as u8);
__init[20].on_val = (((1 as i32)) as u32);
__init[20].off_val = (0 as u32);
__init[20].kcontrol_news = (((((&raw const (iir0_inp1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[20].num_kcontrols = (1 as i32);
__init[21].id = (((2 as i32)) as u32);
__init[21].name = ((b"IIR0 INP2 MUX\0".as_ptr()) as *const u8);
__init[21].reg = ((1 as i32)).wrapping_neg();
__init[21].mask = (((1 as i32)) as u32);
__init[21].shift = (0 as u8);
__init[21].on_val = (((1 as i32)) as u32);
__init[21].off_val = (0 as u32);
__init[21].kcontrol_news = (((((&raw const (iir0_inp2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[21].num_kcontrols = (1 as i32);
__init[22].id = (((2 as i32)) as u32);
__init[22].name = ((b"IIR0 INP3 MUX\0".as_ptr()) as *const u8);
__init[22].reg = ((1 as i32)).wrapping_neg();
__init[22].mask = (((1 as i32)) as u32);
__init[22].shift = (0 as u8);
__init[22].on_val = (((1 as i32)) as u32);
__init[22].off_val = (0 as u32);
__init[22].kcontrol_news = (((((&raw const (iir0_inp3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[22].num_kcontrols = (1 as i32);
__init[23].id = (((2 as i32)) as u32);
__init[23].name = ((b"IIR1 INP0 MUX\0".as_ptr()) as *const u8);
__init[23].reg = ((1 as i32)).wrapping_neg();
__init[23].mask = (((1 as i32)) as u32);
__init[23].shift = (0 as u8);
__init[23].on_val = (((1 as i32)) as u32);
__init[23].off_val = (0 as u32);
__init[23].kcontrol_news = (((((&raw const (iir1_inp0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[23].num_kcontrols = (1 as i32);
__init[24].id = (((2 as i32)) as u32);
__init[24].name = ((b"IIR1 INP1 MUX\0".as_ptr()) as *const u8);
__init[24].reg = ((1 as i32)).wrapping_neg();
__init[24].mask = (((1 as i32)) as u32);
__init[24].shift = (0 as u8);
__init[24].on_val = (((1 as i32)) as u32);
__init[24].off_val = (0 as u32);
__init[24].kcontrol_news = (((((&raw const (iir1_inp1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[24].num_kcontrols = (1 as i32);
__init[25].id = (((2 as i32)) as u32);
__init[25].name = ((b"IIR1 INP2 MUX\0".as_ptr()) as *const u8);
__init[25].reg = ((1 as i32)).wrapping_neg();
__init[25].mask = (((1 as i32)) as u32);
__init[25].shift = (0 as u8);
__init[25].on_val = (((1 as i32)) as u32);
__init[25].off_val = (0 as u32);
__init[25].kcontrol_news = (((((&raw const (iir1_inp2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[25].num_kcontrols = (1 as i32);
__init[26].id = (((2 as i32)) as u32);
__init[26].name = ((b"IIR1 INP3 MUX\0".as_ptr()) as *const u8);
__init[26].reg = ((1 as i32)).wrapping_neg();
__init[26].mask = (((1 as i32)) as u32);
__init[26].shift = (0 as u8);
__init[26].on_val = (((1 as i32)) as u32);
__init[26].off_val = (0 as u32);
__init[26].kcontrol_news = (((((&raw const (iir1_inp3_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[26].num_kcontrols = (1 as i32);
__init[27].id = (((2 as i32)) as u32);
__init[27].name = ((b"RX MIX TX0 MUX\0".as_ptr()) as *const u8);
__init[27].reg = ((1 as i32)).wrapping_neg();
__init[27].mask = (((1 as i32)) as u32);
__init[27].shift = (0 as u8);
__init[27].on_val = (((1 as i32)) as u32);
__init[27].off_val = (0 as u32);
__init[27].kcontrol_news = (((((&raw const (rx_mix_tx0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[27].num_kcontrols = (1 as i32);
__init[27].event = Some(lpass_cdc_rx_macro_enable_echo);
__init[27].event_flags = (((9 as i32)) as u16);
__init[28].id = (((2 as i32)) as u32);
__init[28].name = ((b"RX MIX TX1 MUX\0".as_ptr()) as *const u8);
__init[28].reg = ((1 as i32)).wrapping_neg();
__init[28].mask = (((1 as i32)) as u32);
__init[28].shift = (((1 as i32)) as u8);
__init[28].on_val = (((1 as i32)) as u32);
__init[28].off_val = (0 as u32);
__init[28].kcontrol_news = (((((&raw const (rx_mix_tx1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[28].num_kcontrols = (1 as i32);
__init[28].event = Some(lpass_cdc_rx_macro_enable_echo);
__init[28].event_flags = (((9 as i32)) as u16);
__init[29].id = (((2 as i32)) as u32);
__init[29].name = ((b"RX MIX TX2 MUX\0".as_ptr()) as *const u8);
__init[29].reg = ((1 as i32)).wrapping_neg();
__init[29].mask = (((1 as i32)) as u32);
__init[29].shift = (((2 as i32)) as u8);
__init[29].on_val = (((1 as i32)) as u32);
__init[29].off_val = (0 as u32);
__init[29].kcontrol_news = (((((&raw const (rx_mix_tx2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[29].num_kcontrols = (1 as i32);
__init[29].event = Some(lpass_cdc_rx_macro_enable_echo);
__init[29].event_flags = (((9 as i32)) as u16);
__init[30].id = (((5 as i32)) as u32);
__init[30].name = ((b"IIR0\0".as_ptr()) as *const u8);
__init[30].reg = (6656 as i32);
__init[30].mask = (((1 as i32)) as u32);
__init[30].shift = (((4 as i32)) as u8);
__init[30].on_val = (((1 as i32)) as u32);
__init[30].off_val = (0 as u32);
__init[30].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[30].num_kcontrols = (0 as i32);
__init[30].event = Some(lpass_cdc_rx_macro_set_iir_gain);
__init[30].event_flags = (((6 as i32)) as u16);
__init[31].id = (((5 as i32)) as u32);
__init[31].name = ((b"IIR1\0".as_ptr()) as *const u8);
__init[31].reg = (6784 as i32);
__init[31].mask = (((1 as i32)) as u32);
__init[31].shift = (((4 as i32)) as u8);
__init[31].on_val = (((1 as i32)) as u32);
__init[31].off_val = (0 as u32);
__init[31].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[31].num_kcontrols = (0 as i32);
__init[31].event = Some(lpass_cdc_rx_macro_set_iir_gain);
__init[31].event_flags = (((6 as i32)) as u16);
__init[32].id = (((5 as i32)) as u32);
__init[32].name = ((b"SRC0\0".as_ptr()) as *const u8);
__init[32].reg = (6976 as i32);
__init[32].mask = (((1 as i32)) as u32);
__init[32].shift = (((4 as i32)) as u8);
__init[32].on_val = (((1 as i32)) as u32);
__init[32].off_val = (0 as u32);
__init[32].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[32].num_kcontrols = (0 as i32);
__init[33].id = (((5 as i32)) as u32);
__init[33].name = ((b"SRC1\0".as_ptr()) as *const u8);
__init[33].reg = (6992 as i32);
__init[33].mask = (((1 as i32)) as u32);
__init[33].shift = (((4 as i32)) as u8);
__init[33].on_val = (((1 as i32)) as u32);
__init[33].off_val = (0 as u32);
__init[33].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[33].num_kcontrols = (0 as i32);
__init[34].id = (((2 as i32)) as u32);
__init[34].name = ((b"RX INT0 DEM MUX\0".as_ptr()) as *const u8);
__init[34].reg = ((1 as i32)).wrapping_neg();
__init[34].mask = (((1 as i32)) as u32);
__init[34].shift = (0 as u8);
__init[34].on_val = (((1 as i32)) as u32);
__init[34].off_val = (0 as u32);
__init[34].kcontrol_news = (((((&raw const (rx_int0_dem_inp_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[34].num_kcontrols = (1 as i32);
__init[35].id = (((2 as i32)) as u32);
__init[35].name = ((b"RX INT1 DEM MUX\0".as_ptr()) as *const u8);
__init[35].reg = ((1 as i32)).wrapping_neg();
__init[35].mask = (((1 as i32)) as u32);
__init[35].shift = (0 as u8);
__init[35].on_val = (((1 as i32)) as u32);
__init[35].off_val = (0 as u32);
__init[35].kcontrol_news = (((((&raw const (rx_int1_dem_inp_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[35].num_kcontrols = (1 as i32);
__init[36].id = (((2 as i32)) as u32);
__init[36].name = ((b"RX INT0_2 MUX\0".as_ptr()) as *const u8);
__init[36].reg = ((1 as i32)).wrapping_neg();
__init[36].mask = (((1 as i32)) as u32);
__init[36].shift = (0 as u8);
__init[36].on_val = (((1 as i32)) as u32);
__init[36].off_val = (0 as u32);
__init[36].kcontrol_news = (((((&raw const (rx_int0_2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[36].num_kcontrols = (1 as i32);
__init[36].event = Some(lpass_cdc_rx_macro_enable_mix_path);
__init[36].event_flags = (((11 as i32)) as u16);
__init[37].id = (((2 as i32)) as u32);
__init[37].name = ((b"RX INT1_2 MUX\0".as_ptr()) as *const u8);
__init[37].reg = ((1 as i32)).wrapping_neg();
__init[37].mask = (((1 as i32)) as u32);
__init[37].shift = (((1 as i32)) as u8);
__init[37].on_val = (((1 as i32)) as u32);
__init[37].off_val = (0 as u32);
__init[37].kcontrol_news = (((((&raw const (rx_int1_2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[37].num_kcontrols = (1 as i32);
__init[37].event = Some(lpass_cdc_rx_macro_enable_mix_path);
__init[37].event_flags = (((11 as i32)) as u16);
__init[38].id = (((2 as i32)) as u32);
__init[38].name = ((b"RX INT2_2 MUX\0".as_ptr()) as *const u8);
__init[38].reg = ((1 as i32)).wrapping_neg();
__init[38].mask = (((1 as i32)) as u32);
__init[38].shift = (((2 as i32)) as u8);
__init[38].on_val = (((1 as i32)) as u32);
__init[38].off_val = (0 as u32);
__init[38].kcontrol_news = (((((&raw const (rx_int2_2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[38].num_kcontrols = (1 as i32);
__init[38].event = Some(lpass_cdc_rx_macro_enable_mix_path);
__init[38].event_flags = (((11 as i32)) as u16);
__init[39].id = (((2 as i32)) as u32);
__init[39].name = ((b"RX INT0_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[39].reg = ((1 as i32)).wrapping_neg();
__init[39].mask = (((1 as i32)) as u32);
__init[39].shift = (0 as u8);
__init[39].on_val = (((1 as i32)) as u32);
__init[39].off_val = (0 as u32);
__init[39].kcontrol_news = (((((&raw const (rx_int0_1_mix_inp0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[39].num_kcontrols = (1 as i32);
__init[40].id = (((2 as i32)) as u32);
__init[40].name = ((b"RX INT0_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[40].reg = ((1 as i32)).wrapping_neg();
__init[40].mask = (((1 as i32)) as u32);
__init[40].shift = (0 as u8);
__init[40].on_val = (((1 as i32)) as u32);
__init[40].off_val = (0 as u32);
__init[40].kcontrol_news = (((((&raw const (rx_int0_1_mix_inp1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[40].num_kcontrols = (1 as i32);
__init[41].id = (((2 as i32)) as u32);
__init[41].name = ((b"RX INT0_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[41].reg = ((1 as i32)).wrapping_neg();
__init[41].mask = (((1 as i32)) as u32);
__init[41].shift = (0 as u8);
__init[41].on_val = (((1 as i32)) as u32);
__init[41].off_val = (0 as u32);
__init[41].kcontrol_news = (((((&raw const (rx_int0_1_mix_inp2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[41].num_kcontrols = (1 as i32);
__init[42].id = (((2 as i32)) as u32);
__init[42].name = ((b"RX INT1_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[42].reg = ((1 as i32)).wrapping_neg();
__init[42].mask = (((1 as i32)) as u32);
__init[42].shift = (0 as u8);
__init[42].on_val = (((1 as i32)) as u32);
__init[42].off_val = (0 as u32);
__init[42].kcontrol_news = (((((&raw const (rx_int1_1_mix_inp0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[42].num_kcontrols = (1 as i32);
__init[43].id = (((2 as i32)) as u32);
__init[43].name = ((b"RX INT1_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[43].reg = ((1 as i32)).wrapping_neg();
__init[43].mask = (((1 as i32)) as u32);
__init[43].shift = (0 as u8);
__init[43].on_val = (((1 as i32)) as u32);
__init[43].off_val = (0 as u32);
__init[43].kcontrol_news = (((((&raw const (rx_int1_1_mix_inp1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[43].num_kcontrols = (1 as i32);
__init[44].id = (((2 as i32)) as u32);
__init[44].name = ((b"RX INT1_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[44].reg = ((1 as i32)).wrapping_neg();
__init[44].mask = (((1 as i32)) as u32);
__init[44].shift = (0 as u8);
__init[44].on_val = (((1 as i32)) as u32);
__init[44].off_val = (0 as u32);
__init[44].kcontrol_news = (((((&raw const (rx_int1_1_mix_inp2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[44].num_kcontrols = (1 as i32);
__init[45].id = (((2 as i32)) as u32);
__init[45].name = ((b"RX INT2_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[45].reg = ((1 as i32)).wrapping_neg();
__init[45].mask = (((1 as i32)) as u32);
__init[45].shift = (0 as u8);
__init[45].on_val = (((1 as i32)) as u32);
__init[45].off_val = (0 as u32);
__init[45].kcontrol_news = (((((&raw const (rx_int2_1_mix_inp0_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[45].num_kcontrols = (1 as i32);
__init[46].id = (((2 as i32)) as u32);
__init[46].name = ((b"RX INT2_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[46].reg = ((1 as i32)).wrapping_neg();
__init[46].mask = (((1 as i32)) as u32);
__init[46].shift = (0 as u8);
__init[46].on_val = (((1 as i32)) as u32);
__init[46].off_val = (0 as u32);
__init[46].kcontrol_news = (((((&raw const (rx_int2_1_mix_inp1_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[46].num_kcontrols = (1 as i32);
__init[47].id = (((2 as i32)) as u32);
__init[47].name = ((b"RX INT2_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[47].reg = ((1 as i32)).wrapping_neg();
__init[47].mask = (((1 as i32)) as u32);
__init[47].shift = (0 as u8);
__init[47].on_val = (((1 as i32)) as u32);
__init[47].off_val = (0 as u32);
__init[47].kcontrol_news = (((((&raw const (rx_int2_1_mix_inp2_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[47].num_kcontrols = (1 as i32);
__init[48].id = (((2 as i32)) as u32);
__init[48].name = ((b"RX INT0_1 INTERP\0".as_ptr()) as *const u8);
__init[48].reg = ((1 as i32)).wrapping_neg();
__init[48].mask = (((1 as i32)) as u32);
__init[48].shift = (0 as u8);
__init[48].on_val = (((1 as i32)) as u32);
__init[48].off_val = (0 as u32);
__init[48].kcontrol_news = (((((&raw const (rx_int0_1_interp_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[48].num_kcontrols = (1 as i32);
__init[48].event = Some(lpass_cdc_rx_macro_enable_main_path);
__init[48].event_flags = (((11 as i32)) as u16);
__init[49].id = (((2 as i32)) as u32);
__init[49].name = ((b"RX INT1_1 INTERP\0".as_ptr()) as *const u8);
__init[49].reg = ((1 as i32)).wrapping_neg();
__init[49].mask = (((1 as i32)) as u32);
__init[49].shift = (((1 as i32)) as u8);
__init[49].on_val = (((1 as i32)) as u32);
__init[49].off_val = (0 as u32);
__init[49].kcontrol_news = (((((&raw const (rx_int1_1_interp_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[49].num_kcontrols = (1 as i32);
__init[49].event = Some(lpass_cdc_rx_macro_enable_main_path);
__init[49].event_flags = (((11 as i32)) as u16);
__init[50].id = (((2 as i32)) as u32);
__init[50].name = ((b"RX INT2_1 INTERP\0".as_ptr()) as *const u8);
__init[50].reg = ((1 as i32)).wrapping_neg();
__init[50].mask = (((1 as i32)) as u32);
__init[50].shift = (((2 as i32)) as u8);
__init[50].on_val = (((1 as i32)) as u32);
__init[50].off_val = (0 as u32);
__init[50].kcontrol_news = (((((&raw const (rx_int2_1_interp_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[50].num_kcontrols = (1 as i32);
__init[50].event = Some(lpass_cdc_rx_macro_enable_main_path);
__init[50].event_flags = (((11 as i32)) as u16);
__init[51].id = (((2 as i32)) as u32);
__init[51].name = ((b"RX INT0_2 INTERP\0".as_ptr()) as *const u8);
__init[51].reg = ((1 as i32)).wrapping_neg();
__init[51].mask = (((1 as i32)) as u32);
__init[51].shift = (0 as u8);
__init[51].on_val = (((1 as i32)) as u32);
__init[51].off_val = (0 as u32);
__init[51].kcontrol_news = (((((&raw const (rx_int0_2_interp_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[51].num_kcontrols = (1 as i32);
__init[52].id = (((2 as i32)) as u32);
__init[52].name = ((b"RX INT1_2 INTERP\0".as_ptr()) as *const u8);
__init[52].reg = ((1 as i32)).wrapping_neg();
__init[52].mask = (((1 as i32)) as u32);
__init[52].shift = (0 as u8);
__init[52].on_val = (((1 as i32)) as u32);
__init[52].off_val = (0 as u32);
__init[52].kcontrol_news = (((((&raw const (rx_int1_2_interp_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[52].num_kcontrols = (1 as i32);
__init[53].id = (((2 as i32)) as u32);
__init[53].name = ((b"RX INT2_2 INTERP\0".as_ptr()) as *const u8);
__init[53].reg = ((1 as i32)).wrapping_neg();
__init[53].mask = (((1 as i32)) as u32);
__init[53].shift = (0 as u8);
__init[53].on_val = (((1 as i32)) as u32);
__init[53].off_val = (0 as u32);
__init[53].kcontrol_news = (((((&raw const (rx_int2_2_interp_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[53].num_kcontrols = (1 as i32);
__init[54].id = (((5 as i32)) as u32);
__init[54].name = ((b"RX INT0_1 MIX1\0".as_ptr()) as *const u8);
__init[54].reg = ((1 as i32)).wrapping_neg();
__init[54].mask = (((1 as i32)) as u32);
__init[54].shift = (0 as u8);
__init[54].on_val = (((1 as i32)) as u32);
__init[54].off_val = (0 as u32);
__init[54].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[54].num_kcontrols = (0 as i32);
__init[55].id = (((5 as i32)) as u32);
__init[55].name = ((b"RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[55].reg = ((1 as i32)).wrapping_neg();
__init[55].mask = (((1 as i32)) as u32);
__init[55].shift = (0 as u8);
__init[55].on_val = (((1 as i32)) as u32);
__init[55].off_val = (0 as u32);
__init[55].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[55].num_kcontrols = (0 as i32);
__init[56].id = (((5 as i32)) as u32);
__init[56].name = ((b"RX INT1_1 MIX1\0".as_ptr()) as *const u8);
__init[56].reg = ((1 as i32)).wrapping_neg();
__init[56].mask = (((1 as i32)) as u32);
__init[56].shift = (0 as u8);
__init[56].on_val = (((1 as i32)) as u32);
__init[56].off_val = (0 as u32);
__init[56].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[56].num_kcontrols = (0 as i32);
__init[57].id = (((5 as i32)) as u32);
__init[57].name = ((b"RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[57].reg = ((1 as i32)).wrapping_neg();
__init[57].mask = (((1 as i32)) as u32);
__init[57].shift = (0 as u8);
__init[57].on_val = (((1 as i32)) as u32);
__init[57].off_val = (0 as u32);
__init[57].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[57].num_kcontrols = (0 as i32);
__init[58].id = (((5 as i32)) as u32);
__init[58].name = ((b"RX INT2_1 MIX1\0".as_ptr()) as *const u8);
__init[58].reg = ((1 as i32)).wrapping_neg();
__init[58].mask = (((1 as i32)) as u32);
__init[58].shift = (0 as u8);
__init[58].on_val = (((1 as i32)) as u32);
__init[58].off_val = (0 as u32);
__init[58].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[58].num_kcontrols = (0 as i32);
__init[59].id = (((5 as i32)) as u32);
__init[59].name = ((b"RX INT2 SEC MIX\0".as_ptr()) as *const u8);
__init[59].reg = ((1 as i32)).wrapping_neg();
__init[59].mask = (((1 as i32)) as u32);
__init[59].shift = (0 as u8);
__init[59].on_val = (((1 as i32)) as u32);
__init[59].off_val = (0 as u32);
__init[59].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[59].num_kcontrols = (0 as i32);
__init[60].id = (((2 as i32)) as u32);
__init[60].name = ((b"RX INT0 MIX2 INP\0".as_ptr()) as *const u8);
__init[60].reg = ((1 as i32)).wrapping_neg();
__init[60].mask = (((1 as i32)) as u32);
__init[60].shift = (0 as u8);
__init[60].on_val = (((1 as i32)) as u32);
__init[60].off_val = (0 as u32);
__init[60].kcontrol_news = (((((&raw const (rx_int0_mix2_inp_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[60].num_kcontrols = (1 as i32);
__init[60].event = Some(lpass_cdc_rx_macro_enable_rx_path_clk);
__init[60].event_flags = (((9 as i32)) as u16);
__init[61].id = (((2 as i32)) as u32);
__init[61].name = ((b"RX INT1 MIX2 INP\0".as_ptr()) as *const u8);
__init[61].reg = ((1 as i32)).wrapping_neg();
__init[61].mask = (((1 as i32)) as u32);
__init[61].shift = (((1 as i32)) as u8);
__init[61].on_val = (((1 as i32)) as u32);
__init[61].off_val = (0 as u32);
__init[61].kcontrol_news = (((((&raw const (rx_int1_mix2_inp_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[61].num_kcontrols = (1 as i32);
__init[61].event = Some(lpass_cdc_rx_macro_enable_rx_path_clk);
__init[61].event_flags = (((9 as i32)) as u16);
__init[62].id = (((2 as i32)) as u32);
__init[62].name = ((b"RX INT2 MIX2 INP\0".as_ptr()) as *const u8);
__init[62].reg = ((1 as i32)).wrapping_neg();
__init[62].mask = (((1 as i32)) as u32);
__init[62].shift = (((2 as i32)) as u8);
__init[62].on_val = (((1 as i32)) as u32);
__init[62].off_val = (0 as u32);
__init[62].kcontrol_news = (((((&raw const (rx_int2_mix2_inp_mux))) as *const snd_kcontrol_new)) as *const snd_kcontrol_new);
__init[62].num_kcontrols = (1 as i32);
__init[62].event = Some(lpass_cdc_rx_macro_enable_rx_path_clk);
__init[62].event_flags = (((9 as i32)) as u16);
__init[63].id = (((5 as i32)) as u32);
__init[63].name = ((b"RX INT2_1 VBAT\0".as_ptr()) as *const u8);
__init[63].reg = ((1 as i32)).wrapping_neg();
__init[63].mask = (((1 as i32)) as u32);
__init[63].shift = (0 as u8);
__init[63].on_val = (((1 as i32)) as u32);
__init[63].off_val = (0 as u32);
__init[63].kcontrol_news = (((((&raw const (rx_int2_1_vbat_mix_switch))) as *const [snd_kcontrol_new; 1])) as *const snd_kcontrol_new);
__init[63].num_kcontrols = (((1 as u64)) as i32);
__init[63].event = Some(lpass_cdc_rx_macro_enable_vbat);
__init[63].event_flags = (((9 as i32)) as u16);
__init[64].id = (((5 as i32)) as u32);
__init[64].name = ((b"RX INT0 MIX2\0".as_ptr()) as *const u8);
__init[64].reg = ((1 as i32)).wrapping_neg();
__init[64].mask = (((1 as i32)) as u32);
__init[64].shift = (0 as u8);
__init[64].on_val = (((1 as i32)) as u32);
__init[64].off_val = (0 as u32);
__init[64].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[64].num_kcontrols = (0 as i32);
__init[65].id = (((5 as i32)) as u32);
__init[65].name = ((b"RX INT1 MIX2\0".as_ptr()) as *const u8);
__init[65].reg = ((1 as i32)).wrapping_neg();
__init[65].mask = (((1 as i32)) as u32);
__init[65].shift = (0 as u8);
__init[65].on_val = (((1 as i32)) as u32);
__init[65].off_val = (0 as u32);
__init[65].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[65].num_kcontrols = (0 as i32);
__init[66].id = (((5 as i32)) as u32);
__init[66].name = ((b"RX INT2 MIX2\0".as_ptr()) as *const u8);
__init[66].reg = ((1 as i32)).wrapping_neg();
__init[66].mask = (((1 as i32)) as u32);
__init[66].shift = (0 as u8);
__init[66].on_val = (((1 as i32)) as u32);
__init[66].off_val = (0 as u32);
__init[66].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[66].num_kcontrols = (0 as i32);
__init[67].id = (((1 as i32)) as u32);
__init[67].name = ((b"HPHL_OUT\0".as_ptr()) as *const u8);
__init[67].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[67].num_kcontrols = (0 as i32);
__init[67].reg = ((1 as i32)).wrapping_neg();
__init[68].id = (((1 as i32)) as u32);
__init[68].name = ((b"HPHR_OUT\0".as_ptr()) as *const u8);
__init[68].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[68].num_kcontrols = (0 as i32);
__init[68].reg = ((1 as i32)).wrapping_neg();
__init[69].id = (((1 as i32)) as u32);
__init[69].name = ((b"AUX_OUT\0".as_ptr()) as *const u8);
__init[69].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[69].num_kcontrols = (0 as i32);
__init[69].reg = ((1 as i32)).wrapping_neg();
__init[70].id = (((1 as i32)) as u32);
__init[70].name = ((b"PCM_OUT\0".as_ptr()) as *const u8);
__init[70].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[70].num_kcontrols = (0 as i32);
__init[70].reg = ((1 as i32)).wrapping_neg();
__init[71].id = (0 as u32);
__init[71].name = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[71].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[71].num_kcontrols = (0 as i32);
__init[71].reg = ((1 as i32)).wrapping_neg();
__init[72].id = (0 as u32);
__init[72].name = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[72].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[72].num_kcontrols = (0 as i32);
__init[72].reg = ((1 as i32)).wrapping_neg();
__init[73].id = (0 as u32);
__init[73].name = ((b"RX_TX DEC2_INP\0".as_ptr()) as *const u8);
__init[73].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[73].num_kcontrols = (0 as i32);
__init[73].reg = ((1 as i32)).wrapping_neg();
__init[74].id = (0 as u32);
__init[74].name = ((b"RX_TX DEC3_INP\0".as_ptr()) as *const u8);
__init[74].kcontrol_news = (core::ptr::null_mut::<core::ffi::c_void>() as *const snd_kcontrol_new);
__init[74].num_kcontrols = (0 as i32);
__init[74].reg = ((1 as i32)).wrapping_neg();
__init[75].id = (((20 as i32)) as u32);
__init[75].name = ((b"RX_MCLK\0".as_ptr()) as *const u8);
__init[75].reg = ((1 as i32)).wrapping_neg();
__init[75].mask = (((1 as i32)) as u32);
__init[75].shift = (0 as u8);
__init[75].on_val = (((1 as i32)) as u32);
__init[75].off_val = (0 as u32);
__init[75].event = Some(lpass_cdc_rx_macro_mclk_event);
__init[75].event_flags = (((9 as i32)) as u16);
__init[75].subseq = (0 as i32);
__init } };
    pub static rx_audio_map: [snd_soc_dapm_route; 292] = unsafe { { let mut __init: [snd_soc_dapm_route; 292] = core::mem::zeroed();
__init[0].sink = ((b"RX AIF1 PB\0".as_ptr()) as *const u8);
__init[0].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[0].source = ((b"RX_MCLK\0".as_ptr()) as *const u8);
__init[1].sink = ((b"RX AIF2 PB\0".as_ptr()) as *const u8);
__init[1].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[1].source = ((b"RX_MCLK\0".as_ptr()) as *const u8);
__init[2].sink = ((b"RX AIF3 PB\0".as_ptr()) as *const u8);
__init[2].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[2].source = ((b"RX_MCLK\0".as_ptr()) as *const u8);
__init[3].sink = ((b"RX AIF4 PB\0".as_ptr()) as *const u8);
__init[3].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[3].source = ((b"RX_MCLK\0".as_ptr()) as *const u8);
__init[4].sink = ((b"RX AIF6 PB\0".as_ptr()) as *const u8);
__init[4].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[4].source = ((b"RX_MCLK\0".as_ptr()) as *const u8);
__init[5].sink = ((b"PCM_OUT\0".as_ptr()) as *const u8);
__init[5].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[5].source = ((b"RX AIF6 PB\0".as_ptr()) as *const u8);
__init[6].sink = ((b"RX_MACRO RX0 MUX\0".as_ptr()) as *const u8);
__init[6].control = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[6].source = ((b"RX AIF1 PB\0".as_ptr()) as *const u8);
__init[7].sink = ((b"RX_MACRO RX1 MUX\0".as_ptr()) as *const u8);
__init[7].control = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[7].source = ((b"RX AIF1 PB\0".as_ptr()) as *const u8);
__init[8].sink = ((b"RX_MACRO RX2 MUX\0".as_ptr()) as *const u8);
__init[8].control = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[8].source = ((b"RX AIF1 PB\0".as_ptr()) as *const u8);
__init[9].sink = ((b"RX_MACRO RX3 MUX\0".as_ptr()) as *const u8);
__init[9].control = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[9].source = ((b"RX AIF1 PB\0".as_ptr()) as *const u8);
__init[10].sink = ((b"RX_MACRO RX4 MUX\0".as_ptr()) as *const u8);
__init[10].control = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[10].source = ((b"RX AIF1 PB\0".as_ptr()) as *const u8);
__init[11].sink = ((b"RX_MACRO RX5 MUX\0".as_ptr()) as *const u8);
__init[11].control = ((b"AIF1_PB\0".as_ptr()) as *const u8);
__init[11].source = ((b"RX AIF1 PB\0".as_ptr()) as *const u8);
__init[12].sink = ((b"RX_MACRO RX0 MUX\0".as_ptr()) as *const u8);
__init[12].control = ((b"AIF2_PB\0".as_ptr()) as *const u8);
__init[12].source = ((b"RX AIF2 PB\0".as_ptr()) as *const u8);
__init[13].sink = ((b"RX_MACRO RX1 MUX\0".as_ptr()) as *const u8);
__init[13].control = ((b"AIF2_PB\0".as_ptr()) as *const u8);
__init[13].source = ((b"RX AIF2 PB\0".as_ptr()) as *const u8);
__init[14].sink = ((b"RX_MACRO RX2 MUX\0".as_ptr()) as *const u8);
__init[14].control = ((b"AIF2_PB\0".as_ptr()) as *const u8);
__init[14].source = ((b"RX AIF2 PB\0".as_ptr()) as *const u8);
__init[15].sink = ((b"RX_MACRO RX3 MUX\0".as_ptr()) as *const u8);
__init[15].control = ((b"AIF2_PB\0".as_ptr()) as *const u8);
__init[15].source = ((b"RX AIF2 PB\0".as_ptr()) as *const u8);
__init[16].sink = ((b"RX_MACRO RX4 MUX\0".as_ptr()) as *const u8);
__init[16].control = ((b"AIF2_PB\0".as_ptr()) as *const u8);
__init[16].source = ((b"RX AIF2 PB\0".as_ptr()) as *const u8);
__init[17].sink = ((b"RX_MACRO RX5 MUX\0".as_ptr()) as *const u8);
__init[17].control = ((b"AIF2_PB\0".as_ptr()) as *const u8);
__init[17].source = ((b"RX AIF2 PB\0".as_ptr()) as *const u8);
__init[18].sink = ((b"RX_MACRO RX0 MUX\0".as_ptr()) as *const u8);
__init[18].control = ((b"AIF3_PB\0".as_ptr()) as *const u8);
__init[18].source = ((b"RX AIF3 PB\0".as_ptr()) as *const u8);
__init[19].sink = ((b"RX_MACRO RX1 MUX\0".as_ptr()) as *const u8);
__init[19].control = ((b"AIF3_PB\0".as_ptr()) as *const u8);
__init[19].source = ((b"RX AIF3 PB\0".as_ptr()) as *const u8);
__init[20].sink = ((b"RX_MACRO RX2 MUX\0".as_ptr()) as *const u8);
__init[20].control = ((b"AIF3_PB\0".as_ptr()) as *const u8);
__init[20].source = ((b"RX AIF3 PB\0".as_ptr()) as *const u8);
__init[21].sink = ((b"RX_MACRO RX3 MUX\0".as_ptr()) as *const u8);
__init[21].control = ((b"AIF3_PB\0".as_ptr()) as *const u8);
__init[21].source = ((b"RX AIF3 PB\0".as_ptr()) as *const u8);
__init[22].sink = ((b"RX_MACRO RX4 MUX\0".as_ptr()) as *const u8);
__init[22].control = ((b"AIF3_PB\0".as_ptr()) as *const u8);
__init[22].source = ((b"RX AIF3 PB\0".as_ptr()) as *const u8);
__init[23].sink = ((b"RX_MACRO RX5 MUX\0".as_ptr()) as *const u8);
__init[23].control = ((b"AIF3_PB\0".as_ptr()) as *const u8);
__init[23].source = ((b"RX AIF3 PB\0".as_ptr()) as *const u8);
__init[24].sink = ((b"RX_MACRO RX0 MUX\0".as_ptr()) as *const u8);
__init[24].control = ((b"AIF4_PB\0".as_ptr()) as *const u8);
__init[24].source = ((b"RX AIF4 PB\0".as_ptr()) as *const u8);
__init[25].sink = ((b"RX_MACRO RX1 MUX\0".as_ptr()) as *const u8);
__init[25].control = ((b"AIF4_PB\0".as_ptr()) as *const u8);
__init[25].source = ((b"RX AIF4 PB\0".as_ptr()) as *const u8);
__init[26].sink = ((b"RX_MACRO RX2 MUX\0".as_ptr()) as *const u8);
__init[26].control = ((b"AIF4_PB\0".as_ptr()) as *const u8);
__init[26].source = ((b"RX AIF4 PB\0".as_ptr()) as *const u8);
__init[27].sink = ((b"RX_MACRO RX3 MUX\0".as_ptr()) as *const u8);
__init[27].control = ((b"AIF4_PB\0".as_ptr()) as *const u8);
__init[27].source = ((b"RX AIF4 PB\0".as_ptr()) as *const u8);
__init[28].sink = ((b"RX_MACRO RX4 MUX\0".as_ptr()) as *const u8);
__init[28].control = ((b"AIF4_PB\0".as_ptr()) as *const u8);
__init[28].source = ((b"RX AIF4 PB\0".as_ptr()) as *const u8);
__init[29].sink = ((b"RX_MACRO RX5 MUX\0".as_ptr()) as *const u8);
__init[29].control = ((b"AIF4_PB\0".as_ptr()) as *const u8);
__init[29].source = ((b"RX AIF4 PB\0".as_ptr()) as *const u8);
__init[30].sink = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[30].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[30].source = ((b"RX_MACRO RX0 MUX\0".as_ptr()) as *const u8);
__init[31].sink = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[31].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[31].source = ((b"RX_MACRO RX1 MUX\0".as_ptr()) as *const u8);
__init[32].sink = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[32].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[32].source = ((b"RX_MACRO RX2 MUX\0".as_ptr()) as *const u8);
__init[33].sink = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[33].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[33].source = ((b"RX_MACRO RX3 MUX\0".as_ptr()) as *const u8);
__init[34].sink = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[34].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[34].source = ((b"RX_MACRO RX4 MUX\0".as_ptr()) as *const u8);
__init[35].sink = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[35].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[35].source = ((b"RX_MACRO RX5 MUX\0".as_ptr()) as *const u8);
__init[36].sink = ((b"RX INT0_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[36].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[36].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[37].sink = ((b"RX INT0_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[37].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[37].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[38].sink = ((b"RX INT0_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[38].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[38].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[39].sink = ((b"RX INT0_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[39].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[39].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[40].sink = ((b"RX INT0_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[40].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[40].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[41].sink = ((b"RX INT0_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[41].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[41].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[42].sink = ((b"RX INT0_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[42].control = ((b"IIR0\0".as_ptr()) as *const u8);
__init[42].source = ((b"IIR0\0".as_ptr()) as *const u8);
__init[43].sink = ((b"RX INT0_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[43].control = ((b"IIR1\0".as_ptr()) as *const u8);
__init[43].source = ((b"IIR1\0".as_ptr()) as *const u8);
__init[44].sink = ((b"RX INT0_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[44].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[44].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[45].sink = ((b"RX INT0_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[45].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[45].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[46].sink = ((b"RX INT0_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[46].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[46].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[47].sink = ((b"RX INT0_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[47].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[47].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[48].sink = ((b"RX INT0_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[48].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[48].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[49].sink = ((b"RX INT0_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[49].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[49].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[50].sink = ((b"RX INT0_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[50].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[50].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[51].sink = ((b"RX INT0_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[51].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[51].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[52].sink = ((b"RX INT0_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[52].control = ((b"IIR0\0".as_ptr()) as *const u8);
__init[52].source = ((b"IIR0\0".as_ptr()) as *const u8);
__init[53].sink = ((b"RX INT0_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[53].control = ((b"IIR1\0".as_ptr()) as *const u8);
__init[53].source = ((b"IIR1\0".as_ptr()) as *const u8);
__init[54].sink = ((b"RX INT0_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[54].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[54].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[55].sink = ((b"RX INT0_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[55].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[55].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[56].sink = ((b"RX INT0_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[56].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[56].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[57].sink = ((b"RX INT0_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[57].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[57].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[58].sink = ((b"RX INT0_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[58].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[58].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[59].sink = ((b"RX INT0_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[59].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[59].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[60].sink = ((b"RX INT0_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[60].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[60].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[61].sink = ((b"RX INT0_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[61].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[61].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[62].sink = ((b"RX INT0_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[62].control = ((b"IIR0\0".as_ptr()) as *const u8);
__init[62].source = ((b"IIR0\0".as_ptr()) as *const u8);
__init[63].sink = ((b"RX INT0_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[63].control = ((b"IIR1\0".as_ptr()) as *const u8);
__init[63].source = ((b"IIR1\0".as_ptr()) as *const u8);
__init[64].sink = ((b"RX INT0_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[64].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[64].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[65].sink = ((b"RX INT0_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[65].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[65].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[66].sink = ((b"RX INT1_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[66].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[66].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[67].sink = ((b"RX INT1_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[67].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[67].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[68].sink = ((b"RX INT1_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[68].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[68].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[69].sink = ((b"RX INT1_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[69].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[69].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[70].sink = ((b"RX INT1_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[70].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[70].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[71].sink = ((b"RX INT1_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[71].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[71].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[72].sink = ((b"RX INT1_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[72].control = ((b"IIR0\0".as_ptr()) as *const u8);
__init[72].source = ((b"IIR0\0".as_ptr()) as *const u8);
__init[73].sink = ((b"RX INT1_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[73].control = ((b"IIR1\0".as_ptr()) as *const u8);
__init[73].source = ((b"IIR1\0".as_ptr()) as *const u8);
__init[74].sink = ((b"RX INT1_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[74].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[74].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[75].sink = ((b"RX INT1_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[75].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[75].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[76].sink = ((b"RX INT1_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[76].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[76].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[77].sink = ((b"RX INT1_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[77].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[77].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[78].sink = ((b"RX INT1_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[78].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[78].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[79].sink = ((b"RX INT1_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[79].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[79].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[80].sink = ((b"RX INT1_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[80].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[80].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[81].sink = ((b"RX INT1_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[81].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[81].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[82].sink = ((b"RX INT1_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[82].control = ((b"IIR0\0".as_ptr()) as *const u8);
__init[82].source = ((b"IIR0\0".as_ptr()) as *const u8);
__init[83].sink = ((b"RX INT1_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[83].control = ((b"IIR1\0".as_ptr()) as *const u8);
__init[83].source = ((b"IIR1\0".as_ptr()) as *const u8);
__init[84].sink = ((b"RX INT1_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[84].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[84].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[85].sink = ((b"RX INT1_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[85].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[85].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[86].sink = ((b"RX INT1_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[86].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[86].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[87].sink = ((b"RX INT1_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[87].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[87].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[88].sink = ((b"RX INT1_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[88].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[88].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[89].sink = ((b"RX INT1_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[89].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[89].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[90].sink = ((b"RX INT1_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[90].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[90].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[91].sink = ((b"RX INT1_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[91].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[91].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[92].sink = ((b"RX INT1_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[92].control = ((b"IIR0\0".as_ptr()) as *const u8);
__init[92].source = ((b"IIR0\0".as_ptr()) as *const u8);
__init[93].sink = ((b"RX INT1_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[93].control = ((b"IIR1\0".as_ptr()) as *const u8);
__init[93].source = ((b"IIR1\0".as_ptr()) as *const u8);
__init[94].sink = ((b"RX INT1_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[94].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[94].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[95].sink = ((b"RX INT1_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[95].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[95].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[96].sink = ((b"RX INT2_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[96].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[96].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[97].sink = ((b"RX INT2_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[97].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[97].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[98].sink = ((b"RX INT2_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[98].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[98].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[99].sink = ((b"RX INT2_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[99].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[99].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[100].sink = ((b"RX INT2_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[100].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[100].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[101].sink = ((b"RX INT2_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[101].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[101].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[102].sink = ((b"RX INT2_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[102].control = ((b"IIR0\0".as_ptr()) as *const u8);
__init[102].source = ((b"IIR0\0".as_ptr()) as *const u8);
__init[103].sink = ((b"RX INT2_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[103].control = ((b"IIR1\0".as_ptr()) as *const u8);
__init[103].source = ((b"IIR1\0".as_ptr()) as *const u8);
__init[104].sink = ((b"RX INT2_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[104].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[104].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[105].sink = ((b"RX INT2_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[105].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[105].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[106].sink = ((b"RX INT2_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[106].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[106].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[107].sink = ((b"RX INT2_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[107].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[107].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[108].sink = ((b"RX INT2_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[108].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[108].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[109].sink = ((b"RX INT2_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[109].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[109].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[110].sink = ((b"RX INT2_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[110].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[110].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[111].sink = ((b"RX INT2_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[111].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[111].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[112].sink = ((b"RX INT2_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[112].control = ((b"IIR0\0".as_ptr()) as *const u8);
__init[112].source = ((b"IIR0\0".as_ptr()) as *const u8);
__init[113].sink = ((b"RX INT2_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[113].control = ((b"IIR1\0".as_ptr()) as *const u8);
__init[113].source = ((b"IIR1\0".as_ptr()) as *const u8);
__init[114].sink = ((b"RX INT2_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[114].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[114].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[115].sink = ((b"RX INT2_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[115].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[115].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[116].sink = ((b"RX INT2_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[116].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[116].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[117].sink = ((b"RX INT2_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[117].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[117].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[118].sink = ((b"RX INT2_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[118].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[118].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[119].sink = ((b"RX INT2_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[119].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[119].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[120].sink = ((b"RX INT2_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[120].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[120].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[121].sink = ((b"RX INT2_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[121].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[121].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[122].sink = ((b"RX INT2_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[122].control = ((b"IIR0\0".as_ptr()) as *const u8);
__init[122].source = ((b"IIR0\0".as_ptr()) as *const u8);
__init[123].sink = ((b"RX INT2_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[123].control = ((b"IIR1\0".as_ptr()) as *const u8);
__init[123].source = ((b"IIR1\0".as_ptr()) as *const u8);
__init[124].sink = ((b"RX INT2_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[124].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[124].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[125].sink = ((b"RX INT2_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[125].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[125].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[126].sink = ((b"RX INT0_1 MIX1\0".as_ptr()) as *const u8);
__init[126].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[126].source = ((b"RX INT0_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[127].sink = ((b"RX INT0_1 MIX1\0".as_ptr()) as *const u8);
__init[127].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[127].source = ((b"RX INT0_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[128].sink = ((b"RX INT0_1 MIX1\0".as_ptr()) as *const u8);
__init[128].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[128].source = ((b"RX INT0_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[129].sink = ((b"RX INT1_1 MIX1\0".as_ptr()) as *const u8);
__init[129].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[129].source = ((b"RX INT1_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[130].sink = ((b"RX INT1_1 MIX1\0".as_ptr()) as *const u8);
__init[130].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[130].source = ((b"RX INT1_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[131].sink = ((b"RX INT1_1 MIX1\0".as_ptr()) as *const u8);
__init[131].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[131].source = ((b"RX INT1_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[132].sink = ((b"RX INT2_1 MIX1\0".as_ptr()) as *const u8);
__init[132].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[132].source = ((b"RX INT2_1 MIX1 INP0\0".as_ptr()) as *const u8);
__init[133].sink = ((b"RX INT2_1 MIX1\0".as_ptr()) as *const u8);
__init[133].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[133].source = ((b"RX INT2_1 MIX1 INP1\0".as_ptr()) as *const u8);
__init[134].sink = ((b"RX INT2_1 MIX1\0".as_ptr()) as *const u8);
__init[134].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[134].source = ((b"RX INT2_1 MIX1 INP2\0".as_ptr()) as *const u8);
__init[135].sink = ((b"RX MIX TX0 MUX\0".as_ptr()) as *const u8);
__init[135].control = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[135].source = ((b"RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[136].sink = ((b"RX MIX TX0 MUX\0".as_ptr()) as *const u8);
__init[136].control = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[136].source = ((b"RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[137].sink = ((b"RX MIX TX0 MUX\0".as_ptr()) as *const u8);
__init[137].control = ((b"RX_MIX2\0".as_ptr()) as *const u8);
__init[137].source = ((b"RX INT2 SEC MIX\0".as_ptr()) as *const u8);
__init[138].sink = ((b"RX MIX TX1 MUX\0".as_ptr()) as *const u8);
__init[138].control = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[138].source = ((b"RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[139].sink = ((b"RX MIX TX1 MUX\0".as_ptr()) as *const u8);
__init[139].control = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[139].source = ((b"RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[140].sink = ((b"RX MIX TX1 MUX\0".as_ptr()) as *const u8);
__init[140].control = ((b"RX_MIX2\0".as_ptr()) as *const u8);
__init[140].source = ((b"RX INT2 SEC MIX\0".as_ptr()) as *const u8);
__init[141].sink = ((b"RX MIX TX2 MUX\0".as_ptr()) as *const u8);
__init[141].control = ((b"RX_MIX0\0".as_ptr()) as *const u8);
__init[141].source = ((b"RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[142].sink = ((b"RX MIX TX2 MUX\0".as_ptr()) as *const u8);
__init[142].control = ((b"RX_MIX1\0".as_ptr()) as *const u8);
__init[142].source = ((b"RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[143].sink = ((b"RX MIX TX2 MUX\0".as_ptr()) as *const u8);
__init[143].control = ((b"RX_MIX2\0".as_ptr()) as *const u8);
__init[143].source = ((b"RX INT2 SEC MIX\0".as_ptr()) as *const u8);
__init[144].sink = ((b"RX AIF_ECHO\0".as_ptr()) as *const u8);
__init[144].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[144].source = ((b"RX MIX TX0 MUX\0".as_ptr()) as *const u8);
__init[145].sink = ((b"RX AIF_ECHO\0".as_ptr()) as *const u8);
__init[145].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[145].source = ((b"RX MIX TX1 MUX\0".as_ptr()) as *const u8);
__init[146].sink = ((b"RX AIF_ECHO\0".as_ptr()) as *const u8);
__init[146].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[146].source = ((b"RX MIX TX2 MUX\0".as_ptr()) as *const u8);
__init[147].sink = ((b"RX AIF_ECHO\0".as_ptr()) as *const u8);
__init[147].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[147].source = ((b"RX_MCLK\0".as_ptr()) as *const u8);
__init[148].sink = ((b"RX INT0_2 MUX\0".as_ptr()) as *const u8);
__init[148].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[148].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[149].sink = ((b"RX INT0_2 MUX\0".as_ptr()) as *const u8);
__init[149].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[149].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[150].sink = ((b"RX INT0_2 MUX\0".as_ptr()) as *const u8);
__init[150].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[150].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[151].sink = ((b"RX INT0_2 MUX\0".as_ptr()) as *const u8);
__init[151].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[151].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[152].sink = ((b"RX INT0_2 MUX\0".as_ptr()) as *const u8);
__init[152].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[152].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[153].sink = ((b"RX INT0_2 MUX\0".as_ptr()) as *const u8);
__init[153].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[153].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[154].sink = ((b"RX INT0_2 INTERP\0".as_ptr()) as *const u8);
__init[154].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[154].source = ((b"RX INT0_2 MUX\0".as_ptr()) as *const u8);
__init[155].sink = ((b"RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[155].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[155].source = ((b"RX INT0_2 INTERP\0".as_ptr()) as *const u8);
__init[156].sink = ((b"RX INT1_2 MUX\0".as_ptr()) as *const u8);
__init[156].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[156].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[157].sink = ((b"RX INT1_2 MUX\0".as_ptr()) as *const u8);
__init[157].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[157].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[158].sink = ((b"RX INT1_2 MUX\0".as_ptr()) as *const u8);
__init[158].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[158].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[159].sink = ((b"RX INT1_2 MUX\0".as_ptr()) as *const u8);
__init[159].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[159].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[160].sink = ((b"RX INT1_2 MUX\0".as_ptr()) as *const u8);
__init[160].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[160].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[161].sink = ((b"RX INT1_2 MUX\0".as_ptr()) as *const u8);
__init[161].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[161].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[162].sink = ((b"RX INT1_2 INTERP\0".as_ptr()) as *const u8);
__init[162].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[162].source = ((b"RX INT1_2 MUX\0".as_ptr()) as *const u8);
__init[163].sink = ((b"RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[163].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[163].source = ((b"RX INT1_2 INTERP\0".as_ptr()) as *const u8);
__init[164].sink = ((b"RX INT2_2 MUX\0".as_ptr()) as *const u8);
__init[164].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[164].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[165].sink = ((b"RX INT2_2 MUX\0".as_ptr()) as *const u8);
__init[165].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[165].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[166].sink = ((b"RX INT2_2 MUX\0".as_ptr()) as *const u8);
__init[166].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[166].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[167].sink = ((b"RX INT2_2 MUX\0".as_ptr()) as *const u8);
__init[167].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[167].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[168].sink = ((b"RX INT2_2 MUX\0".as_ptr()) as *const u8);
__init[168].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[168].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[169].sink = ((b"RX INT2_2 MUX\0".as_ptr()) as *const u8);
__init[169].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[169].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[170].sink = ((b"RX INT2_2 INTERP\0".as_ptr()) as *const u8);
__init[170].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[170].source = ((b"RX INT2_2 MUX\0".as_ptr()) as *const u8);
__init[171].sink = ((b"RX INT2 SEC MIX\0".as_ptr()) as *const u8);
__init[171].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[171].source = ((b"RX INT2_2 INTERP\0".as_ptr()) as *const u8);
__init[172].sink = ((b"RX INT0_1 INTERP\0".as_ptr()) as *const u8);
__init[172].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[172].source = ((b"RX INT0_1 MIX1\0".as_ptr()) as *const u8);
__init[173].sink = ((b"RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[173].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[173].source = ((b"RX INT0_1 INTERP\0".as_ptr()) as *const u8);
__init[174].sink = ((b"RX INT0 MIX2\0".as_ptr()) as *const u8);
__init[174].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[174].source = ((b"RX INT0 SEC MIX\0".as_ptr()) as *const u8);
__init[175].sink = ((b"RX INT0 MIX2\0".as_ptr()) as *const u8);
__init[175].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[175].source = ((b"RX INT0 MIX2 INP\0".as_ptr()) as *const u8);
__init[176].sink = ((b"RX INT0 DEM MUX\0".as_ptr()) as *const u8);
__init[176].control = ((b"CLSH_DSM_OUT\0".as_ptr()) as *const u8);
__init[176].source = ((b"RX INT0 MIX2\0".as_ptr()) as *const u8);
__init[177].sink = ((b"HPHL_OUT\0".as_ptr()) as *const u8);
__init[177].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[177].source = ((b"RX INT0 DEM MUX\0".as_ptr()) as *const u8);
__init[178].sink = ((b"HPHL_OUT\0".as_ptr()) as *const u8);
__init[178].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[178].source = ((b"RX_MCLK\0".as_ptr()) as *const u8);
__init[179].sink = ((b"RX INT1_1 INTERP\0".as_ptr()) as *const u8);
__init[179].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[179].source = ((b"RX INT1_1 MIX1\0".as_ptr()) as *const u8);
__init[180].sink = ((b"RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[180].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[180].source = ((b"RX INT1_1 INTERP\0".as_ptr()) as *const u8);
__init[181].sink = ((b"RX INT1 MIX2\0".as_ptr()) as *const u8);
__init[181].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[181].source = ((b"RX INT1 SEC MIX\0".as_ptr()) as *const u8);
__init[182].sink = ((b"RX INT1 MIX2\0".as_ptr()) as *const u8);
__init[182].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[182].source = ((b"RX INT1 MIX2 INP\0".as_ptr()) as *const u8);
__init[183].sink = ((b"RX INT1 DEM MUX\0".as_ptr()) as *const u8);
__init[183].control = ((b"CLSH_DSM_OUT\0".as_ptr()) as *const u8);
__init[183].source = ((b"RX INT1 MIX2\0".as_ptr()) as *const u8);
__init[184].sink = ((b"HPHR_OUT\0".as_ptr()) as *const u8);
__init[184].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[184].source = ((b"RX INT1 DEM MUX\0".as_ptr()) as *const u8);
__init[185].sink = ((b"HPHR_OUT\0".as_ptr()) as *const u8);
__init[185].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[185].source = ((b"RX_MCLK\0".as_ptr()) as *const u8);
__init[186].sink = ((b"RX INT2_1 INTERP\0".as_ptr()) as *const u8);
__init[186].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[186].source = ((b"RX INT2_1 MIX1\0".as_ptr()) as *const u8);
__init[187].sink = ((b"RX INT2_1 VBAT\0".as_ptr()) as *const u8);
__init[187].control = ((b"RX AUX VBAT Enable\0".as_ptr()) as *const u8);
__init[187].source = ((b"RX INT2_1 INTERP\0".as_ptr()) as *const u8);
__init[188].sink = ((b"RX INT2 SEC MIX\0".as_ptr()) as *const u8);
__init[188].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[188].source = ((b"RX INT2_1 VBAT\0".as_ptr()) as *const u8);
__init[189].sink = ((b"RX INT2 SEC MIX\0".as_ptr()) as *const u8);
__init[189].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[189].source = ((b"RX INT2_1 INTERP\0".as_ptr()) as *const u8);
__init[190].sink = ((b"RX INT2 MIX2\0".as_ptr()) as *const u8);
__init[190].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[190].source = ((b"RX INT2 SEC MIX\0".as_ptr()) as *const u8);
__init[191].sink = ((b"RX INT2 MIX2\0".as_ptr()) as *const u8);
__init[191].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[191].source = ((b"RX INT2 MIX2 INP\0".as_ptr()) as *const u8);
__init[192].sink = ((b"AUX_OUT\0".as_ptr()) as *const u8);
__init[192].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[192].source = ((b"RX INT2 MIX2\0".as_ptr()) as *const u8);
__init[193].sink = ((b"AUX_OUT\0".as_ptr()) as *const u8);
__init[193].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[193].source = ((b"RX_MCLK\0".as_ptr()) as *const u8);
__init[194].sink = ((b"IIR0\0".as_ptr()) as *const u8);
__init[194].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[194].source = ((b"RX_MCLK\0".as_ptr()) as *const u8);
__init[195].sink = ((b"IIR0\0".as_ptr()) as *const u8);
__init[195].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[195].source = ((b"IIR0 INP0 MUX\0".as_ptr()) as *const u8);
__init[196].sink = ((b"IIR0 INP0 MUX\0".as_ptr()) as *const u8);
__init[196].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[196].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[197].sink = ((b"IIR0 INP0 MUX\0".as_ptr()) as *const u8);
__init[197].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[197].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[198].sink = ((b"IIR0 INP0 MUX\0".as_ptr()) as *const u8);
__init[198].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[198].source = ((b"RX_TX DEC2_INP\0".as_ptr()) as *const u8);
__init[199].sink = ((b"IIR0 INP0 MUX\0".as_ptr()) as *const u8);
__init[199].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[199].source = ((b"RX_TX DEC3_INP\0".as_ptr()) as *const u8);
__init[200].sink = ((b"IIR0 INP0 MUX\0".as_ptr()) as *const u8);
__init[200].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[200].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[201].sink = ((b"IIR0 INP0 MUX\0".as_ptr()) as *const u8);
__init[201].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[201].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[202].sink = ((b"IIR0 INP0 MUX\0".as_ptr()) as *const u8);
__init[202].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[202].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[203].sink = ((b"IIR0 INP0 MUX\0".as_ptr()) as *const u8);
__init[203].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[203].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[204].sink = ((b"IIR0 INP0 MUX\0".as_ptr()) as *const u8);
__init[204].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[204].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[205].sink = ((b"IIR0 INP0 MUX\0".as_ptr()) as *const u8);
__init[205].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[205].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[206].sink = ((b"IIR0\0".as_ptr()) as *const u8);
__init[206].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[206].source = ((b"IIR0 INP1 MUX\0".as_ptr()) as *const u8);
__init[207].sink = ((b"IIR0 INP1 MUX\0".as_ptr()) as *const u8);
__init[207].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[207].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[208].sink = ((b"IIR0 INP1 MUX\0".as_ptr()) as *const u8);
__init[208].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[208].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[209].sink = ((b"IIR0 INP1 MUX\0".as_ptr()) as *const u8);
__init[209].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[209].source = ((b"RX_TX DEC2_INP\0".as_ptr()) as *const u8);
__init[210].sink = ((b"IIR0 INP1 MUX\0".as_ptr()) as *const u8);
__init[210].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[210].source = ((b"RX_TX DEC3_INP\0".as_ptr()) as *const u8);
__init[211].sink = ((b"IIR0 INP1 MUX\0".as_ptr()) as *const u8);
__init[211].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[211].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[212].sink = ((b"IIR0 INP1 MUX\0".as_ptr()) as *const u8);
__init[212].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[212].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[213].sink = ((b"IIR0 INP1 MUX\0".as_ptr()) as *const u8);
__init[213].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[213].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[214].sink = ((b"IIR0 INP1 MUX\0".as_ptr()) as *const u8);
__init[214].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[214].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[215].sink = ((b"IIR0 INP1 MUX\0".as_ptr()) as *const u8);
__init[215].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[215].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[216].sink = ((b"IIR0 INP1 MUX\0".as_ptr()) as *const u8);
__init[216].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[216].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[217].sink = ((b"IIR0\0".as_ptr()) as *const u8);
__init[217].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[217].source = ((b"IIR0 INP2 MUX\0".as_ptr()) as *const u8);
__init[218].sink = ((b"IIR0 INP2 MUX\0".as_ptr()) as *const u8);
__init[218].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[218].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[219].sink = ((b"IIR0 INP2 MUX\0".as_ptr()) as *const u8);
__init[219].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[219].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[220].sink = ((b"IIR0 INP2 MUX\0".as_ptr()) as *const u8);
__init[220].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[220].source = ((b"RX_TX DEC2_INP\0".as_ptr()) as *const u8);
__init[221].sink = ((b"IIR0 INP2 MUX\0".as_ptr()) as *const u8);
__init[221].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[221].source = ((b"RX_TX DEC3_INP\0".as_ptr()) as *const u8);
__init[222].sink = ((b"IIR0 INP2 MUX\0".as_ptr()) as *const u8);
__init[222].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[222].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[223].sink = ((b"IIR0 INP2 MUX\0".as_ptr()) as *const u8);
__init[223].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[223].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[224].sink = ((b"IIR0 INP2 MUX\0".as_ptr()) as *const u8);
__init[224].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[224].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[225].sink = ((b"IIR0 INP2 MUX\0".as_ptr()) as *const u8);
__init[225].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[225].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[226].sink = ((b"IIR0 INP2 MUX\0".as_ptr()) as *const u8);
__init[226].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[226].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[227].sink = ((b"IIR0 INP2 MUX\0".as_ptr()) as *const u8);
__init[227].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[227].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[228].sink = ((b"IIR0\0".as_ptr()) as *const u8);
__init[228].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[228].source = ((b"IIR0 INP3 MUX\0".as_ptr()) as *const u8);
__init[229].sink = ((b"IIR0 INP3 MUX\0".as_ptr()) as *const u8);
__init[229].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[229].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[230].sink = ((b"IIR0 INP3 MUX\0".as_ptr()) as *const u8);
__init[230].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[230].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[231].sink = ((b"IIR0 INP3 MUX\0".as_ptr()) as *const u8);
__init[231].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[231].source = ((b"RX_TX DEC2_INP\0".as_ptr()) as *const u8);
__init[232].sink = ((b"IIR0 INP3 MUX\0".as_ptr()) as *const u8);
__init[232].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[232].source = ((b"RX_TX DEC3_INP\0".as_ptr()) as *const u8);
__init[233].sink = ((b"IIR0 INP3 MUX\0".as_ptr()) as *const u8);
__init[233].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[233].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[234].sink = ((b"IIR0 INP3 MUX\0".as_ptr()) as *const u8);
__init[234].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[234].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[235].sink = ((b"IIR0 INP3 MUX\0".as_ptr()) as *const u8);
__init[235].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[235].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[236].sink = ((b"IIR0 INP3 MUX\0".as_ptr()) as *const u8);
__init[236].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[236].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[237].sink = ((b"IIR0 INP3 MUX\0".as_ptr()) as *const u8);
__init[237].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[237].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[238].sink = ((b"IIR0 INP3 MUX\0".as_ptr()) as *const u8);
__init[238].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[238].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[239].sink = ((b"IIR1\0".as_ptr()) as *const u8);
__init[239].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[239].source = ((b"RX_MCLK\0".as_ptr()) as *const u8);
__init[240].sink = ((b"IIR1\0".as_ptr()) as *const u8);
__init[240].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[240].source = ((b"IIR1 INP0 MUX\0".as_ptr()) as *const u8);
__init[241].sink = ((b"IIR1 INP0 MUX\0".as_ptr()) as *const u8);
__init[241].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[241].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[242].sink = ((b"IIR1 INP0 MUX\0".as_ptr()) as *const u8);
__init[242].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[242].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[243].sink = ((b"IIR1 INP0 MUX\0".as_ptr()) as *const u8);
__init[243].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[243].source = ((b"RX_TX DEC2_INP\0".as_ptr()) as *const u8);
__init[244].sink = ((b"IIR1 INP0 MUX\0".as_ptr()) as *const u8);
__init[244].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[244].source = ((b"RX_TX DEC3_INP\0".as_ptr()) as *const u8);
__init[245].sink = ((b"IIR1 INP0 MUX\0".as_ptr()) as *const u8);
__init[245].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[245].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[246].sink = ((b"IIR1 INP0 MUX\0".as_ptr()) as *const u8);
__init[246].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[246].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[247].sink = ((b"IIR1 INP0 MUX\0".as_ptr()) as *const u8);
__init[247].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[247].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[248].sink = ((b"IIR1 INP0 MUX\0".as_ptr()) as *const u8);
__init[248].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[248].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[249].sink = ((b"IIR1 INP0 MUX\0".as_ptr()) as *const u8);
__init[249].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[249].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[250].sink = ((b"IIR1 INP0 MUX\0".as_ptr()) as *const u8);
__init[250].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[250].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[251].sink = ((b"IIR1\0".as_ptr()) as *const u8);
__init[251].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[251].source = ((b"IIR1 INP1 MUX\0".as_ptr()) as *const u8);
__init[252].sink = ((b"IIR1 INP1 MUX\0".as_ptr()) as *const u8);
__init[252].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[252].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[253].sink = ((b"IIR1 INP1 MUX\0".as_ptr()) as *const u8);
__init[253].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[253].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[254].sink = ((b"IIR1 INP1 MUX\0".as_ptr()) as *const u8);
__init[254].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[254].source = ((b"RX_TX DEC2_INP\0".as_ptr()) as *const u8);
__init[255].sink = ((b"IIR1 INP1 MUX\0".as_ptr()) as *const u8);
__init[255].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[255].source = ((b"RX_TX DEC3_INP\0".as_ptr()) as *const u8);
__init[256].sink = ((b"IIR1 INP1 MUX\0".as_ptr()) as *const u8);
__init[256].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[256].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[257].sink = ((b"IIR1 INP1 MUX\0".as_ptr()) as *const u8);
__init[257].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[257].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[258].sink = ((b"IIR1 INP1 MUX\0".as_ptr()) as *const u8);
__init[258].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[258].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[259].sink = ((b"IIR1 INP1 MUX\0".as_ptr()) as *const u8);
__init[259].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[259].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[260].sink = ((b"IIR1 INP1 MUX\0".as_ptr()) as *const u8);
__init[260].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[260].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[261].sink = ((b"IIR1 INP1 MUX\0".as_ptr()) as *const u8);
__init[261].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[261].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[262].sink = ((b"IIR1\0".as_ptr()) as *const u8);
__init[262].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[262].source = ((b"IIR1 INP2 MUX\0".as_ptr()) as *const u8);
__init[263].sink = ((b"IIR1 INP2 MUX\0".as_ptr()) as *const u8);
__init[263].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[263].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[264].sink = ((b"IIR1 INP2 MUX\0".as_ptr()) as *const u8);
__init[264].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[264].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[265].sink = ((b"IIR1 INP2 MUX\0".as_ptr()) as *const u8);
__init[265].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[265].source = ((b"RX_TX DEC2_INP\0".as_ptr()) as *const u8);
__init[266].sink = ((b"IIR1 INP2 MUX\0".as_ptr()) as *const u8);
__init[266].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[266].source = ((b"RX_TX DEC3_INP\0".as_ptr()) as *const u8);
__init[267].sink = ((b"IIR1 INP2 MUX\0".as_ptr()) as *const u8);
__init[267].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[267].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[268].sink = ((b"IIR1 INP2 MUX\0".as_ptr()) as *const u8);
__init[268].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[268].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[269].sink = ((b"IIR1 INP2 MUX\0".as_ptr()) as *const u8);
__init[269].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[269].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[270].sink = ((b"IIR1 INP2 MUX\0".as_ptr()) as *const u8);
__init[270].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[270].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[271].sink = ((b"IIR1 INP2 MUX\0".as_ptr()) as *const u8);
__init[271].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[271].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[272].sink = ((b"IIR1 INP2 MUX\0".as_ptr()) as *const u8);
__init[272].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[272].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[273].sink = ((b"IIR1\0".as_ptr()) as *const u8);
__init[273].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[273].source = ((b"IIR1 INP3 MUX\0".as_ptr()) as *const u8);
__init[274].sink = ((b"IIR1 INP3 MUX\0".as_ptr()) as *const u8);
__init[274].control = ((b"DEC0\0".as_ptr()) as *const u8);
__init[274].source = ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8);
__init[275].sink = ((b"IIR1 INP3 MUX\0".as_ptr()) as *const u8);
__init[275].control = ((b"DEC1\0".as_ptr()) as *const u8);
__init[275].source = ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8);
__init[276].sink = ((b"IIR1 INP3 MUX\0".as_ptr()) as *const u8);
__init[276].control = ((b"DEC2\0".as_ptr()) as *const u8);
__init[276].source = ((b"RX_TX DEC2_INP\0".as_ptr()) as *const u8);
__init[277].sink = ((b"IIR1 INP3 MUX\0".as_ptr()) as *const u8);
__init[277].control = ((b"DEC3\0".as_ptr()) as *const u8);
__init[277].source = ((b"RX_TX DEC3_INP\0".as_ptr()) as *const u8);
__init[278].sink = ((b"IIR1 INP3 MUX\0".as_ptr()) as *const u8);
__init[278].control = ((b"RX0\0".as_ptr()) as *const u8);
__init[278].source = ((b"RX_RX0\0".as_ptr()) as *const u8);
__init[279].sink = ((b"IIR1 INP3 MUX\0".as_ptr()) as *const u8);
__init[279].control = ((b"RX1\0".as_ptr()) as *const u8);
__init[279].source = ((b"RX_RX1\0".as_ptr()) as *const u8);
__init[280].sink = ((b"IIR1 INP3 MUX\0".as_ptr()) as *const u8);
__init[280].control = ((b"RX2\0".as_ptr()) as *const u8);
__init[280].source = ((b"RX_RX2\0".as_ptr()) as *const u8);
__init[281].sink = ((b"IIR1 INP3 MUX\0".as_ptr()) as *const u8);
__init[281].control = ((b"RX3\0".as_ptr()) as *const u8);
__init[281].source = ((b"RX_RX3\0".as_ptr()) as *const u8);
__init[282].sink = ((b"IIR1 INP3 MUX\0".as_ptr()) as *const u8);
__init[282].control = ((b"RX4\0".as_ptr()) as *const u8);
__init[282].source = ((b"RX_RX4\0".as_ptr()) as *const u8);
__init[283].sink = ((b"IIR1 INP3 MUX\0".as_ptr()) as *const u8);
__init[283].control = ((b"RX5\0".as_ptr()) as *const u8);
__init[283].source = ((b"RX_RX5\0".as_ptr()) as *const u8);
__init[284].sink = ((b"SRC0\0".as_ptr()) as *const u8);
__init[284].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[284].source = ((b"IIR0\0".as_ptr()) as *const u8);
__init[285].sink = ((b"SRC1\0".as_ptr()) as *const u8);
__init[285].control = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init[285].source = ((b"IIR1\0".as_ptr()) as *const u8);
__init[286].sink = ((b"RX INT0 MIX2 INP\0".as_ptr()) as *const u8);
__init[286].control = ((b"SRC0\0".as_ptr()) as *const u8);
__init[286].source = ((b"SRC0\0".as_ptr()) as *const u8);
__init[287].sink = ((b"RX INT0 MIX2 INP\0".as_ptr()) as *const u8);
__init[287].control = ((b"SRC1\0".as_ptr()) as *const u8);
__init[287].source = ((b"SRC1\0".as_ptr()) as *const u8);
__init[288].sink = ((b"RX INT1 MIX2 INP\0".as_ptr()) as *const u8);
__init[288].control = ((b"SRC0\0".as_ptr()) as *const u8);
__init[288].source = ((b"SRC0\0".as_ptr()) as *const u8);
__init[289].sink = ((b"RX INT1 MIX2 INP\0".as_ptr()) as *const u8);
__init[289].control = ((b"SRC1\0".as_ptr()) as *const u8);
__init[289].source = ((b"SRC1\0".as_ptr()) as *const u8);
__init[290].sink = ((b"RX INT2 MIX2 INP\0".as_ptr()) as *const u8);
__init[290].control = ((b"SRC0\0".as_ptr()) as *const u8);
__init[290].source = ((b"SRC0\0".as_ptr()) as *const u8);
__init[291].sink = ((b"RX INT2 MIX2 INP\0".as_ptr()) as *const u8);
__init[291].control = ((b"SRC1\0".as_ptr()) as *const u8);
__init[291].source = ((b"SRC1\0".as_ptr()) as *const u8);
__init } };
    pub static lpass_cdc_rx_macro_reg_init: [lpass_cdc_rx_macro_reg_mask_val; 6] = unsafe { { let mut __init: [lpass_cdc_rx_macro_reg_mask_val; 6] = core::mem::zeroed();
__init[0].reg = (((5172 as i32)) as u16);
__init[0].mask = (((7 as i32)) as u8);
__init[0].val = (((2 as i32)) as u8);
__init[1].reg = (((5364 as i32)) as u16);
__init[1].mask = (((7 as i32)) as u8);
__init[1].val = (((2 as i32)) as u8);
__init[2].reg = (((5568 as i32)) as u16);
__init[2].mask = (((7 as i32)) as u8);
__init[2].val = (((2 as i32)) as u8);
__init[3].reg = (((5136 as i32)) as u16);
__init[3].mask = (((3 as i32)) as u8);
__init[3].val = (((2 as i32)) as u8);
__init[4].reg = (((5328 as i32)) as u16);
__init[4].mask = (((3 as i32)) as u8);
__init[4].val = (((2 as i32)) as u8);
__init[5].reg = (((5520 as i32)) as u16);
__init[5].mask = (((3 as i32)) as u8);
__init[5].val = (((2 as i32)) as u8);
__init } };
    pub static lpass_cdc_rx_macro_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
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
__init[0].compatible[15] = 114u8;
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
    pub static mut lpass_cdc_rx_macro_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"lpass_cdc_rx_macro\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.pm = (((&raw const (lpass_cdc_dev_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (lpass_cdc_rx_macro_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(lpass_cdc_rx_macro_probe);
__init.remove = Some(lpass_cdc_rx_macro_remove);
__init } };
}
use __globals::imped_index;
use __globals::comp_coeff_table;
use __globals::comp_setting_table;
use __globals::imped_table;
use __globals::sr_val_tbl;
use __globals::lpass_cdc_rx_macro_dai;
use __globals::digital_gain;
use __globals::rx_int_mix_mux_text;
use __globals::rx_prim_mix_text;
use __globals::rx_sidetone_mix_text;
use __globals::iir_inp_mux_text;
use __globals::rx_int_dem_inp_mux_text;
use __globals::rx_int0_1_interp_mux_text;
use __globals::rx_int1_1_interp_mux_text;
use __globals::rx_int2_1_interp_mux_text;
use __globals::rx_int0_2_interp_mux_text;
use __globals::rx_int1_2_interp_mux_text;
use __globals::rx_int2_2_interp_mux_text;
use __globals::lpass_cdc_rx_macro_mux_text;
use __globals::lpass_cdc_rx_macro_ear_mode_text;
use __globals::lpass_cdc_rx_macro_ear_mode_enum;
use __globals::lpass_cdc_rx_macro_hph_hd2_mode_text;
use __globals::lpass_cdc_rx_macro_hph_hd2_mode_enum;
use __globals::lpass_cdc_rx_macro_hph_pwr_mode_text;
use __globals::lpass_cdc_rx_macro_hph_pwr_mode_enum;
use __globals::lpass_cdc_rx_macro_vbat_bcl_gsm_mode_text;
use __globals::lpass_cdc_rx_macro_vbat_bcl_gsm_mode_enum;
use __globals::lpass_cdc_rx_macro_fir_filter_text;
use __globals::lpass_cdc_rx_macro_fir_filter_enum;
use __globals::__kforge_cl_0;
use __globals::rx_int2_1_vbat_mix_switch;
use __globals::hph_idle_detect_text;
use __globals::hph_idle_detect_enum;
use __globals::rx_int0_2_enum;
use __globals::rx_int0_2_mux;
use __globals::rx_int1_2_enum;
use __globals::rx_int1_2_mux;
use __globals::rx_int2_2_enum;
use __globals::rx_int2_2_mux;
use __globals::rx_int0_1_mix_inp0_enum;
use __globals::rx_int0_1_mix_inp0_mux;
use __globals::rx_int0_1_mix_inp1_enum;
use __globals::rx_int0_1_mix_inp1_mux;
use __globals::rx_int0_1_mix_inp2_enum;
use __globals::rx_int0_1_mix_inp2_mux;
use __globals::rx_int1_1_mix_inp0_enum;
use __globals::rx_int1_1_mix_inp0_mux;
use __globals::rx_int1_1_mix_inp1_enum;
use __globals::rx_int1_1_mix_inp1_mux;
use __globals::rx_int1_1_mix_inp2_enum;
use __globals::rx_int1_1_mix_inp2_mux;
use __globals::rx_int2_1_mix_inp0_enum;
use __globals::rx_int2_1_mix_inp0_mux;
use __globals::rx_int2_1_mix_inp1_enum;
use __globals::rx_int2_1_mix_inp1_mux;
use __globals::rx_int2_1_mix_inp2_enum;
use __globals::rx_int2_1_mix_inp2_mux;
use __globals::rx_int0_mix2_inp_enum;
use __globals::rx_int0_mix2_inp_mux;
use __globals::rx_int1_mix2_inp_enum;
use __globals::rx_int1_mix2_inp_mux;
use __globals::rx_int2_mix2_inp_enum;
use __globals::rx_int2_mix2_inp_mux;
use __globals::iir0_inp0_enum;
use __globals::iir0_inp0_mux;
use __globals::iir0_inp1_enum;
use __globals::iir0_inp1_mux;
use __globals::iir0_inp2_enum;
use __globals::iir0_inp2_mux;
use __globals::iir0_inp3_enum;
use __globals::iir0_inp3_mux;
use __globals::iir1_inp0_enum;
use __globals::iir1_inp0_mux;
use __globals::iir1_inp1_enum;
use __globals::iir1_inp1_mux;
use __globals::iir1_inp2_enum;
use __globals::iir1_inp2_mux;
use __globals::iir1_inp3_enum;
use __globals::iir1_inp3_mux;
use __globals::rx_int0_1_interp_enum;
use __globals::rx_int0_1_interp_mux;
use __globals::rx_int1_1_interp_enum;
use __globals::rx_int1_1_interp_mux;
use __globals::rx_int2_1_interp_enum;
use __globals::rx_int2_1_interp_mux;
use __globals::rx_int0_2_interp_enum;
use __globals::rx_int0_2_interp_mux;
use __globals::rx_int1_2_interp_enum;
use __globals::rx_int1_2_interp_mux;
use __globals::rx_int2_2_interp_enum;
use __globals::rx_int2_2_interp_mux;
use __globals::rx_int0_dem_inp_enum;
use __globals::rx_int0_dem_inp_mux;
use __globals::rx_int1_dem_inp_enum;
use __globals::rx_int1_dem_inp_mux;
use __globals::lpass_cdc_rx_macro_rx0_enum;
use __globals::lpass_cdc_rx_macro_rx0_mux;
use __globals::lpass_cdc_rx_macro_rx1_enum;
use __globals::lpass_cdc_rx_macro_rx1_mux;
use __globals::lpass_cdc_rx_macro_rx2_enum;
use __globals::lpass_cdc_rx_macro_rx2_mux;
use __globals::lpass_cdc_rx_macro_rx3_enum;
use __globals::lpass_cdc_rx_macro_rx3_mux;
use __globals::lpass_cdc_rx_macro_rx4_enum;
use __globals::lpass_cdc_rx_macro_rx4_mux;
use __globals::lpass_cdc_rx_macro_rx5_enum;
use __globals::lpass_cdc_rx_macro_rx5_mux;
use __globals::rx_echo_mux_text;
use __globals::rx_mix_tx2_mux_enum;
use __globals::rx_mix_tx2_mux;
use __globals::rx_mix_tx1_mux_enum;
use __globals::rx_mix_tx1_mux;
use __globals::rx_mix_tx0_mux_enum;
use __globals::rx_mix_tx0_mux;
use __globals::lpass_cdc_rx_macro_dai_ops;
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
use __globals::__kforge_cl_15;
use __globals::__kforge_cl_16;
use __globals::__kforge_cl_17;
use __globals::__kforge_cl_18;
use __globals::__kforge_cl_19;
use __globals::__kforge_cl_20;
use __globals::__kforge_cl_21;
use __globals::__kforge_cl_22;
use __globals::__kforge_cl_23;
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
use __globals::__kforge_cl_35;
use __globals::__kforge_cl_36;
use __globals::__kforge_cl_37;
use __globals::__kforge_cl_38;
use __globals::__kforge_cl_39;
use __globals::__kforge_cl_40;
use __globals::__kforge_cl_41;
use __globals::__kforge_cl_42;
use __globals::__kforge_cl_43;
use __globals::__kforge_cl_44;
use __globals::__kforge_cl_45;
use __globals::lpass_cdc_rx_macro_snd_controls;
use __globals::lpass_cdc_rx_macro_dapm_widgets;
use __globals::rx_audio_map;
use __globals::lpass_cdc_rx_macro_reg_init;
use __globals::lpass_cdc_rx_macro_dt_match;
use __globals::lpass_cdc_dev_pm_ops;
use __globals::lpass_cdc_rx_macro_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, lpass_cdc_rx_macro_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, lpass_cdc_rx_macro_driver_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_lpass_cdc_rx_set_fir_capability: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad lpass_cdc_rx_set_fir_capability ; .previous");

// source line 839
unsafe extern "C" fn get_impedance_index(mut imped: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    '__lbl_ret: {
        i = (0 as i32);
        if ((((imped) as u32)) < (((*((((&raw const (imped_index))) as *const wcd_imped_val)).wrapping_offset((i) as isize))).imped_val)) {
            (0 as i32);
            i = (0 as i32);
            break '__lbl_ret;
        }
        if ((((imped) as u32)) >= (((*((((&raw const (imped_index))) as *const wcd_imped_val)).wrapping_offset(((9 as u64)) as isize))).imped_val)) {
            (0 as i32);
            i = (((9 as u64)) as i32);
            break '__lbl_ret;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((9 as u64)))) { break '__kf_loop_1; }
                if ((((((imped) as u32)) >= (((*((((&raw const (imped_index))) as *const wcd_imped_val)).wrapping_offset((i) as isize))).imped_val))) && (((((imped) as u32)) < (((*((((&raw const (imped_index))) as *const wcd_imped_val)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).imped_val)))) {
                    break '__kf_loop_1;
                }
            }
        }
    } // label: ret
    (0 as i32);
    return ((((*((((&raw const (imped_index))) as *const wcd_imped_val)).wrapping_offset((i) as isize))).index) as i32);
    0 as i32
}

// source line 876
unsafe extern "C" fn lpass_cdc_rx_macro_wcd_clsh_imped_config(mut component: *mut snd_soc_component, mut imped: i32, mut reset: bool) {
    let mut i: i32 = 0 as i32;
    let mut index: i32 = (0 as i32);
    let mut table_size: i32 = 0 as i32;
    static mut imped_table_ptr: *mut [lpass_cdc_rx_macro_reg_mask_val; 6] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [lpass_cdc_rx_macro_reg_mask_val; 6]);
    table_size = (((9 as u64)) as i32);
    imped_table_ptr = (((&raw const (imped_table))) as *mut [lpass_cdc_rx_macro_reg_mask_val; 6]);
    if reset {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                snd_soc_component_update_bits(component, ((((*(((((imped_table_ptr).wrapping_offset((index) as isize))) as *const lpass_cdc_rx_macro_reg_mask_val)).wrapping_offset((i) as isize))).reg) as u32), ((((*(((((imped_table_ptr).wrapping_offset((index) as isize))) as *const lpass_cdc_rx_macro_reg_mask_val)).wrapping_offset((i) as isize))).mask) as u32), (0 as u32));
            }
        }
        return;
    }
    index = get_impedance_index(imped);
    if ((((index) as u64)) >= ((9 as u64))) {
        (0 as i32);
        return;
    }
    if ((index) >= (table_size)) {
        (0 as i32);
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_2; }
            snd_soc_component_update_bits(component, ((((*(((((imped_table_ptr).wrapping_offset((index) as isize))) as *const lpass_cdc_rx_macro_reg_mask_val)).wrapping_offset((i) as isize))).reg) as u32), ((((*(((((imped_table_ptr).wrapping_offset((index) as isize))) as *const lpass_cdc_rx_macro_reg_mask_val)).wrapping_offset((i) as isize))).mask) as u32), ((((*(((((imped_table_ptr).wrapping_offset((index) as isize))) as *const lpass_cdc_rx_macro_reg_mask_val)).wrapping_offset((i) as isize))).val) as u32));
        }
    }
}

// source line 913
unsafe extern "C" fn lpass_cdc_rx_macro_get_data(mut component: *mut snd_soc_component, mut rx_dev: *mut *mut device, mut rx_priv: *mut *mut lpass_cdc_rx_macro_priv, mut func_name: *const u8) -> bool {
    (*(rx_dev)) = lpass_cdc_get_device_ptr((*(component)).dev, (((1 as i32)) as u16));
    if (!(!((*(rx_dev))).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_get_data\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: null device for macro!\n\0".as_ptr()) as *const u8), func_name);
 };
            }
        }
        return ((0 as i32)) != 0;
    }
    (*(rx_priv)) = ((dev_get_drvdata((((*(rx_dev))) as *const device))) as *mut lpass_cdc_rx_macro_priv);
    if (!(!((*(rx_priv))).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_get_data\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: priv is null for macro!\n\0".as_ptr()) as *const u8), func_name);
 };
            }
        }
        return ((0 as i32)) != 0;
    }
    if (!(!((*((*(rx_priv)))).component).is_null())) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_get_data\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: rx_priv component is not initialized!\n\0".as_ptr()) as *const u8), func_name);
 };
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 942
unsafe extern "C" fn lpass_cdc_rx_macro_set_port_map(mut component: *mut snd_soc_component, mut usecase: u32, mut size: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    let mut port_cfg: swrm_port_config = core::mem::zeroed::<swrm_port_config>();
    let mut ret: i32 = (0 as i32);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_set_port_map\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (port_cfg))) as *mut swrm_port_config)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (port_cfg).uc = usecase;
    (port_cfg).size = size;
    (port_cfg).params = data;
    if !((*(rx_priv)).swr_ctrl_data).is_null() {
        ret = swrm_wcd_notify(((*((*(rx_priv)).swr_ctrl_data).wrapping_offset(((0 as i32)) as isize))).rx_swr_pdev, (((9 as i32)) as u32), (((((&raw mut (port_cfg))) as *mut swrm_port_config)) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 966
unsafe extern "C" fn lpass_cdc_rx_macro_int_dem_inp_mux_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut e: *mut soc_enum = (((*(kcontrol)).private_value) as *mut soc_enum);
    let mut val: u32 = (0 as u32);
    let mut look_ahead_dly_reg: u16 = (((5124 as i32)) as u16);
    val = (*((((&raw mut (((*(ucontrol)).value).enumerated).item)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if ((val) >= ((*(e)).items)) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    if (((*(e)).reg) == ((5128 as i32))) {
        look_ahead_dly_reg = (((5124 as i32)) as u16);
    } else {
        if (((*(e)).reg) == ((5320 as i32))) {
            look_ahead_dly_reg = (((5316 as i32)) as u16);
        }
    }
    snd_soc_component_update_bits(component, ((look_ahead_dly_reg) as u32), (((8 as i32)) as u32), (((if (val) != 0 { (8 as i32) } else { (0 as i32) })) as u32));
    return snd_soc_dapm_put_enum_double(kcontrol, ucontrol);
}

// source line 997
unsafe extern "C" fn lpass_cdc_rx_macro_set_prim_interpolator_rate(mut dai: *mut snd_soc_dai, mut rate_reg_val: u8, mut sample_rate: u32) -> i32 {
    let mut int_1_mix1_inp: u8 = (0 as u8);
    let mut j: u32 = (0 as u32);
    let mut port: u32 = (0 as u32);
    let mut int_mux_cfg0: u16 = (0 as u16);
    let mut int_mux_cfg1: u16 = (0 as u16);
    let mut int_fs_reg: u16 = (0 as u16);
    let mut int_mux_cfg0_val: u8 = (0 as u8);
    let mut int_mux_cfg1_val: u8 = (0 as u8);
    let mut inp0_sel: u8 = (0 as u8);
    let mut inp1_sel: u8 = (0 as u8);
    let mut inp2_sel: u8 = (0 as u8);
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_set_prim_interpolator_rate\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        port = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = port; let __nv = (__old).wrapping_add(1); port = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((((((((&raw mut (*(rx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64), (((6 as i32)) as u64), ((port) as u64))) as u32); port = __v; __v }; ((port) < ((((6 as i32)) as u32))) }) { break '__kf_loop_1; }
            int_1_mix1_inp = ((port) as u8);
            if ((((((int_1_mix1_inp) as i32)) < ((0 as i32)))) || (((((int_1_mix1_inp) as i32)) > ((6 as i32))))) {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_set_prim_interpolator_rate\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid RX port, Dai ID is %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_set_prim_interpolator_rate\0".as_ptr()) as *const u8), (*(dai)).id) };
}
 };
                return ((22 as i32)).wrapping_neg();
            }
            int_mux_cfg0 = (((4480 as i32)) as u16);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
                    int_mux_cfg1 = ((((((int_mux_cfg0) as i32)).wrapping_add((4 as i32)))) as u16);
                    int_mux_cfg0_val = ((snd_soc_component_read(component, ((int_mux_cfg0) as u32))) as u8);
                    int_mux_cfg1_val = ((snd_soc_component_read(component, ((int_mux_cfg1) as u32))) as u8);
                    inp0_sel = ((((((int_mux_cfg0_val) as i32)) & ((15 as i32)))) as u8);
                    inp1_sel = ((((((((int_mux_cfg0_val) as i32)) >> (((4 as i32)) as u32))) & ((15 as i32)))) as u8);
                    inp2_sel = ((((((((int_mux_cfg1_val) as i32)) >> (((4 as i32)) as u32))) & ((15 as i32)))) as u8);
                    if ((((((((inp0_sel) as i32)) == (((((int_1_mix1_inp) as i32)).wrapping_add((5 as i32)))))) || (((((inp1_sel) as i32)) == (((((int_1_mix1_inp) as i32)).wrapping_add((5 as i32)))))))) || (((((inp2_sel) as i32)) == (((((int_1_mix1_inp) as i32)).wrapping_add((5 as i32))))))) {
                        int_fs_reg = (((((((5120 as i32)) as u32)).wrapping_add((((((192 as i32)) as u32)).wrapping_mul(j))))) as u16);
                        (0 as i32);
                        (0 as i32);
                        snd_soc_component_update_bits(component, ((int_fs_reg) as u32), (((15 as i32)) as u32), ((rate_reg_val) as u32));
                    }
                    { let __old = int_mux_cfg0; let __nv = __old.wrapping_add((((8 as i32)) as u16)); int_mux_cfg0 = __nv; __nv };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1062
unsafe extern "C" fn lpass_cdc_rx_macro_set_mix_interpolator_rate(mut dai: *mut snd_soc_dai, mut rate_reg_val: u8, mut sample_rate: u32) -> i32 {
    let mut int_2_inp: u8 = (0 as u8);
    let mut j: u32 = (0 as u32);
    let mut port: u32 = (0 as u32);
    let mut int_mux_cfg1: u16 = (0 as u16);
    let mut int_fs_reg: u16 = (0 as u16);
    let mut int_mux_cfg1_val: u8 = (0 as u8);
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_set_mix_interpolator_rate\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        port = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = port; let __nv = (__old).wrapping_add(1); port = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((((((((&raw mut (*(rx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64), (((6 as i32)) as u64), ((port) as u64))) as u32); port = __v; __v }; ((port) < ((((6 as i32)) as u32))) }) { break '__kf_loop_1; }
            int_2_inp = ((port) as u8);
            if ((((((int_2_inp) as i32)) < ((0 as i32)))) || (((((int_2_inp) as i32)) > ((6 as i32))))) {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_set_mix_interpolator_rate\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: Invalid RX port, Dai ID is %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_set_mix_interpolator_rate\0".as_ptr()) as *const u8), (*(dai)).id) };
}
 };
                return ((22 as i32)).wrapping_neg();
            }
            int_mux_cfg1 = (((4484 as i32)) as u16);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
                    int_mux_cfg1_val = ((((snd_soc_component_read(component, ((int_mux_cfg1) as u32))) & ((((15 as i32)) as u32)))) as u8);
                    if ((((int_mux_cfg1_val) as i32)) == (((((int_2_inp) as i32)).wrapping_add((1 as i32))))) {
                        int_fs_reg = (((((((5144 as i32)) as u32)).wrapping_add((((((192 as i32)) as u32)).wrapping_mul(j))))) as u16);
                        (0 as i32);
                        (0 as i32);
                        snd_soc_component_update_bits(component, ((int_fs_reg) as u32), (((15 as i32)) as u32), ((rate_reg_val) as u32));
                    }
                    { let __old = int_mux_cfg1; let __nv = __old.wrapping_add((((8 as i32)) as u16)); int_mux_cfg1 = __nv; __nv };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1110
unsafe extern "C" fn lpass_cdc_rx_macro_is_fractional_sample_rate(mut sample_rate: u32) -> bool {
    match ((sample_rate) as i128) {
        44100 | 88200 | 176400 | 352800 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((0 as i32)) != 0;
}

// source line 1124
unsafe extern "C" fn lpass_cdc_rx_macro_set_interpolator_rate(mut dai: *mut snd_soc_dai, mut sample_rate: u32) -> i32 {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut rate_val: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_set_interpolator_rate\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((11 as u64)))) { break '__kf_loop_1; }
            if ((sample_rate) == (((((*((((&raw mut (sr_val_tbl))) as *mut interp_sample_rate)).wrapping_offset((i) as isize))).sample_rate) as u32))) {
                rate_val = ((*((((&raw mut (sr_val_tbl))) as *mut interp_sample_rate)).wrapping_offset((i) as isize))).rate_val;
                if lpass_cdc_rx_macro_is_fractional_sample_rate(sample_rate) {
                    (*(rx_priv)).is_native_on = ((1 as i32)) != 0;
                } else {
                    (*(rx_priv)).is_native_on = ((0 as i32)) != 0;
                }
                break '__kf_loop_1;
            }
        }
    }
    if ((((((i) as u64)) == ((11 as u64)))) || (((rate_val) < ((0 as i32))))) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Unsupported sample rate: %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_set_interpolator_rate\0".as_ptr()) as *const u8), sample_rate);
 };
        return ((22 as i32)).wrapping_neg();
    }
    ret = lpass_cdc_rx_macro_set_prim_interpolator_rate(dai, ((rate_val) as u8), sample_rate);
    if (ret) != 0 {
        return ret;
    }
    ret = lpass_cdc_rx_macro_set_mix_interpolator_rate(dai, ((rate_val) as u8), sample_rate);
    if (ret) != 0 {
        return ret;
    }
    return ret;
}

// source line 1163
unsafe extern "C" fn lpass_cdc_rx_macro_hw_params(mut substream: *mut snd_pcm_substream, mut params: *mut snd_pcm_hw_params, mut dai: *mut snd_soc_dai) -> i32 {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut ret: i32 = (0 as i32);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_hw_params\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    match (((*(substream)).stream) as i128) {
        0 => '__kf_sw_1: {
            ret = lpass_cdc_rx_macro_set_interpolator_rate(dai, params_rate(((params) as *const snd_pcm_hw_params)));
            if (ret) != 0 {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_hw_params\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: cannot set sample rate: %u\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_hw_params\0".as_ptr()) as *const u8), params_rate(((params) as *const snd_pcm_hw_params))) };
}
 };
                return ret;
            }
            (*((((&raw mut (*(rx_priv)).bit_width)) as *mut u16)).wrapping_offset(((*(dai)).id) as isize)) = ((params_width(((params) as *const snd_pcm_hw_params))) as u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1197
unsafe extern "C" fn lpass_cdc_rx_macro_get_channel_map(mut dai: *const snd_soc_dai, mut tx_num: *mut u32, mut tx_slot: *mut u32, mut rx_num: *mut u32, mut rx_slot: *mut u32) -> i32 {
    let mut component: *mut snd_soc_component = (*(dai)).component;
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    let mut temp: u32 = (0 as u32);
    let mut ch_mask: u32 = (0 as u32);
    let mut val: u16 = (0 as u16);
    let mut mask: u16 = (0 as u16);
    let mut cnt: u16 = (0 as u16);
    let mut i: u16 = (0 as u16);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_get_channel_map\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(dai)).id) as i128) {
        1 | 2 | 3 | 4 => '__kf_sw_1: {
            {
                temp = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = temp; let __nv = (__old).wrapping_add(1); temp = __nv; __old }; }
                    if !({ { let __v: u32 = ((find_next_bit((((((((((&raw mut (*(rx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as *mut u64)) as *const u64), (((6 as i32)) as u64), ((temp) as u64))) as u32); temp = __v; __v }; ((temp) < ((((6 as i32)) as u32))) }) { break '__kf_loop_2; }
                    { let __old = ch_mask; let __nv = (__old | ((((((1 as i32)) << ((temp) as u32))) as u32))); ch_mask = __nv; __nv };
                    if (((({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }) as i32)) == ((2 as i32))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if (((ch_mask) & ((((12 as i32)) as u32)))) != 0 {
                ch_mask = ((ch_mask) >> (((2 as i32)) as u32));
            }
            if (((((ch_mask) & ((((16 as i32)) as u32)))) != 0) || ((((ch_mask) & ((((32 as i32)) as u32)))) != 0)) {
                ch_mask = (((1 as i32)) as u32);
            }
            (*(rx_slot)) = ch_mask;
            (*(rx_num)) = (((*((((&raw mut (*(rx_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset(((*(dai)).id) as isize))) as u32);
            {  };
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(rx_slot)) = (((1 as i32)) as u32);
            (*(rx_num)) = (((1 as i32)) as u32);
            {  };
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(rx_slot)) = (((1 as i32)) as u32);
            (*(rx_num)) = (((1 as i32)) as u32);
            {  };
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            val = ((snd_soc_component_read(component, (((4504 as i32)) as u32))) as u16);
            if (((((val) as i32)) & ((240 as i32)))) != 0 {
                { let __old = mask; let __nv = (__old | ((((1 as i32)) as u16))); mask = __nv; __nv };
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            }
            if (((((val) as i32)) & ((15 as i32)))) != 0 {
                { let __old = mask; let __nv = (__old | ((((2 as i32)) as u16))); mask = __nv; __nv };
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
            }
            val = ((snd_soc_component_read(component, (((4508 as i32)) as u32))) as u16);
            if (((((val) as i32)) & ((15 as i32)))) != 0 {
                { let __old = mask; let __nv = (__old | ((((4 as i32)) as u16))); mask = __nv; __nv };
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_get_channel_map\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((rx_dev) as *const device), ((b"%s: Invalid AIF\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_get_channel_map\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 1283
unsafe extern "C" fn lpass_cdc_rx_macro_mclk_enable(mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut mclk_enable: bool, mut dapm: bool) -> i32 {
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
        regmap = dev_get_regmap((*((*(rx_priv)).dev)).parent, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
        ret = (0 as i32);
        if ((regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: regmap is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        {  };
        mutex_lock((((&raw mut (*(rx_priv)).mclk_lock)) as *mut mutex));
        if mclk_enable {
            if (((*(rx_priv)).rx_mclk_users) == ((0 as i32))) {
                if (*(rx_priv)).is_native_on {
                    (*(rx_priv)).clk_id = (((1 as i32)) as u16);
                }
                ret = lpass_cdc_rx_macro_core_vote(((rx_priv) as *mut core::ffi::c_void), ((1 as i32)) != 0);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: rx request core vote failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__lbl_exit;
                }
                ret = lpass_cdc_clk_rsc_request_clock((*(rx_priv)).dev, (((*(rx_priv)).default_clk_id) as i32), (((*(rx_priv)).clk_id) as i32), ((1 as i32)) != 0);
                lpass_cdc_rx_macro_core_vote(((rx_priv) as *mut core::ffi::c_void), ((0 as i32)) != 0);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: rx request clock enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__lbl_exit;
                }
                lpass_cdc_clk_rsc_fs_gen_request((*(rx_priv)).dev, ((1 as i32)) != 0);
                regcache_mark_dirty(regmap);
                regcache_sync_region(regmap, (((4096 as i32)) as u32), (((8076 as i32)) as u32));
                regmap_update_bits(regmap, (((4352 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                regmap_update_bits(regmap, (((4352 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                regmap_update_bits(regmap, (((4356 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                regmap_update_bits(regmap, (((4356 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            }
            { let __lp = ((&raw mut (*(rx_priv)).rx_mclk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if (((*(rx_priv)).rx_mclk_users) <= ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: clock already disabled\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                    }
                }
                (*(rx_priv)).rx_mclk_users = (0 as i32);
                break '__lbl_exit;
            }
            { let __lp = ((&raw mut (*(rx_priv)).rx_mclk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((*(rx_priv)).rx_mclk_users) == ((0 as i32))) {
                regmap_update_bits(regmap, (((4356 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                regmap_update_bits(regmap, (((4356 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                regmap_update_bits(regmap, (((4352 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                regmap_update_bits(regmap, (((4352 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                lpass_cdc_clk_rsc_fs_gen_request((*(rx_priv)).dev, ((0 as i32)) != 0);
                ret = lpass_cdc_rx_macro_core_vote(((rx_priv) as *mut core::ffi::c_void), ((1 as i32)) != 0);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: rx request core vote failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_mclk_enable\0".as_ptr()) as *const u8));
 };
                        }
                    }
                }
                lpass_cdc_clk_rsc_request_clock((*(rx_priv)).dev, (((*(rx_priv)).default_clk_id) as i32), (((*(rx_priv)).clk_id) as i32), ((0 as i32)) != 0);
                if (!((ret) != 0)) {
                    lpass_cdc_rx_macro_core_vote(((rx_priv) as *mut core::ffi::c_void), ((0 as i32)) != 0);
                }
                (*(rx_priv)).clk_id = (*(rx_priv)).default_clk_id;
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(rx_priv)).mclk_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1384
unsafe extern "C" fn lpass_cdc_rx_macro_mclk_event(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut ret: i32 = (0 as i32);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    let mut mclk_freq: i32 = (9600000 as i32);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_mclk_event\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            if (*(rx_priv)).is_native_on {
                mclk_freq = (11289600 as i32);
            }
            if !((*(rx_priv)).swr_ctrl_data).is_null() {
                swrm_wcd_notify(((*((*(rx_priv)).swr_ctrl_data).wrapping_offset(((0 as i32)) as isize))).rx_swr_pdev, (((5 as i32)) as u32), (((((&raw mut (mclk_freq))) as *mut i32)) as *mut core::ffi::c_void));
            }
            ret = lpass_cdc_rx_macro_mclk_enable(rx_priv, ((1 as i32)) != 0, ((1 as i32)) != 0);
            if (ret) != 0 {
                (*(rx_priv)).dapm_mclk_enable = ((0 as i32)) != 0;
            } else {
                (*(rx_priv)).dapm_mclk_enable = ((1 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (*(rx_priv)).dapm_mclk_enable {
                ret = lpass_cdc_rx_macro_mclk_enable(rx_priv, ((0 as i32)) != 0, ((1 as i32)) != 0);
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_mclk_event\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: invalid DAPM event %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_mclk_event\0".as_ptr()) as *const u8), event);
 };
                }
            }
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 1424
unsafe extern "C" fn lpass_cdc_rx_macro_event_handler(mut component: *mut snd_soc_component, mut event: u16, mut data: u32) -> i32 {
    let mut reg: u16 = 0 as u16;
    let mut reg_mix: u16 = 0 as u16;
    let mut rx_idx: u16 = 0 as u16;
    let mut mute: u16 = 0 as u16;
    let mut val: u16 = 0 as u16;
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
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
    '__lbl_done: {
        reg = (0 as u16);
        reg_mix = (0 as u16);
        rx_idx = (0 as u16);
        mute = (0 as u16);
        val = (0 as u16);
        rx_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
        rx_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
        ret = (0 as i32);
        if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_event_handler\0".as_ptr()) as *const u8)))) {
            return ((22 as i32)).wrapping_neg();
        }
        match ((((event) as i32)) as i128) {
            1 => '__kf_sw_1: {
                rx_idx = ((((data) >> (((16 as i32)) as u32))) as u16);
                mute = ((((data) & ((((65535 as i32)) as u32)))) as u16);
                val = (((if (((mute) as i32)) != 0 { (16 as i32) } else { (0 as i32) })) as u16);
                reg = (((((5120 as i32)).wrapping_add(((((rx_idx) as i32)).wrapping_mul((192 as i32)))))) as u16);
                reg_mix = (((((5144 as i32)).wrapping_add(((((rx_idx) as i32)).wrapping_mul((192 as i32)))))) as u16);
                snd_soc_component_update_bits(component, ((reg) as u32), (((16 as i32)) as u32), ((val) as u32));
                snd_soc_component_update_bits(component, ((reg_mix) as u32), (((16 as i32)) as u32), ((val) as u32));
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                rx_idx = ((((data) >> (((16 as i32)) as u32))) as u16);
                if ((((rx_idx) as i32)) == ((2 as i32))) {
                    break '__lbl_done;
                }
                reg = (((((6144 as i32)).wrapping_add(((((rx_idx) as i32)).wrapping_mul((96 as i32)))))) as u16);
                snd_soc_component_write(component, ((reg) as u32), snd_soc_component_read(component, ((reg) as u32)));
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                lpass_cdc_rx_macro_wcd_clsh_imped_config(component, ((data) as i32), ((1 as i32)) != 0);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                lpass_cdc_rx_macro_wcd_clsh_imped_config(component, ((data) as i32), ((0 as i32)) != 0);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                (*(rx_priv)).pre_dev_up = ((0 as i32)) != 0;
                (*(rx_priv)).dev_up = ((0 as i32)) != 0;
                if !((*(rx_priv)).swr_ctrl_data).is_null() {
                    swrm_wcd_notify(((*((*(rx_priv)).swr_ctrl_data).wrapping_offset(((0 as i32)) as isize))).rx_swr_pdev, (((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
                if (((!(pm_runtime_enabled(rx_dev)))) || ((!(pm_runtime_suspended(rx_dev))))) {
                    ret = lpass_cdc_runtime_suspend(rx_dev);
                    if (!((ret) != 0)) {
                        pm_runtime_disable(rx_dev);
                        pm_runtime_set_suspended(rx_dev);
                        pm_runtime_enable(rx_dev);
                    }
                }
                break '__kf_sw_1;
            },
            12 => '__kf_sw_1: {
                (*(rx_priv)).pre_dev_up = ((1 as i32)) != 0;
                ret = lpass_cdc_rx_macro_core_vote(((rx_priv) as *mut core::ffi::c_void), ((1 as i32)) != 0);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_event_handler\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: rx request core vote failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_event_handler\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__kf_sw_1;
                }
                ret = lpass_cdc_clk_rsc_request_clock((*(rx_priv)).dev, (((*(rx_priv)).default_clk_id) as i32), (1 as i32), ((1 as i32)) != 0);
                if ((ret) < ((0 as i32))) {
                    if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_event_handler\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s, failed to enable clk, ret:%d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_event_handler\0".as_ptr()) as *const u8), ret);
 };
                    }
                } else {
                    lpass_cdc_clk_rsc_request_clock((*(rx_priv)).dev, (((*(rx_priv)).default_clk_id) as i32), (1 as i32), ((0 as i32)) != 0);
                }
                lpass_cdc_rx_macro_core_vote(((rx_priv) as *mut core::ffi::c_void), ((0 as i32)) != 0);
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                (*(rx_priv)).dev_up = ((1 as i32)) != 0;
                (*(rx_priv)).reset_swr = ((1 as i32)) != 0;
                if !((*(rx_priv)).swr_ctrl_data).is_null() {
                    swrm_wcd_notify(((*((*(rx_priv)).swr_ctrl_data).wrapping_offset(((0 as i32)) as isize))).rx_swr_pdev, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                lpass_cdc_rsc_clk_reset(rx_dev, (1 as i32));
                lpass_cdc_rsc_clk_reset(rx_dev, (5 as i32));
                break '__kf_sw_1;
            },
            13 => '__kf_sw_1: {
                (*(rx_priv)).rx0_gain_val = ((snd_soc_component_read(component, (((5140 as i32)) as u32))) as i8);
                (*(rx_priv)).rx1_gain_val = ((snd_soc_component_read(component, (((5332 as i32)) as u32))) as i8);
                if (data) != 0 {
                    if (((((((*(rx_priv)).rx0_gain_val) as i32)) >= ((0 as i32)))) && ((((((*(rx_priv)).rx0_gain_val) as i32)) <= ((40 as i32))))) {
                        snd_soc_component_update_bits(component, (((5140 as i32)) as u32), (((255 as i32)) as u32), (((((((*(rx_priv)).rx0_gain_val) as i32)).wrapping_sub((6 as i32)))) as u32));
                    }
                    if (((((((*(rx_priv)).rx1_gain_val) as i32)) >= ((0 as i32)))) && ((((((*(rx_priv)).rx1_gain_val) as i32)) <= ((40 as i32))))) {
                        snd_soc_component_update_bits(component, (((5332 as i32)) as u32), (((255 as i32)) as u32), (((((((*(rx_priv)).rx1_gain_val) as i32)).wrapping_sub((6 as i32)))) as u32));
                    }
                } else {
                    if (((((((*(rx_priv)).rx0_gain_val) as i32)) >= (((-6i128) as i32)))) && ((((((*(rx_priv)).rx0_gain_val) as i32)) <= ((34 as i32))))) {
                        snd_soc_component_update_bits(component, (((5140 as i32)) as u32), (((255 as i32)) as u32), (((((((*(rx_priv)).rx0_gain_val) as i32)).wrapping_add((6 as i32)))) as u32));
                    }
                    if (((((((*(rx_priv)).rx1_gain_val) as i32)) >= (((-6i128) as i32)))) && ((((((*(rx_priv)).rx1_gain_val) as i32)) <= ((34 as i32))))) {
                        snd_soc_component_update_bits(component, (((5332 as i32)) as u32), (((255 as i32)) as u32), (((((((*(rx_priv)).rx1_gain_val) as i32)).wrapping_add((6 as i32)))) as u32));
                    }
                }
                break '__kf_sw_1;
            },
            14 => '__kf_sw_1: {
                snd_soc_component_update_bits(component, (((5124 as i32)) as u32), (((4 as i32)) as u32), data);
                break '__kf_sw_1;
            },
            15 => '__kf_sw_1: {
                snd_soc_component_update_bits(component, (((5316 as i32)) as u32), (((4 as i32)) as u32), data);
                break '__kf_sw_1;
            },
            _ => {}
        }
    } // label: done
    return ret;
    0 as i32
}

// source line 1574
unsafe extern "C" fn lpass_cdc_rx_macro_find_playback_dai_id_for_port(mut port_id: i32, mut rx_priv: *mut lpass_cdc_rx_macro_priv) -> i32 {
    let mut i: i32 = (0 as i32);
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if (((generic_test_bit(((port_id) as u64), (((((((((&raw mut (*(rx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((i) as isize))) as *mut u64)) as *const u64))) as i32)) != 0 {
                return i;
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 1587
unsafe extern "C" fn lpass_cdc_rx_macro_set_idle_detect_thr(mut component: *mut snd_soc_component, mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut interp: i32, mut path_type: i32) -> i32 {
    let mut port_id: [i32; 4] = { let mut __init: [i32; 4] = core::mem::zeroed();
__init[0] = (0 as i32);
__init[1] = (0 as i32);
__init[2] = (0 as i32);
__init[3] = (0 as i32);
__init };
    let mut port_ptr: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut num_ports: i32 = (0 as i32);
    let mut bit_width: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut mux_reg: i32 = (0 as i32);
    let mut mux_reg_val: i32 = (0 as i32);
    let mut dai_id: i32 = (0 as i32);
    let mut idle_thr: i32 = (0 as i32);
    if ((((interp) != ((0 as i32)))) && (((interp) != ((1 as i32))))) {
        return (0 as i32);
    }
    if (!((((*(rx_priv)).idle_det_cfg).hph_idle_detect_en) != 0)) {
        return (0 as i32);
    }
    port_ptr = (((((((&raw mut (port_id))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32);
    num_ports = (0 as i32);
    if ((path_type) == ((1 as i32))) {
        mux_reg = (((4484 as i32)).wrapping_add((((2 as i32)).wrapping_mul(interp))));
        mux_reg_val = ((((snd_soc_component_read(component, ((mux_reg) as u32))) & ((((15 as i32)) as u32)))) as i32);
        if ((((mux_reg_val) >= ((1 as i32)))) && (((mux_reg_val) <= ((6 as i32))))) {
            (*({ let __old = port_ptr; let __nv = (__old).wrapping_offset(1); port_ptr = __nv; __old })) = ((mux_reg_val).wrapping_sub((1 as i32)));
            { let __old = num_ports; let __nv = (__old).wrapping_add(1); num_ports = __nv; __old };
        }
    }
    if ((path_type) == ((0 as i32))) {
        mux_reg = (((4488 as i32)).wrapping_add((((2 as i32)).wrapping_mul(((interp).wrapping_sub((1 as i32)))))));
        mux_reg_val = ((((snd_soc_component_read(component, ((mux_reg) as u32))) & ((((15 as i32)) as u32)))) as i32);
        i = (3 as i32);
        '__kf_loop_1: while (i) != 0 {
            if ((((mux_reg_val) >= ((5 as i32)))) && (((mux_reg_val) <= ((10 as i32))))) {
                (*({ let __old = port_ptr; let __nv = (__old).wrapping_offset(1); port_ptr = __nv; __old })) = ((mux_reg_val).wrapping_sub((5 as i32)));
                { let __old = num_ports; let __nv = (__old).wrapping_add(1); num_ports = __nv; __old };
            }
            mux_reg_val = ((((((snd_soc_component_read(component, ((mux_reg) as u32))) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) as i32);
            { let __old = mux_reg; let __nv = __old.wrapping_add((1 as i32)); mux_reg = __nv; __nv };
            { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        }
    }
    {  };
    i = (0 as i32);
    '__kf_loop_2: while (num_ports) != 0 {
        dai_id = lpass_cdc_rx_macro_find_playback_dai_id_for_port((*((((&raw mut (port_id))) as *mut i32)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)), rx_priv);
        if ((((dai_id) >= ((0 as i32)))) && (((dai_id) < ((8 as i32))))) {
            {  };
            if (((((*((((&raw mut (*(rx_priv)).bit_width)) as *mut u16)).wrapping_offset((dai_id) as isize))) as i32)) > (bit_width)) {
                bit_width = (((*((((&raw mut (*(rx_priv)).bit_width)) as *mut u16)).wrapping_offset((dai_id) as isize))) as i32);
            }
        }
        { let __old = num_ports; let __nv = (__old).wrapping_sub(1); num_ports = __nv; __old };
    }
    match ((bit_width) as i128) {
        16 => '__kf_sw_3: {
            idle_thr = (255 as i32);
            break '__kf_sw_3;
        },
        24 | 32 => '__kf_sw_3: {
            idle_thr = (3 as i32);
            break '__kf_sw_3;
        },
        _ => '__kf_sw_3: {
            idle_thr = (0 as i32);
            break '__kf_sw_3;
        },
    }
    {  };
    if ((((((((*(rx_priv)).idle_det_cfg).hph_idle_thr) as i32)) == ((0 as i32)))) || (((idle_thr) < (((((*(rx_priv)).idle_det_cfg).hph_idle_thr) as i32))))) {
        snd_soc_component_write(component, (((6032 as i32)) as u32), ((idle_thr) as u32));
        ((*(rx_priv)).idle_det_cfg).hph_idle_thr = ((idle_thr) as u8);
    }
    return (0 as i32);
}

// source line 1693
unsafe extern "C" fn lpass_cdc_rx_macro_enable_mix_path(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut gain_reg: u16 = (0 as u16);
    let mut mix_reg: u16 = (0 as u16);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_enable_mix_path\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(w)).shift) as i32)) >= ((3 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_enable_mix_path\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid Interpolator value %d for name %s\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_enable_mix_path\0".as_ptr()) as *const u8), (((*(w)).shift) as i32), (*(w)).name);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    gain_reg = (((((5152 as i32)).wrapping_add((((((*(w)).shift) as i32)).wrapping_mul((192 as i32)))))) as u16);
    mix_reg = (((((5144 as i32)).wrapping_add((((((*(w)).shift) as i32)).wrapping_mul((192 as i32)))))) as u16);
    {  };
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            lpass_cdc_rx_macro_set_idle_detect_thr(component, rx_priv, (((*(w)).shift) as i32), (1 as i32));
            lpass_cdc_rx_macro_enable_interp_clk(component, event, (((*(w)).shift) as i32));
            snd_soc_component_update_bits(component, ((mix_reg) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snd_soc_component_write(component, ((gain_reg) as u32), snd_soc_component_read(component, ((gain_reg) as u32)));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, ((mix_reg) as u32), (((32 as i32)) as u32), (0 as u32));
            lpass_cdc_rx_macro_enable_interp_clk(component, event, (((*(w)).shift) as i32));
            snd_soc_component_update_bits(component, ((mix_reg) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
            snd_soc_component_update_bits(component, ((mix_reg) as u32), (((64 as i32)) as u32), (0 as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1743
unsafe extern "C" fn lpass_cdc_rx_macro_adie_lb(mut component: *mut snd_soc_component, mut interp_idx: i32) -> bool {
    let mut int_mux_cfg0: u16 = (0 as u16);
    let mut int_mux_cfg1: u16 = (0 as u16);
    let mut int_mux_cfg0_val: u8 = (0 as u8);
    let mut int_mux_cfg1_val: u8 = (0 as u8);
    let mut int_n_inp0: u8 = (0 as u8);
    let mut int_n_inp1: u8 = (0 as u8);
    let mut int_n_inp2: u8 = (0 as u8);
    int_mux_cfg0 = (((((4480 as i32)).wrapping_add(((interp_idx).wrapping_mul((8 as i32)))))) as u16);
    int_mux_cfg1 = ((((((int_mux_cfg0) as i32)).wrapping_add((4 as i32)))) as u16);
    int_mux_cfg0_val = ((snd_soc_component_read(component, ((int_mux_cfg0) as u32))) as u8);
    int_mux_cfg1_val = ((snd_soc_component_read(component, ((int_mux_cfg1) as u32))) as u8);
    int_n_inp0 = ((((((int_mux_cfg0_val) as i32)) & ((15 as i32)))) as u8);
    if ((((((((((int_n_inp0) as i32)) == ((1 as i32)))) || (((((int_n_inp0) as i32)) == ((2 as i32)))))) || (((((int_n_inp0) as i32)) == ((3 as i32)))))) || (((((int_n_inp0) as i32)) == ((4 as i32))))) {
        return ((1 as i32)) != 0;
    }
    int_n_inp1 = ((((((int_mux_cfg0_val) as i32)) >> (((4 as i32)) as u32))) as u8);
    if ((((((((((int_n_inp1) as i32)) == ((1 as i32)))) || (((((int_n_inp1) as i32)) == ((2 as i32)))))) || (((((int_n_inp1) as i32)) == ((3 as i32)))))) || (((((int_n_inp1) as i32)) == ((4 as i32))))) {
        return ((1 as i32)) != 0;
    }
    int_n_inp2 = ((((((int_mux_cfg1_val) as i32)) >> (((4 as i32)) as u32))) as u8);
    if ((((((((((int_n_inp2) as i32)) == ((1 as i32)))) || (((((int_n_inp2) as i32)) == ((2 as i32)))))) || (((((int_n_inp2) as i32)) == ((3 as i32)))))) || (((((int_n_inp2) as i32)) == ((4 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1779
unsafe extern "C" fn lpass_cdc_rx_macro_enable_main_path(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut gain_reg: u16 = (0 as u16);
    let mut reg: u16 = (0 as u16);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_enable_main_path\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    if (((((*(w)).shift) as i32)) >= ((3 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_enable_main_path\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: Invalid Interpolator value %d for name %s\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_enable_main_path\0".as_ptr()) as *const u8), (((*(w)).shift) as i32), (*(w)).name);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    reg = (((((5120 as i32)).wrapping_add((((((*(w)).shift) as i32)).wrapping_mul((192 as i32)))))) as u16);
    gain_reg = (((((5140 as i32)).wrapping_add((((((*(w)).shift) as i32)).wrapping_mul((192 as i32)))))) as u16);
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            lpass_cdc_rx_macro_set_idle_detect_thr(component, rx_priv, (((*(w)).shift) as i32), (0 as i32));
            lpass_cdc_rx_macro_enable_interp_clk(component, event, (((*(w)).shift) as i32));
            if lpass_cdc_rx_macro_adie_lb(component, (((*(w)).shift) as i32)) {
                snd_soc_component_update_bits(component, ((reg) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snd_soc_component_write(component, ((gain_reg) as u32), snd_soc_component_read(component, ((gain_reg) as u32)));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            lpass_cdc_rx_macro_enable_interp_clk(component, event, (((*(w)).shift) as i32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 1827
unsafe extern "C" fn lpass_cdc_rx_macro_droop_setting(mut component: *mut snd_soc_component, mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut interp_n: i32, mut event: i32) {
    let mut pcm_rate: u8 = (0 as u8);
    let mut val: u8 = (0 as u8);
    let mut rx0_path_ctl_reg: u16 = (0 as u16);
    let mut rx_path_cfg3_reg: u16 = (0 as u16);
    if ((*(rx_priv)).is_pcm_enabled) != 0 {
        return;
    }
    rx_path_cfg3_reg = (((((5136 as i32)).wrapping_add(((interp_n).wrapping_mul((192 as i32)))))) as u16);
    rx0_path_ctl_reg = (((((5120 as i32)).wrapping_add(((interp_n).wrapping_mul((192 as i32)))))) as u16);
    pcm_rate = ((((snd_soc_component_read(component, ((rx0_path_ctl_reg) as u32))) & ((((15 as i32)) as u32)))) as u8);
    if ((((pcm_rate) as i32)) < ((6 as i32))) {
        val = (((3 as i32)) as u8);
    } else {
        if ((((pcm_rate) as i32)) < ((8 as i32))) {
            val = (((1 as i32)) as u8);
        } else {
            if ((((pcm_rate) as i32)) < ((11 as i32))) {
                val = (((2 as i32)) as u8);
            } else {
                val = (0 as u8);
            }
        }
    }
    if (((event) & ((3 as i32)))) != 0 {
        snd_soc_component_update_bits(component, ((rx_path_cfg3_reg) as u32), (((3 as i32)) as u32), ((val) as u32));
    }
    if (((event) & ((12 as i32)))) != 0 {
        snd_soc_component_update_bits(component, ((rx_path_cfg3_reg) as u32), (((3 as i32)) as u32), (((3 as i32)) as u32));
    }
}

// source line 1860
unsafe extern "C" fn lpass_cdc_rx_macro_config_compander(mut component: *mut snd_soc_component, mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut interp_n: i32, mut event: i32) -> i32 {
    let mut comp: i32 = (0 as i32);
    let mut comp_ctl0_reg: u16 = (0 as u16);
    let mut comp_ctl8_reg: u16 = (0 as u16);
    let mut rx_path_cfg0_reg: u16 = (0 as u16);
    let mut comp_coeff_lsb_reg: u16 = (0 as u16);
    let mut comp_coeff_msb_reg: u16 = (0 as u16);
    let mut mode: u16 = (((*(rx_priv)).hph_pwr_mode) as u16);
    if ((interp_n) == ((2 as i32))) {
        return (0 as i32);
    }
    comp = interp_n;
    if (!(((*((((&raw mut (*(rx_priv)).comp_enabled)) as *mut i32)).wrapping_offset((comp) as isize))) != 0)) {
        return (0 as i32);
    }
    if ((*(rx_priv)).is_pcm_enabled) != 0 {
        return (0 as i32);
    }
    if ((((((*(rx_priv)).is_ear_mode_on) as i32)) != 0) && (((interp_n) == ((0 as i32))))) {
        mode = (((2 as i32)) as u16);
    }
    if ((interp_n) == ((0 as i32))) {
        comp_coeff_lsb_reg = (((4128 as i32)) as u16);
        comp_coeff_msb_reg = (((4132 as i32)) as u16);
    } else {
        if ((interp_n) == ((1 as i32))) {
            comp_coeff_lsb_reg = (((4148 as i32)) as u16);
            comp_coeff_msb_reg = (((4152 as i32)) as u16);
        } else {
            return (0 as i32);
        }
    }
    comp_ctl0_reg = (((((6144 as i32)).wrapping_add(((comp).wrapping_mul((96 as i32)))))) as u16);
    comp_ctl8_reg = (((((6176 as i32)).wrapping_add(((comp).wrapping_mul((96 as i32)))))) as u16);
    rx_path_cfg0_reg = (((((5124 as i32)).wrapping_add(((comp).wrapping_mul((192 as i32)))))) as u16);
    if (((event) & ((3 as i32)))) != 0 {
        lpass_cdc_load_compander_coeff(component, comp_coeff_lsb_reg, comp_coeff_msb_reg, (((((((&raw mut (comp_coeff_table))) as *mut [comp_coeff_val; 25])).wrapping_offset(((*(rx_priv)).hph_pwr_mode) as isize))) as *mut comp_coeff_val), (((25 as i32)) as u16));
        lpass_cdc_update_compander_setting(component, comp_ctl8_reg, (((((((&raw mut (comp_setting_table))) as *mut lpass_cdc_comp_setting)).wrapping_offset((mode) as isize))) as *mut lpass_cdc_comp_setting));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((2 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((rx_path_cfg0_reg) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
    }
    if (((event) & ((12 as i32)))) != 0 {
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
        snd_soc_component_update_bits(component, ((rx_path_cfg0_reg) as u32), (((2 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((1 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((comp_ctl0_reg) as u32), (((4 as i32)) as u32), (0 as u32));
    }
    return (0 as i32);
}

// source line 1933
unsafe extern "C" fn lpass_cdc_rx_macro_enable_softclip_clk(mut component: *mut snd_soc_component, mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut enable: bool) {
    if enable {
        if (((*(rx_priv)).softclip_clk_users) == ((0 as i32))) {
            snd_soc_component_update_bits(component, (((4416 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
        }
        { let __lp = ((&raw mut (*(rx_priv)).softclip_clk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (*(rx_priv)).softclip_clk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (((*(rx_priv)).softclip_clk_users) == ((0 as i32))) {
            snd_soc_component_update_bits(component, (((4416 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        }
    }
}

// source line 1952
unsafe extern "C" fn lpass_cdc_rx_macro_config_softclip(mut component: *mut snd_soc_component, mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut event: i32) -> i32 {
    {  };
    if (!(((*(rx_priv)).is_softclip_on) != 0)) {
        return (0 as i32);
    }
    if (((event) & ((3 as i32)))) != 0 {
        lpass_cdc_rx_macro_enable_softclip_clk(component, rx_priv, ((1 as i32)) != 0);
        snd_soc_component_update_bits(component, (((4420 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    }
    if (((event) & ((12 as i32)))) != 0 {
        snd_soc_component_update_bits(component, (((4420 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        lpass_cdc_rx_macro_enable_softclip_clk(component, rx_priv, ((0 as i32)) != 0);
    }
    return (0 as i32);
}

// source line 1979
unsafe extern "C" fn lpass_cdc_rx_macro_config_aux_hpf(mut component: *mut snd_soc_component, mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut event: i32) -> i32 {
    {  };
    if (((event) & ((3 as i32)))) != 0 {
        if (!(((*(rx_priv)).is_aux_hpf_on) != 0)) {
            snd_soc_component_update_bits(component, (((5512 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
        }
    }
    if (((event) & ((12 as i32)))) != 0 {
        snd_soc_component_update_bits(component, (((5512 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
    }
    return (0 as i32);
}

// source line 2004
#[inline(always)]
unsafe extern "C" fn lpass_cdc_rx_macro_enable_clsh_block(mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut enable: bool) {
    if (((((((enable) as i32)) != 0) && ((({ let __lp = ((&raw mut (*(rx_priv)).clsh_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) == ((1 as i32)))))) || ((((!(enable))) && ((({ let __lp = ((&raw mut (*(rx_priv)).clsh_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))))))) {
        snd_soc_component_update_bits((*(rx_priv)).component, (((4608 as i32)) as u32), (((1 as i32)) as u32), ((((enable) as u8)) as u32));
    }
    if (((*(rx_priv)).clsh_users) < ((0 as i32))) {
        (*(rx_priv)).clsh_users = (0 as i32);
    }
    {  };
}

// source line 2017
unsafe extern "C" fn lpass_cdc_rx_macro_config_classh(mut component: *mut snd_soc_component, mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut interp_n: i32, mut event: i32) -> i32 {
    if ((interp_n) == ((2 as i32))) {
        return (0 as i32);
    }
    if (((event) & ((12 as i32)))) != 0 {
        lpass_cdc_rx_macro_enable_clsh_block(rx_priv, ((0 as i32)) != 0);
        return (0 as i32);
    }
    if (!((((event) & ((3 as i32)))) != 0)) {
        return (0 as i32);
    }
    lpass_cdc_rx_macro_enable_clsh_block(rx_priv, ((1 as i32)) != 0);
    if ((((interp_n) == ((0 as i32)))) || (((interp_n) == ((1 as i32))))) {
        snd_soc_component_update_bits(component, (((4640 as i32)) as u32), (((255 as i32)) as u32), (((192 as i32)) as u32));
        snd_soc_component_update_bits(component, (((4636 as i32)) as u32), (((15 as i32)) as u32), (0 as u32));
    }
    match ((interp_n) as i128) {
        0 => '__kf_sw_1: {
            if (*(rx_priv)).is_ear_mode_on {
                snd_soc_component_update_bits(component, (((4620 as i32)) as u32), (((63 as i32)) as u32), (((57 as i32)) as u32));
            } else {
                snd_soc_component_update_bits(component, (((4620 as i32)) as u32), (((63 as i32)) as u32), (((28 as i32)) as u32));
            }
            snd_soc_component_update_bits(component, (((4616 as i32)) as u32), (((7 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((5124 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (*(rx_priv)).is_ear_mode_on {
                snd_soc_component_update_bits(component, (((4620 as i32)) as u32), (((63 as i32)) as u32), (((57 as i32)) as u32));
            } else {
                snd_soc_component_update_bits(component, (((4620 as i32)) as u32), (((63 as i32)) as u32), (((28 as i32)) as u32));
            }
            snd_soc_component_update_bits(component, (((4616 as i32)) as u32), (((7 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((5316 as i32)) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((5508 as i32)) as u32), (((8 as i32)) as u32), (((8 as i32)) as u32));
            snd_soc_component_update_bits(component, (((5508 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 2092
unsafe extern "C" fn lpass_cdc_rx_macro_hd2_control(mut component: *mut snd_soc_component, mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut interp_idx: u16, mut event: i32) {
    let mut hd2_scale_reg: u16 = (0 as u16);
    let mut hd2_enable_reg: u16 = (0 as u16);
    if ((*(rx_priv)).is_pcm_enabled) != 0 {
        return;
    }
    match ((((interp_idx) as i32)) as i128) {
        0 => '__kf_sw_1: {
            hd2_scale_reg = (((5164 as i32)) as u16);
            hd2_enable_reg = (((5124 as i32)) as u16);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            hd2_scale_reg = (((5356 as i32)) as u16);
            hd2_enable_reg = (((5316 as i32)) as u16);
            break '__kf_sw_1;
        },
        _ => {}
    }
    if (((((hd2_enable_reg) as i32)) != 0) && ((((event) & ((3 as i32)))) != 0)) {
        snd_soc_component_update_bits(component, ((hd2_scale_reg) as u32), (((60 as i32)) as u32), (((20 as i32)) as u32));
        snd_soc_component_update_bits(component, ((hd2_enable_reg) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
    }
    if (((((hd2_enable_reg) as i32)) != 0) && ((((event) & ((12 as i32)))) != 0)) {
        snd_soc_component_update_bits(component, ((hd2_enable_reg) as u32), (((4 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((hd2_scale_reg) as u32), (((60 as i32)) as u32), (0 as u32));
    }
}

// source line 2128
unsafe extern "C" fn lpass_cdc_rx_macro_hph_idle_detect_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_hph_idle_detect_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((((*(rx_priv)).idle_det_cfg).hph_idle_detect_en) as i64);
    return (0 as i32);
}

// source line 2145
unsafe extern "C" fn lpass_cdc_rx_macro_hph_idle_detect_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_hph_idle_detect_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    ((*(rx_priv)).idle_det_cfg).hph_idle_detect_en = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u8);
    return (0 as i32);
}

// source line 2162
unsafe extern "C" fn lpass_cdc_rx_macro_get_pcm_path(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_get_pcm_path\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(rx_priv)).is_pcm_enabled) as i64);
    return (0 as i32);
}

// source line 2177
unsafe extern "C" fn lpass_cdc_rx_macro_put_pcm_path(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_put_pcm_path\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(rx_priv)).is_pcm_enabled = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u8);
    return (0 as i32);
}

// source line 2192
unsafe extern "C" fn lpass_cdc_rx_macro_get_compander(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut comp: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_get_compander\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(rx_priv)).comp_enabled)) as *mut i32)).wrapping_offset((comp) as isize))) as i64);
    return (0 as i32);
}

// source line 2209
unsafe extern "C" fn lpass_cdc_rx_macro_set_compander(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut comp: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_set_compander\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    (*((((&raw mut (*(rx_priv)).comp_enabled)) as *mut i32)).wrapping_offset((comp) as isize)) = value;
    return (0 as i32);
}

// source line 2230
unsafe extern "C" fn lpass_cdc_rx_macro_mux_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(widget)).dapm);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_mux_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(rx_priv)).rx_port_value)) as *mut i32)).wrapping_offset(((*(widget)).shift) as isize))) as i64);
    return (0 as i32);
}

// source line 2248
unsafe extern "C" fn lpass_cdc_rx_macro_mux_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut widget: *mut snd_soc_dapm_widget = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_widget);
    let mut component: *mut snd_soc_component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    let mut e: *mut soc_enum = (core::ptr::null_mut::<core::ffi::c_void>() as *mut soc_enum);
    let mut update: *mut snd_soc_dapm_update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_update);
    let mut rx_port_value: u32 = 0 as u32;
    let mut aif_rst: u32 = 0 as u32;
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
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
    '__lbl_err: {
        widget = snd_soc_dapm_kcontrol_to_widget(kcontrol);
        component = snd_soc_dapm_to_component((*(widget)).dapm);
        e = (((*(kcontrol)).private_value) as *mut soc_enum);
        update = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_dapm_update);
        rx_port_value = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as u32);
        aif_rst = (0 as u32);
        rx_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
        rx_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
        if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_mux_put\0".as_ptr()) as *const u8)))) {
            return ((22 as i32)).wrapping_neg();
        }
        aif_rst = (((*((((&raw mut (*(rx_priv)).rx_port_value)) as *mut i32)).wrapping_offset(((*(widget)).shift) as isize))) as u32);
        if (!((rx_port_value) != 0)) {
            if ((aif_rst) == ((0 as u32))) {
                {
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_mux_put\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((rx_dev) as *const device), ((b"%s:AIF reset already\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_mux_put\0".as_ptr()) as *const u8));
 };
                    }
                }
                return (0 as i32);
            }
            if ((aif_rst) > ((((4 as i32)) as u32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_mux_put\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((rx_dev) as *const device), ((b"%s: Invalid AIF reset\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_mux_put\0".as_ptr()) as *const u8));
 };
                    }
                }
                return (0 as i32);
            }
        }
        (*((((&raw mut (*(rx_priv)).rx_port_value)) as *mut i32)).wrapping_offset(((*(widget)).shift) as isize)) = ((rx_port_value) as i32);
        {  };
        match ((rx_port_value) as i128) {
            0 => '__kf_sw_1: {
                if ((*((((&raw mut (*(rx_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((aif_rst) as isize))) != 0 {
                    clear_bit((((*(widget)).shift) as i64), (((((((((&raw mut (*(rx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((aif_rst) as isize))) as *mut u64)) as *mut u64));
                    { let __lp = ((((((&raw mut (*(rx_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((aif_rst) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                break '__kf_sw_1;
            },
            1 | 2 | 3 | 4 => '__kf_sw_1: {
                set_bit((((*(widget)).shift) as i64), (((((((((&raw mut (*(rx_priv)).active_ch_mask)) as *mut u64)).wrapping_offset((rx_port_value) as isize))) as *mut u64)) as *mut u64));
                { let __lp = ((((((&raw mut (*(rx_priv)).active_ch_cnt)) as *mut u64)).wrapping_offset((rx_port_value) as isize))) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_mux_put\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s:Invalid AIF_ID for LPASS_CDC_RX_MACRO MUX %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_mux_put\0".as_ptr()) as *const u8), rx_port_value);
 };
                    }
                }
                break '__lbl_err;
            },
        }
        snd_soc_dapm_mux_update_power((*(widget)).dapm, kcontrol, ((rx_port_value) as i32), e, update);
        return (0 as i32);
    } // label: err
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 2311
unsafe extern "C" fn lpass_cdc_rx_macro_get_ear_mode(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_get_ear_mode\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(rx_priv)).is_ear_mode_on) as i64);
    return (0 as i32);
}

// source line 2326
unsafe extern "C" fn lpass_cdc_rx_macro_put_ear_mode(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_put_ear_mode\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(rx_priv)).is_ear_mode_on = ((if (!(((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0)) { (0 as i32) } else { (1 as i32) })) != 0;
    return (0 as i32);
}

// source line 2342
unsafe extern "C" fn lpass_cdc_rx_macro_get_hph_hd2_mode(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_get_hph_hd2_mode\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(rx_priv)).hph_hd2_mode) as i64);
    return (0 as i32);
}

// source line 2357
unsafe extern "C" fn lpass_cdc_rx_macro_put_hph_hd2_mode(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_put_hph_hd2_mode\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(rx_priv)).hph_hd2_mode = ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0;
    return (0 as i32);
}

// source line 2372
unsafe extern "C" fn lpass_cdc_rx_macro_get_hph_pwr_mode(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_get_hph_pwr_mode\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(rx_priv)).hph_pwr_mode) as i64);
    return (0 as i32);
}

// source line 2387
unsafe extern "C" fn lpass_cdc_rx_macro_put_hph_pwr_mode(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_put_hph_pwr_mode\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(rx_priv)).hph_pwr_mode = ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0;
    return (0 as i32);
}

// source line 2402
unsafe extern "C" fn lpass_cdc_rx_macro_vbat_bcl_gsm_mode_func_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((if (((snd_soc_component_read(component, (((4740 as i32)) as u32))) & ((((4 as i32)) as u32)))) != 0 { (1 as i32) } else { (0 as i32) })) as i64);
    {  };
    return (0 as i32);
}

// source line 2419
unsafe extern "C" fn lpass_cdc_rx_macro_vbat_bcl_gsm_mode_func_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    {  };
    if ((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        snd_soc_component_update_bits(component, (((4740 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((4740 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
    }
    return (0 as i32);
}

// source line 2441
unsafe extern "C" fn lpass_cdc_rx_macro_soft_clip_enable_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_soft_clip_enable_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(rx_priv)).is_softclip_on) as i64);
    {  };
    return (0 as i32);
}

// source line 2460
unsafe extern "C" fn lpass_cdc_rx_macro_soft_clip_enable_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_soft_clip_enable_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(rx_priv)).is_softclip_on = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    return (0 as i32);
}

// source line 2479
unsafe extern "C" fn lpass_cdc_rx_macro_aux_hpf_mode_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_aux_hpf_mode_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = (((*(rx_priv)).is_aux_hpf_on) as i64);
    {  };
    return (0 as i32);
}

// source line 2498
unsafe extern "C" fn lpass_cdc_rx_macro_aux_hpf_mode_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_aux_hpf_mode_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(rx_priv)).is_aux_hpf_on = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    {  };
    return (0 as i32);
}

// source line 2518
unsafe extern "C" fn lpass_cdc_rx_macro_enable_vbat(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    {  };
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_enable_vbat\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((4736 as i32)) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            snd_soc_component_update_bits(component, (((4740 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            snd_soc_component_update_bits(component, (((5512 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
            snd_soc_component_update_bits(component, (((5568 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            snd_soc_component_update_bits(component, (((4740 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
            lpass_cdc_rx_macro_enable_softclip_clk(component, rx_priv, ((1 as i32)) != 0);
            snd_soc_component_update_bits(component, (((5512 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            snd_soc_component_update_bits(component, (((4828 as i32)) as u32), (((255 as i32)) as u32), (((255 as i32)) as u32));
            snd_soc_component_update_bits(component, (((4832 as i32)) as u32), (((255 as i32)) as u32), (((3 as i32)) as u32));
            snd_soc_component_update_bits(component, (((4836 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4840 as i32)) as u32), (((255 as i32)) as u32), (((255 as i32)) as u32));
            snd_soc_component_update_bits(component, (((4844 as i32)) as u32), (((255 as i32)) as u32), (((3 as i32)) as u32));
            snd_soc_component_update_bits(component, (((4848 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4852 as i32)) as u32), (((255 as i32)) as u32), (((255 as i32)) as u32));
            snd_soc_component_update_bits(component, (((4856 as i32)) as u32), (((255 as i32)) as u32), (((3 as i32)) as u32));
            snd_soc_component_update_bits(component, (((4860 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((5632 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            snd_soc_component_update_bits(component, (((5636 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            snd_soc_component_update_bits(component, (((5640 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, (((5640 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((5636 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((5632 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((5512 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((5568 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4740 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            snd_soc_component_update_bits(component, (((5512 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4828 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4832 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4836 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4840 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4844 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4848 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4852 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4856 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4860 as i32)) as u32), (((255 as i32)) as u32), (0 as u32));
            lpass_cdc_rx_macro_enable_softclip_clk(component, rx_priv, ((0 as i32)) != 0);
            snd_soc_component_update_bits(component, (((4740 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4736 as i32)) as u32), (((16 as i32)) as u32), (0 as u32));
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_enable_vbat\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((rx_dev) as *const device), ((b"%s: Invalid event %d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_enable_vbat\0".as_ptr()) as *const u8), event);
 };
                }
            }
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 2653
unsafe extern "C" fn lpass_cdc_rx_macro_idle_detect_control(mut component: *mut snd_soc_component, mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut interp: i32, mut event: i32) {
    let mut reg: i32 = (0 as i32);
    let mut mask: i32 = (0 as i32);
    let mut val: i32 = (0 as i32);
    if (!((((*(rx_priv)).idle_det_cfg).hph_idle_detect_en) != 0)) {
        return;
    }
    if ((*(rx_priv)).is_pcm_enabled) != 0 {
        return;
    }
    if ((interp) == ((0 as i32))) {
        reg = (6016 as i32);
        mask = (1 as i32);
        val = (1 as i32);
    }
    if ((interp) == ((1 as i32))) {
        reg = (6016 as i32);
        mask = (2 as i32);
        val = (2 as i32);
    }
    if (((reg) != 0) && ((((event) & ((3 as i32)))) != 0)) {
        snd_soc_component_update_bits(component, ((reg) as u32), ((mask) as u32), ((val) as u32));
    }
    if (((reg) != 0) && ((((event) & ((12 as i32)))) != 0)) {
        snd_soc_component_update_bits(component, ((reg) as u32), ((mask) as u32), (0 as u32));
        ((*(rx_priv)).idle_det_cfg).hph_idle_thr = (0 as u8);
        snd_soc_component_write(component, (((6032 as i32)) as u32), (0 as u32));
    }
}

// source line 2687
unsafe extern "C" fn lpass_cdc_rx_macro_hphdelay_lutbypass(mut component: *mut snd_soc_component, mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut interp_idx: u16, mut event: i32) {
    let mut hph_lut_bypass_reg: u16 = (0 as u16);
    let mut hph_comp_ctrl7: u16 = (0 as u16);
    if ((*(rx_priv)).is_pcm_enabled) != 0 {
        return;
    }
    match ((((interp_idx) as i32)) as i128) {
        0 => '__kf_sw_1: {
            hph_lut_bypass_reg = (((4136 as i32)) as u16);
            hph_comp_ctrl7 = (((6172 as i32)) as u16);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            hph_lut_bypass_reg = (((4156 as i32)) as u16);
            hph_comp_ctrl7 = (((6268 as i32)) as u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if (((((hph_lut_bypass_reg) as i32)) != 0) && ((((event) & ((3 as i32)))) != 0)) {
        if ((((interp_idx) as i32)) == ((0 as i32))) {
            if (*(rx_priv)).is_ear_mode_on {
                snd_soc_component_update_bits(component, (((5128 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
            } else {
                snd_soc_component_update_bits(component, ((hph_lut_bypass_reg) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
            }
        } else {
            snd_soc_component_update_bits(component, ((hph_lut_bypass_reg) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
        }
        if (*(rx_priv)).hph_pwr_mode {
            snd_soc_component_update_bits(component, ((hph_comp_ctrl7) as u32), (((32 as i32)) as u32), (0 as u32));
        }
    }
    if (((((hph_lut_bypass_reg) as i32)) != 0) && ((((event) & ((12 as i32)))) != 0)) {
        snd_soc_component_update_bits(component, (((5128 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((hph_lut_bypass_reg) as u32), (((128 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, ((hph_comp_ctrl7) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
    }
}

// source line 2742
unsafe extern "C" fn lpass_cdc_rx_macro_enable_interp_clk(mut component: *mut snd_soc_component, mut event: i32, mut interp_idx: i32) -> i32 {
    let mut main_reg: u16 = (0 as u16);
    let mut dsm_reg: u16 = (0 as u16);
    let mut rx_cfg2_reg: u16 = (0 as u16);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_enable_interp_clk\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_enable_interp_clk\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_enable_interp_clk\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    main_reg = (((((5120 as i32)).wrapping_add(((interp_idx).wrapping_mul((192 as i32)))))) as u16);
    dsm_reg = (((((5184 as i32)).wrapping_add(((interp_idx).wrapping_mul((192 as i32)))))) as u16);
    if ((interp_idx) == ((2 as i32))) {
        dsm_reg = (((5580 as i32)) as u16);
    }
    rx_cfg2_reg = (((((5132 as i32)).wrapping_add(((interp_idx).wrapping_mul((192 as i32)))))) as u16);
    if (((event) & ((3 as i32)))) != 0 {
        if (((*((((&raw mut (*(rx_priv)).main_clk_users)) as *mut i32)).wrapping_offset((interp_idx) as isize))) == ((0 as i32))) {
            snd_soc_component_update_bits(component, ((main_reg) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            snd_soc_component_update_bits(component, ((dsm_reg) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
            snd_soc_component_update_bits(component, ((main_reg) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            snd_soc_component_update_bits(component, ((rx_cfg2_reg) as u32), (((3 as i32)) as u32), (((3 as i32)) as u32));
            lpass_cdc_rx_macro_idle_detect_control(component, rx_priv, interp_idx, event);
            if (*(rx_priv)).hph_hd2_mode {
                lpass_cdc_rx_macro_hd2_control(component, rx_priv, ((interp_idx) as u16), event);
            }
            lpass_cdc_rx_macro_hphdelay_lutbypass(component, rx_priv, ((interp_idx) as u16), event);
            lpass_cdc_rx_macro_droop_setting(component, rx_priv, interp_idx, event);
            lpass_cdc_rx_macro_config_compander(component, rx_priv, interp_idx, event);
            if ((interp_idx) == ((2 as i32))) {
                lpass_cdc_rx_macro_config_softclip(component, rx_priv, event);
                lpass_cdc_rx_macro_config_aux_hpf(component, rx_priv, event);
            }
            lpass_cdc_rx_macro_config_classh(component, rx_priv, interp_idx, event);
            if ((((((((*(rx_priv)).is_pcm_enabled) as i32)) != 0) && ((!((*(rx_priv)).is_native_on))))) && (((interp_idx) != ((2 as i32))))) {
                if (((*(rx_priv)).pcm_select_users) == ((0 as i32))) {
                    snd_soc_component_update_bits(component, (((4104 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                }
                { let __lp = ((&raw mut (*(rx_priv)).pcm_select_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            }
            lpass_cdc_notify_wcd_rx_clk(rx_dev, (*(rx_priv)).is_native_on);
        }
        { let __lp = ((((((&raw mut (*(rx_priv)).main_clk_users)) as *mut i32)).wrapping_offset((interp_idx) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((event) & ((12 as i32)))) != 0 {
        { let __lp = ((((((&raw mut (*(rx_priv)).main_clk_users)) as *mut i32)).wrapping_offset((interp_idx) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (((*((((&raw mut (*(rx_priv)).main_clk_users)) as *mut i32)).wrapping_offset((interp_idx) as isize))) <= ((0 as i32))) {
            (*((((&raw mut (*(rx_priv)).main_clk_users)) as *mut i32)).wrapping_offset((interp_idx) as isize)) = (0 as i32);
            snd_soc_component_update_bits(component, ((main_reg) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            if ((((((((*(rx_priv)).is_pcm_enabled) as i32)) != 0) && ((!((*(rx_priv)).is_native_on))))) && (((interp_idx) != ((2 as i32))))) {
                if (((*(rx_priv)).pcm_select_users) == ((1 as i32))) {
                    snd_soc_component_update_bits(component, (((4104 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                }
                { let __lp = ((&raw mut (*(rx_priv)).pcm_select_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                if (((*(rx_priv)).pcm_select_users) < ((0 as i32))) {
                    (*(rx_priv)).pcm_select_users = (0 as i32);
                }
            }
            snd_soc_component_update_bits(component, ((dsm_reg) as u32), (((1 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((main_reg) as u32), (((32 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((main_reg) as u32), (((64 as i32)) as u32), (((64 as i32)) as u32));
            snd_soc_component_update_bits(component, ((main_reg) as u32), (((64 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, ((main_reg) as u32), (((15 as i32)) as u32), (((4 as i32)) as u32));
            snd_soc_component_update_bits(component, ((rx_cfg2_reg) as u32), (((3 as i32)) as u32), (0 as u32));
            lpass_cdc_rx_macro_config_classh(component, rx_priv, interp_idx, event);
            lpass_cdc_rx_macro_config_compander(component, rx_priv, interp_idx, event);
            if ((interp_idx) == ((2 as i32))) {
                lpass_cdc_rx_macro_config_softclip(component, rx_priv, event);
                lpass_cdc_rx_macro_config_aux_hpf(component, rx_priv, event);
            }
            lpass_cdc_rx_macro_hphdelay_lutbypass(component, rx_priv, ((interp_idx) as u16), event);
            if (*(rx_priv)).hph_hd2_mode {
                lpass_cdc_rx_macro_hd2_control(component, rx_priv, ((interp_idx) as u16), event);
            }
            lpass_cdc_rx_macro_idle_detect_control(component, rx_priv, interp_idx, event);
        }
    }
    {  };
    return (*((((&raw mut (*(rx_priv)).main_clk_users)) as *mut i32)).wrapping_offset((interp_idx) as isize));
}

// source line 2869
unsafe extern "C" fn lpass_cdc_rx_macro_enable_rx_path_clk(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut sidetone_reg: u16 = (0 as u16);
    let mut fs_reg: u16 = (0 as u16);
    {  };
    sidetone_reg = (((((5128 as i32)).wrapping_add((((192 as i32)).wrapping_mul((((*(w)).shift) as i32)))))) as u16);
    fs_reg = (((((5120 as i32)).wrapping_add((((192 as i32)).wrapping_mul((((*(w)).shift) as i32)))))) as u16);
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            lpass_cdc_rx_macro_enable_interp_clk(component, event, (((*(w)).shift) as i32));
            snd_soc_component_update_bits(component, ((sidetone_reg) as u32), (((16 as i32)) as u32), (((16 as i32)) as u32));
            snd_soc_component_update_bits(component, ((fs_reg) as u32), (((32 as i32)) as u32), (((32 as i32)) as u32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            snd_soc_component_update_bits(component, ((sidetone_reg) as u32), (((16 as i32)) as u32), (0 as u32));
            lpass_cdc_rx_macro_enable_interp_clk(component, event, (((*(w)).shift) as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 2901
unsafe extern "C" fn lpass_cdc_rx_macro_restore_iir_coeff(mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut iir_idx: i32, mut band_idx: i32) {
    let mut reg_add: u16 = (0 as u16);
    let mut coeff_idx: u16 = (0 as u16);
    let mut idx: u16 = (0 as u16);
    let mut regmap: *mut regmap = dev_get_regmap((*((*(rx_priv)).dev)).parent, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    if ((regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_restore_iir_coeff\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: regmap is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_restore_iir_coeff\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    regmap_write(regmap, (((((6700 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32), ((((((((((band_idx).wrapping_mul((5 as i32)))) as u64)).wrapping_mul((4u64)))) & ((((127 as i32)) as u64)))) as u32));
    reg_add = (((((6704 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u16);
    {
        coeff_idx = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = coeff_idx; let __nv = (__old).wrapping_add(1); coeff_idx = __nv; __old }; }
            if !(((((coeff_idx) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
            regmap_write(regmap, ((reg_add) as u32), (((*((((((((((((&raw mut (*(rx_priv)).sidetone_coeff_array)) as *mut [[u8; 20]; 5])).wrapping_offset((iir_idx) as isize))) as *mut [u8; 20])).wrapping_offset((band_idx) as isize))) as *mut u8)).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize))) as u32));
            regmap_write(regmap, ((reg_add) as u32), (((*((((((((((((&raw mut (*(rx_priv)).sidetone_coeff_array)) as *mut [[u8; 20]; 5])).wrapping_offset((iir_idx) as isize))) as *mut [u8; 20])).wrapping_offset((band_idx) as isize))) as *mut u8)).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize))) as u32));
            regmap_write(regmap, ((reg_add) as u32), (((*((((((((((((&raw mut (*(rx_priv)).sidetone_coeff_array)) as *mut [[u8; 20]; 5])).wrapping_offset((iir_idx) as isize))) as *mut [u8; 20])).wrapping_offset((band_idx) as isize))) as *mut u8)).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize))) as u32));
            regmap_write(regmap, ((reg_add) as u32), (((*((((((((((((&raw mut (*(rx_priv)).sidetone_coeff_array)) as *mut [[u8; 20]; 5])).wrapping_offset((iir_idx) as isize))) as *mut [u8; 20])).wrapping_offset((band_idx) as isize))) as *mut u8)).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize))) as u32));
        }
    }
}

// source line 2933
unsafe extern "C" fn lpass_cdc_rx_macro_iir_enable_audio_mixer_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut iir_idx: i32 = (*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).reg;
    let mut band_idx: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    let mut iir_reg: u16 = (((((6692 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u16);
    (*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize)) = ((((((snd_soc_component_read(component, ((iir_reg) as u32))) & ((((((1 as i32)) << ((band_idx) as u32))) as u32)))) != ((0 as u32)))) as i64);
    {  };
    return (0 as i32);
}

// source line 2955
unsafe extern "C" fn lpass_cdc_rx_macro_iir_enable_audio_mixer_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut iir_idx: i32 = (*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).reg;
    let mut band_idx: i32 = (((*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift) as i32);
    let mut iir_band_en_status: bool = ((0 as i32)) != 0;
    let mut value: i32 = (((*((((&raw mut (((*(ucontrol)).value).integer).value)) as *mut i64)).wrapping_offset(((0 as i32)) as isize))) as i32);
    let mut iir_reg: u16 = (((((6692 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u16);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_iir_enable_audio_mixer_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    lpass_cdc_rx_macro_restore_iir_coeff(rx_priv, iir_idx, band_idx);
    snd_soc_component_update_bits(component, ((iir_reg) as u32), (((((1 as i32)) << ((band_idx) as u32))) as u32), ((((value) << ((band_idx) as u32))) as u32));
    iir_band_en_status = ((((snd_soc_component_read(component, ((iir_reg) as u32))) & ((((((1 as i32)) << ((band_idx) as u32))) as u32)))) != ((0 as u32)));
    {  };
    return (0 as i32);
}

// source line 2986
unsafe extern "C" fn get_iir_band_coeff(mut component: *mut snd_soc_component, mut iir_idx: i32, mut band_idx: i32, mut coeff_idx: i32) -> u32 {
    let mut value: u32 = (0 as u32);
    snd_soc_component_write(component, (((((6700 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32), ((((((((((((band_idx).wrapping_mul((5 as i32)))).wrapping_add(coeff_idx))) as u64)).wrapping_mul((4u64)))) & ((((127 as i32)) as u64)))) as u32));
    { let __old = value; let __nv = (__old | (snd_soc_component_read(component, (((((6704 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32)))); value = __nv; __nv };
    snd_soc_component_write(component, (((((6700 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32), ((((((((((((((band_idx).wrapping_mul((5 as i32)))).wrapping_add(coeff_idx))) as u64)).wrapping_mul((4u64)))).wrapping_add((((1 as i32)) as u64)))) & ((((127 as i32)) as u64)))) as u32));
    { let __old = value; let __nv = (__old | (((snd_soc_component_read(component, (((((6704 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32))) << (((8 as i32)) as u32)))); value = __nv; __nv };
    snd_soc_component_write(component, (((((6700 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32), ((((((((((((((band_idx).wrapping_mul((5 as i32)))).wrapping_add(coeff_idx))) as u64)).wrapping_mul((4u64)))).wrapping_add((((2 as i32)) as u64)))) & ((((127 as i32)) as u64)))) as u32));
    { let __old = value; let __nv = (__old | (((snd_soc_component_read(component, (((((6704 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32))) << (((16 as i32)) as u32)))); value = __nv; __nv };
    snd_soc_component_write(component, (((((6700 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32), ((((((((((((((band_idx).wrapping_mul((5 as i32)))).wrapping_add(coeff_idx))) as u64)).wrapping_mul((4u64)))).wrapping_add((((3 as i32)) as u64)))) & ((((127 as i32)) as u64)))) as u32));
    { let __old = value; let __nv = (__old | (((((snd_soc_component_read(component, (((((6704 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32))) & ((((63 as i32)) as u32)))) << (((24 as i32)) as u32)))); value = __nv; __nv };
    return value;
}

// source line 3032
unsafe extern "C" fn lpass_cdc_rx_macro_iir_filter_info(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_info) -> i32 {
    let mut ctl: *mut lpass_cdc_rx_macro_iir_filter_ctl = (((*(kcontrol)).private_value) as *mut lpass_cdc_rx_macro_iir_filter_ctl);
    let mut params: *mut soc_bytes_ext = (((&raw mut (*(ctl)).bytes_ext)) as *mut soc_bytes_ext);
    (*(ucontrol)).r#type = (4 as i32);
    (*(ucontrol)).count = (((*(params)).max) as u32);
    return (0 as i32);
}

// source line 3044
unsafe extern "C" fn lpass_cdc_rx_macro_iir_band_audio_mixer_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut ctl: *mut lpass_cdc_rx_macro_iir_filter_ctl = (((*(kcontrol)).private_value) as *mut lpass_cdc_rx_macro_iir_filter_ctl);
    let mut params: *mut soc_bytes_ext = (((&raw mut (*(ctl)).bytes_ext)) as *mut soc_bytes_ext);
    let mut iir_idx: i32 = (((*(ctl)).iir_idx) as i32);
    let mut band_idx: i32 = (((*(ctl)).band_idx) as i32);
    let mut coeff: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut coeff_idx: i32 = (0 as i32);
    {
        coeff_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = coeff_idx; let __nv = (__old).wrapping_add(1); coeff_idx = __nv; __old }; }
            if !(((coeff_idx) < ((5 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (coeff))) as *mut u32)).wrapping_offset((coeff_idx) as isize)) = get_iir_band_coeff(component, iir_idx, band_idx, coeff_idx);
        }
    }
    memcpy((((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (coeff))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (((*(params)).max) as u64));
    {  };
    return (0 as i32);
}

// source line 3078
unsafe extern "C" fn set_iir_band_coeff(mut component: *mut snd_soc_component, mut iir_idx: i32, mut band_idx: i32, mut value: u32) {
    snd_soc_component_write(component, (((((6704 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32), ((value) & ((((255 as i32)) as u32))));
    snd_soc_component_write(component, (((((6704 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32), ((((value) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))));
    snd_soc_component_write(component, (((((6704 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32), ((((value) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32))));
    snd_soc_component_write(component, (((((6704 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32), ((((value) >> (((24 as i32)) as u32))) & ((((63 as i32)) as u32))));
}

// source line 3100
unsafe extern "C" fn lpass_cdc_rx_macro_iir_band_audio_mixer_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut ctl: *mut lpass_cdc_rx_macro_iir_filter_ctl = (((*(kcontrol)).private_value) as *mut lpass_cdc_rx_macro_iir_filter_ctl);
    let mut params: *mut soc_bytes_ext = (((&raw mut (*(ctl)).bytes_ext)) as *mut soc_bytes_ext);
    let mut iir_idx: i32 = (((*(ctl)).iir_idx) as i32);
    let mut band_idx: i32 = (((*(ctl)).band_idx) as i32);
    let mut coeff: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    let mut coeff_idx: i32 = 0 as i32;
    let mut idx: i32 = (0 as i32);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_iir_band_audio_mixer_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    memcpy((((((((((&raw mut (coeff))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)) as *const core::ffi::c_void), (((*(params)).max) as u64));
    snd_soc_component_write(component, (((((6700 as i32)).wrapping_add((((128 as i32)).wrapping_mul(iir_idx))))) as u32), ((((((((((band_idx).wrapping_mul((5 as i32)))) as u64)).wrapping_mul((4u64)))) & ((((127 as i32)) as u64)))) as u32));
    {
        coeff_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = coeff_idx; let __nv = (__old).wrapping_add(1); coeff_idx = __nv; __old }; }
            if !(((coeff_idx) < ((5 as i32)))) { break '__kf_loop_1; }
            let mut value: u32 = (*((((&raw mut (coeff))) as *mut u32)).wrapping_offset((coeff_idx) as isize));
            set_iir_band_coeff(component, iir_idx, band_idx, value);
            (*((((((((((((&raw mut (*(rx_priv)).sidetone_coeff_array)) as *mut [[u8; 20]; 5])).wrapping_offset((iir_idx) as isize))) as *mut [u8; 20])).wrapping_offset((band_idx) as isize))) as *mut u8)).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize)) = ((((value) & ((((255 as i32)) as u32)))) as u8);
            (*((((((((((((&raw mut (*(rx_priv)).sidetone_coeff_array)) as *mut [[u8; 20]; 5])).wrapping_offset((iir_idx) as isize))) as *mut [u8; 20])).wrapping_offset((band_idx) as isize))) as *mut u8)).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize)) = ((((((value) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((((((((((&raw mut (*(rx_priv)).sidetone_coeff_array)) as *mut [[u8; 20]; 5])).wrapping_offset((iir_idx) as isize))) as *mut [u8; 20])).wrapping_offset((band_idx) as isize))) as *mut u8)).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize)) = ((((((value) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((((((((((&raw mut (*(rx_priv)).sidetone_coeff_array)) as *mut [[u8; 20]; 5])).wrapping_offset((iir_idx) as isize))) as *mut [u8; 20])).wrapping_offset((band_idx) as isize))) as *mut u8)).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize)) = ((((((value) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        }
    }
    (0 as i32);
    return (0 as i32);
}

// source line 3164
unsafe extern "C" fn lpass_cdc_rx_macro_set_iir_gain(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    {  };
    match ((event) as i128) {
        2 | 4 => '__kf_sw_1: {
            if !(strnstr((*(w)).name, ((b"IIR0\0".as_ptr()) as *const u8), (5u64))).is_null() {
                snd_soc_component_write(component, (((6660 as i32)) as u32), snd_soc_component_read(component, (((6660 as i32)) as u32)));
                snd_soc_component_write(component, (((6664 as i32)) as u32), snd_soc_component_read(component, (((6664 as i32)) as u32)));
                snd_soc_component_write(component, (((6668 as i32)) as u32), snd_soc_component_read(component, (((6668 as i32)) as u32)));
                snd_soc_component_write(component, (((6672 as i32)) as u32), snd_soc_component_read(component, (((6672 as i32)) as u32)));
            } else {
                snd_soc_component_write(component, (((6788 as i32)) as u32), snd_soc_component_read(component, (((6788 as i32)) as u32)));
                snd_soc_component_write(component, (((6792 as i32)) as u32), snd_soc_component_read(component, (((6792 as i32)) as u32)));
                snd_soc_component_write(component, (((6796 as i32)) as u32), snd_soc_component_read(component, (((6796 as i32)) as u32)));
                snd_soc_component_write(component, (((6800 as i32)) as u32), snd_soc_component_read(component, (((6800 as i32)) as u32)));
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as i32);
}

// source line 3215
unsafe extern "C" fn lpass_cdc_rx_macro_fir_filter_enable_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_filter_enable_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_filter_enable_get\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_fir_filter_enable_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((*(rx_priv)).is_fir_filter_on) as u8);
    return (0 as i32);
}

// source line 3235
unsafe extern "C" fn lpass_cdc_rx_macro_fir_filter_enable_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    let mut ret: i32 = (0 as i32);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_filter_enable_put\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_filter_enable_put\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_fir_filter_enable_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(rx_priv)).hifi_fir_clk).is_null())) {
        {  };
        return (0 as i32);
    }
    if (!((*(rx_priv)).is_fir_capable)) {
        {  };
        return (0 as i32);
    }
    (*(rx_priv)).is_fir_filter_on = ((if (!(((*((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0)) { (0 as i32) } else { (1 as i32) })) != 0;
    {  };
    if (*(rx_priv)).is_fir_filter_on {
        ret = clk_prepare_enable((*(rx_priv)).hifi_fir_clk);
        if ((ret) < ((0 as i32))) {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_filter_enable_put\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s:hifi_fir_clk enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_filter_enable_put\0".as_ptr()) as *const u8));
 };
                }
            }
            return ret;
        }
        snd_soc_component_write(component, (((5216 as i32)) as u32), (((*((((&raw mut (*(rx_priv)).fir_total_coeff_num)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32));
        {  };
        snd_soc_component_write(component, (((5408 as i32)) as u32), (((*((((&raw mut (*(rx_priv)).fir_total_coeff_num)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32));
        {  };
        snd_soc_component_update_bits(component, (((4100 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
        snd_soc_component_update_bits(component, (((5120 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
        snd_soc_component_update_bits(component, (((5312 as i32)) as u32), (((128 as i32)) as u32), (((128 as i32)) as u32));
        snd_soc_component_update_bits(component, (((5212 as i32)) as u32), (((13 as i32)) as u32), (((5 as i32)) as u32));
        snd_soc_component_update_bits(component, (((5404 as i32)) as u32), (((13 as i32)) as u32), (((5 as i32)) as u32));
    } else {
        snd_soc_component_update_bits(component, (((5212 as i32)) as u32), (((13 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((5404 as i32)) as u32), (((13 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((5120 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((5312 as i32)) as u32), (((128 as i32)) as u32), (0 as u32));
        snd_soc_component_update_bits(component, (((4100 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        clk_disable_unprepare((*(rx_priv)).hifi_fir_clk);
    }
    return (0 as i32);
}

// source line 3315
unsafe extern "C" fn lpass_cdc_rx_macro_fir_filter_info(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_info) -> i32 {
    let mut ctl: *mut lpass_cdc_rx_macro_fir_filter_ctl = (((*(kcontrol)).private_value) as *mut lpass_cdc_rx_macro_fir_filter_ctl);
    let mut params: *mut soc_bytes_ext = (((&raw mut (*(ctl)).bytes_ext)) as *mut soc_bytes_ext);
    (*(ucontrol)).r#type = (4 as i32);
    (*(ucontrol)).count = (((*(params)).max) as u32);
    return (0 as i32);
}

// source line 3327
unsafe extern "C" fn lpass_cdc_rx_macro_fir_audio_mixer_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut ctl: *mut lpass_cdc_rx_macro_fir_filter_ctl = (((*(kcontrol)).private_value) as *mut lpass_cdc_rx_macro_fir_filter_ctl);
    let mut path_idx: u32 = (*(ctl)).path_idx;
    let mut grp_idx: u32 = (*(ctl)).grp_idx;
    let mut num_coeff_grp: u32 = (0 as u32);
    let mut readArray: [u32; 101] = core::mem::zeroed::<[u32; 101]>();
    let mut coeff_idx: u32 = (0 as u32);
    let mut array_idx: u32 = (0 as u32);
    let mut copy_size: u32 = 0 as u32;
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_audio_mixer_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_audio_mixer_get\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_fir_audio_mixer_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((path_idx) >= ((((2 as i32)) as u32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_audio_mixer_get\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: path_idx:%d is invalid\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_audio_mixer_get\0".as_ptr()) as *const u8), path_idx);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((grp_idx) >= ((((2 as i32)) as u32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_audio_mixer_get\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: grp_idx:%d is invalid\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_audio_mixer_get\0".as_ptr()) as *const u8), grp_idx);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    num_coeff_grp = (*((((((((&raw mut (*(rx_priv)).num_fir_coeff)) as *mut [u32; 2])).wrapping_offset((path_idx) as isize))) as *mut u32)).wrapping_offset((grp_idx) as isize));
    (*((((&raw mut (readArray))) as *mut u32)).wrapping_offset(({ let __old = array_idx; let __nv = (__old).wrapping_add(1); array_idx = __nv; __old }) as isize)) = num_coeff_grp;
    {
        coeff_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = coeff_idx; let __nv = (__old).wrapping_add(1); coeff_idx = __nv; __old }; }
            if !(((coeff_idx) < (num_coeff_grp))) { break '__kf_loop_1; }
            (*((((&raw mut (readArray))) as *mut u32)).wrapping_offset(({ let __old = array_idx; let __nv = (__old).wrapping_add(1); array_idx = __nv; __old }) as isize)) = (*((((((((((((&raw mut (*(rx_priv)).fir_coeff_array)) as *mut [[u32; 100]; 2])).wrapping_offset((path_idx) as isize))) as *mut [u32; 100])).wrapping_offset((grp_idx) as isize))) as *mut u32)).wrapping_offset((coeff_idx) as isize));
        }
    }
    copy_size = array_idx;
    memcpy((((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)) as *mut core::ffi::c_void), (((((((((&raw mut (readArray))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (((4u64)).wrapping_mul(((copy_size) as u64))));
    return (0 as i32);
}

// source line 3378
unsafe extern "C" fn set_fir_filter_coeff(mut component: *mut snd_soc_component, mut rx_priv: *mut lpass_cdc_rx_macro_priv, mut path_idx: u32) -> i32 {
    let mut grp_idx: i32 = 0 as i32;
    let mut coeff_idx: i32 = 0 as i32;
    let mut ret: u32 = 0 as u32;
    let mut max_coeff_num: u32 = 0 as u32;
    let mut num_coeff_grp: u32 = 0 as u32;
    let mut path_ctl_addr: u32 = 0 as u32;
    let mut wdata0_addr: u32 = 0 as u32;
    let mut coeff_addr: u32 = 0 as u32;
    let mut fir_ctl_addr: u32 = 0 as u32;
    let mut all_coeff_written: bool = false;
    let mut coeff_idx_start: u32 = 0 as u32;
    let mut array_idx: u32 = 0 as u32;
    let mut addr_offset: u32 = 0 as u32;
    let mut value: u32 = 0 as u32;
    let mut addr_offset__4: i32 = 0 as i32;
    let mut value__5: u32 = 0 as u32;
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
    '__lbl_exit: {
        '__lbl_disable_mclk_block: {
            '__lbl_disable_FIR: {
                grp_idx = (0 as i32);
                coeff_idx = (0 as i32);
                ret = (0 as u32);
                path_ctl_addr = (0 as u32);
                wdata0_addr = (0 as u32);
                coeff_addr = (0 as u32);
                fir_ctl_addr = (0 as u32);
                all_coeff_written = ((1 as i32)) != 0;
                match ((path_idx) as i128) {
                    0 => '__kf_sw_1: {
                        path_ctl_addr = (((5120 as i32)) as u32);
                        wdata0_addr = (((5224 as i32)) as u32);
                        coeff_addr = (((5220 as i32)) as u32);
                        fir_ctl_addr = (((5212 as i32)) as u32);
                        break '__kf_sw_1;
                    },
                    1 => '__kf_sw_1: {
                        path_ctl_addr = (((5312 as i32)) as u32);
                        wdata0_addr = (((5416 as i32)) as u32);
                        coeff_addr = (((5412 as i32)) as u32);
                        fir_ctl_addr = (((5404 as i32)) as u32);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        {
                            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"set_fir_filter_coeff\0".as_ptr()) as *const u8))) != 0 {
                                { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: inavlid FIR ID: %d\n\0".as_ptr()) as *const u8), ((b"set_fir_filter_coeff\0".as_ptr()) as *const u8), path_idx);
 };
                            }
                        }
                        ret = ((((22 as i32)).wrapping_neg()) as u32);
                        break '__lbl_exit;
                    },
                }
                max_coeff_num = (((100 as i32)) as u32);
                {
                    grp_idx = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = grp_idx; let __nv = (__old).wrapping_add(1); grp_idx = __nv; __old }; }
                        if !(((grp_idx) < ((2 as i32)))) { break '__kf_loop_2; }
                        all_coeff_written = (((((all_coeff_written) as i32)) != 0) && (((((*((((((((&raw mut (*(rx_priv)).is_fir_coeff_written)) as *mut [bool; 2])).wrapping_offset((path_idx) as isize))) as *mut bool)).wrapping_offset((grp_idx) as isize))) as i32)) != 0));
                    }
                }
                if all_coeff_written {
                    break '__lbl_exit;
                }
                ret = ((lpass_cdc_rx_macro_mclk_enable(rx_priv, ((1 as i32)) != 0, ((0 as i32)) != 0)) as u32);
                if ((ret) < ((0 as u32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"set_fir_filter_coeff\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s:rx_macro_mclk enable failed\n\0".as_ptr()) as *const u8), ((b"set_fir_filter_coeff\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__lbl_exit;
                }
                ret = ((clk_prepare_enable((*(rx_priv)).hifi_fir_clk)) as u32);
                if ((ret) < ((0 as u32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"set_fir_filter_coeff\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s:hifi_fir_clk enable failed\n\0".as_ptr()) as *const u8), ((b"set_fir_filter_coeff\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__lbl_disable_mclk_block;
                }
                snd_soc_component_update_bits(component, (((4100 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                snd_soc_component_update_bits(component, path_ctl_addr, (((192 as i32)) as u32), (((192 as i32)) as u32));
                snd_soc_component_update_bits(component, path_ctl_addr, (((192 as i32)) as u32), (((128 as i32)) as u32));
                usleep_range((((10 as i32)) as u64), (((11 as i32)) as u64));
                {
                    grp_idx = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = grp_idx; let __nv = (__old).wrapping_add(1); grp_idx = __nv; __old }; }
                        if !(((grp_idx) < ((2 as i32)))) { break '__kf_loop_3; }
                        coeff_idx_start = (0 as u32);
                        array_idx = (0 as u32);
                        if (*((((((((&raw mut (*(rx_priv)).is_fir_coeff_written)) as *mut [bool; 2])).wrapping_offset((path_idx) as isize))) as *mut bool)).wrapping_offset((grp_idx) as isize)) {
                            continue '__kf_loop_3;
                        }
                        num_coeff_grp = (*((((((((&raw mut (*(rx_priv)).num_fir_coeff)) as *mut [u32; 2])).wrapping_offset((path_idx) as isize))) as *mut u32)).wrapping_offset((grp_idx) as isize));
                        if ((num_coeff_grp) > (max_coeff_num)) {
                            {
                                if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"set_fir_filter_coeff\0".as_ptr()) as *const u8))) != 0 {
                                    { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: inavlid number of RX_FIR coefficients:%d in path:%d, group:%d\n\0".as_ptr()) as *const u8), ((b"set_fir_filter_coeff\0".as_ptr()) as *const u8), num_coeff_grp, path_idx, grp_idx);
 };
                                }
                            }
                            ret = ((((22 as i32)).wrapping_neg()) as u32);
                            break '__lbl_disable_FIR;
                        }
                        coeff_idx_start = ((((grp_idx) as u32)).wrapping_mul(max_coeff_num));
                        {
                            coeff_idx = ((coeff_idx_start) as i32);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = coeff_idx; let __nv = __old.wrapping_add((2 as i32)); coeff_idx = __nv; __nv }; }
                                if !(((((coeff_idx) as u32)) < (((coeff_idx_start).wrapping_add((({ let __a: u32 = num_coeff_grp; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((2 as i32)) as u32)))))))) { break '__kf_loop_4; }
                                addr_offset = (({ let __a: i32 = coeff_idx; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                                value = (*((((((((((((&raw mut (*(rx_priv)).fir_coeff_array)) as *mut [[u32; 100]; 2])).wrapping_offset((path_idx) as isize))) as *mut [u32; 100])).wrapping_offset((grp_idx) as isize))) as *mut u32)).wrapping_offset(({ let __old = array_idx; let __nv = (__old).wrapping_add(1); array_idx = __nv; __old }) as isize));
                                {  };
                                snd_soc_component_write(component, wdata0_addr, ((value) & ((((255 as i32)) as u32))));
                                snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((4 as i32)) as u32))), ((((value) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))));
                                snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((8 as i32)) as u32))), ((((value) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32))));
                                snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((12 as i32)) as u32))), ((((value) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32))));
                                value = (*((((((((((((&raw mut (*(rx_priv)).fir_coeff_array)) as *mut [[u32; 100]; 2])).wrapping_offset((path_idx) as isize))) as *mut [u32; 100])).wrapping_offset((grp_idx) as isize))) as *mut u32)).wrapping_offset(({ let __old = array_idx; let __nv = (__old).wrapping_add(1); array_idx = __nv; __old }) as isize));
                                {  };
                                snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((16 as i32)) as u32))), ((value) & ((((255 as i32)) as u32))));
                                snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((20 as i32)) as u32))), ((((value) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))));
                                snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((24 as i32)) as u32))), ((((value) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32))));
                                snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((28 as i32)) as u32))), ((((value) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32))));
                                snd_soc_component_write(component, coeff_addr, addr_offset);
                                snd_soc_component_update_bits(component, fir_ctl_addr, (((2 as i32)) as u32), (((2 as i32)) as u32));
                                usleep_range((((13 as i32)) as u64), (((15 as i32)) as u64));
                                snd_soc_component_update_bits(component, fir_ctl_addr, (((2 as i32)) as u32), (0 as u32));
                            }
                        }
                        if (({ let __a: u32 = num_coeff_grp; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as u32))) {
                            addr_offset__4 = { let __a: i32 = coeff_idx; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
                            value__5 = (*((((((((((((&raw mut (*(rx_priv)).fir_coeff_array)) as *mut [[u32; 100]; 2])).wrapping_offset((path_idx) as isize))) as *mut [u32; 100])).wrapping_offset((grp_idx) as isize))) as *mut u32)).wrapping_offset(({ let __old = array_idx; let __nv = (__old).wrapping_add(1); array_idx = __nv; __old }) as isize));
                            {  };
                            snd_soc_component_write(component, wdata0_addr, ((value__5) & ((((255 as i32)) as u32))));
                            snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((4 as i32)) as u32))), ((((value__5) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))));
                            snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((8 as i32)) as u32))), ((((value__5) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32))));
                            snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((12 as i32)) as u32))), ((((value__5) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32))));
                            {  };
                            snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((16 as i32)) as u32))), (0 as u32));
                            snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((20 as i32)) as u32))), (0 as u32));
                            snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((24 as i32)) as u32))), (0 as u32));
                            snd_soc_component_write(component, ((wdata0_addr).wrapping_add((((28 as i32)) as u32))), (0 as u32));
                            snd_soc_component_write(component, coeff_addr, ((addr_offset__4) as u32));
                            snd_soc_component_update_bits(component, fir_ctl_addr, (((2 as i32)) as u32), (((2 as i32)) as u32));
                            usleep_range((((13 as i32)) as u64), (((15 as i32)) as u64));
                            snd_soc_component_update_bits(component, fir_ctl_addr, (((2 as i32)) as u32), (0 as u32));
                        }
                        (*((((((((&raw mut (*(rx_priv)).is_fir_coeff_written)) as *mut [bool; 2])).wrapping_offset((path_idx) as isize))) as *mut bool)).wrapping_offset((grp_idx) as isize)) = ((1 as i32)) != 0;
                        {  };
                    }
                }
            } // label: disable_FIR
            snd_soc_component_update_bits(component, path_ctl_addr, (((128 as i32)) as u32), (0 as u32));
            snd_soc_component_update_bits(component, (((4100 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
            clk_disable_unprepare((*(rx_priv)).hifi_fir_clk);
        } // label: disable_mclk_block
        lpass_cdc_rx_macro_mclk_enable(rx_priv, ((0 as i32)) != 0, ((0 as i32)) != 0);
    } // label: exit
    return ((ret) as i32);
    0 as i32
}

// source line 3551
unsafe extern "C" fn lpass_cdc_rx_macro_fir_audio_mixer_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut ctl: *mut lpass_cdc_rx_macro_fir_filter_ctl = (((*(kcontrol)).private_value) as *mut lpass_cdc_rx_macro_fir_filter_ctl);
    let mut path_idx: u32 = (*(ctl)).path_idx;
    let mut grp_idx: u32 = (*(ctl)).grp_idx;
    let mut ele_size: u32 = (0 as u32);
    let mut num_coeff_grp: u32 = (0 as u32);
    let mut coeff: [u32; 101] = core::mem::zeroed::<[u32; 101]>();
    let mut ret: i32 = (0 as i32);
    let mut stored_total_num: u32 = (0 as u32);
    let mut grp_iidx: u32 = (0 as u32);
    let mut coeff_idx: u32 = (0 as u32);
    let mut array_idx: u32 = (0 as u32);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_audio_mixer_put\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_audio_mixer_put\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_fir_audio_mixer_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((path_idx) >= ((((2 as i32)) as u32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_audio_mixer_put\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: path_idx:%d is invalid\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_audio_mixer_put\0".as_ptr()) as *const u8), path_idx);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((grp_idx) >= ((((2 as i32)) as u32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_audio_mixer_put\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: grp_idx:%d is invalid\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_audio_mixer_put\0".as_ptr()) as *const u8), grp_idx);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(rx_priv)).hifi_fir_clk).is_null())) {
        {  };
        return (0 as i32);
    }
    if (!((*(rx_priv)).is_fir_capable)) {
        {  };
        return (0 as i32);
    }
    ele_size = (((4u64)) as u32);
    memcpy((((((((((&raw mut (coeff))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)) as *const core::ffi::c_void), ((ele_size) as u64));
    num_coeff_grp = (*((((&raw mut (coeff))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    {  };
    if ((num_coeff_grp) > ((((100 as i32)) as u32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_audio_mixer_put\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: inavlid number of RX_FIR coefficients:%d in path:%d, group:%d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_audio_mixer_put\0".as_ptr()) as *const u8), num_coeff_grp, path_idx, grp_idx);
 };
            }
        }
        (*((((((((&raw mut (*(rx_priv)).num_fir_coeff)) as *mut [u32; 2])).wrapping_offset((path_idx) as isize))) as *mut u32)).wrapping_offset((grp_idx) as isize)) = (0 as u32);
        return ((22 as i32)).wrapping_neg();
    } else {
        (*((((((((&raw mut (*(rx_priv)).num_fir_coeff)) as *mut [u32; 2])).wrapping_offset((path_idx) as isize))) as *mut u32)).wrapping_offset((grp_idx) as isize)) = num_coeff_grp;
    }
    memcpy((((((((((&raw mut (coeff))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)).wrapping_offset((ele_size) as isize))) as *mut u8)) as *const core::ffi::c_void), ((((ele_size).wrapping_mul(num_coeff_grp))) as u64));
    array_idx = (((1 as i32)) as u32);
    {
        coeff_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = coeff_idx; let __nv = (__old).wrapping_add(1); coeff_idx = __nv; __old }; }
            if !(((coeff_idx) < (num_coeff_grp))) { break '__kf_loop_1; }
            (*((((((((((((&raw mut (*(rx_priv)).fir_coeff_array)) as *mut [[u32; 100]; 2])).wrapping_offset((path_idx) as isize))) as *mut [u32; 100])).wrapping_offset((grp_idx) as isize))) as *mut u32)).wrapping_offset((coeff_idx) as isize)) = (*((((&raw mut (coeff))) as *mut u32)).wrapping_offset(({ let __old = array_idx; let __nv = (__old).wrapping_add(1); array_idx = __nv; __old }) as isize));
        }
    }
    (*((((((((&raw mut (*(rx_priv)).is_fir_coeff_written)) as *mut [bool; 2])).wrapping_offset((path_idx) as isize))) as *mut bool)).wrapping_offset((grp_idx) as isize)) = ((0 as i32)) != 0;
    stored_total_num = (0 as u32);
    {
        grp_iidx = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = grp_iidx; let __nv = (__old).wrapping_add(1); grp_iidx = __nv; __old }; }
            if !(((grp_iidx) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
            { let __old = stored_total_num; let __nv = __old.wrapping_add((*((((((((&raw mut (*(rx_priv)).num_fir_coeff)) as *mut [u32; 2])).wrapping_offset((path_idx) as isize))) as *mut u32)).wrapping_offset((grp_iidx) as isize))); stored_total_num = __nv; __nv };
        }
    }
    if (((((*((((&raw mut (*(rx_priv)).fir_total_coeff_num)) as *mut u8)).wrapping_offset((path_idx) as isize))) as u32)) == (stored_total_num)) {
        ret = set_fir_filter_coeff(component, rx_priv, path_idx);
    }
    return ret;
}

// source line 3640
unsafe extern "C" fn lpass_cdc_rx_macro_fir_coeff_num_get(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut path_idx: u32 = (*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift;
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_coeff_num_get\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_coeff_num_get\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_fir_coeff_num_get\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((path_idx) >= ((((2 as i32)) as u32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_coeff_num_get\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: path_idx:%d is invalid\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_coeff_num_get\0".as_ptr()) as *const u8), path_idx);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(rx_priv)).fir_total_coeff_num)) as *mut u8)).wrapping_offset((path_idx) as isize));
    return (0 as i32);
}

// source line 3669
unsafe extern "C" fn lpass_cdc_rx_macro_fir_coeff_num_put(mut kcontrol: *mut snd_kcontrol, mut ucontrol: *mut snd_ctl_elem_value) -> i32 {
    let mut component: *mut snd_soc_component = (((*(kcontrol)).private_data) as *mut snd_soc_component);
    let mut path_idx: u32 = (*((((*(kcontrol)).private_value) as *mut soc_mixer_control))).shift;
    let mut fir_total_coeff_num: u8 = (*((((&raw mut (((*(ucontrol)).value).bytes).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    let mut ret: u32 = (0 as u32);
    let mut grp_idx: u32 = 0 as u32;
    let mut stored_total_num: u32 = 0 as u32;
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_coeff_num_put\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_coeff_num_put\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_fir_coeff_num_put\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((fir_total_coeff_num) as i32)) > ((200 as i32))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_fir_coeff_num_put\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: inavlid total number of RX_FIR coefficients:%d in path:%d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_fir_coeff_num_put\0".as_ptr()) as *const u8), ((fir_total_coeff_num) as i32), path_idx);
 };
            }
        }
        (*((((&raw mut (*(rx_priv)).fir_total_coeff_num)) as *mut u8)).wrapping_offset((path_idx) as isize)) = (0 as u8);
        return ((22 as i32)).wrapping_neg();
    } else {
        (*((((&raw mut (*(rx_priv)).fir_total_coeff_num)) as *mut u8)).wrapping_offset((path_idx) as isize)) = fir_total_coeff_num;
    }
    {  };
    stored_total_num = (0 as u32);
    {
        grp_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = grp_idx; let __nv = (__old).wrapping_add(1); grp_idx = __nv; __old }; }
            if !(((grp_idx) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            { let __old = stored_total_num; let __nv = __old.wrapping_add((*((((((((&raw mut (*(rx_priv)).num_fir_coeff)) as *mut [u32; 2])).wrapping_offset((path_idx) as isize))) as *mut u32)).wrapping_offset((grp_idx) as isize))); stored_total_num = __nv; __nv };
        }
    }
    if ((((fir_total_coeff_num) as u32)) == (stored_total_num)) {
        ret = ((set_fir_filter_coeff(component, rx_priv, path_idx)) as u32);
    }
    return ((ret) as i32);
}

// source line 3849
unsafe extern "C" fn lpass_cdc_rx_macro_enable_echo(mut w: *mut snd_soc_dapm_widget, mut kcontrol: *mut snd_kcontrol, mut event: i32) -> i32 {
    let mut component: *mut snd_soc_component = snd_soc_dapm_to_component((*(w)).dapm);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    let mut val: u16 = (0 as u16);
    let mut ec_hq_reg: u16 = (0 as u16);
    let mut ec_tx: i32 = (0 as i32);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_enable_echo\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    {  };
    val = ((snd_soc_component_read(component, (((4504 as i32)) as u32))) as u16);
    if (!((strcmp((*(w)).name, ((b"RX MIX TX0 MUX\0".as_ptr()) as *const u8))) != 0)) {
        ec_tx = ((((((((val) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))).wrapping_sub((1 as i32)));
    } else {
        if (!((strcmp((*(w)).name, ((b"RX MIX TX1 MUX\0".as_ptr()) as *const u8))) != 0)) {
            ec_tx = ((((((val) as i32)) & ((15 as i32)))).wrapping_sub((1 as i32)));
        }
    }
    val = ((snd_soc_component_read(component, (((4508 as i32)) as u32))) as u16);
    if (!((strcmp((*(w)).name, ((b"RX MIX TX2 MUX\0".as_ptr()) as *const u8))) != 0)) {
        ec_tx = ((((((val) as i32)) & ((15 as i32)))).wrapping_sub((1 as i32)));
    }
    if ((((ec_tx) < ((0 as i32)))) || (((ec_tx) >= ((3 as i32))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_enable_echo\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err(((rx_dev) as *const device), ((b"%s: EC mix control not set correctly\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_enable_echo\0".as_ptr()) as *const u8));
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ec_hq_reg = (((((7168 as i32)).wrapping_add((((64 as i32)).wrapping_mul(ec_tx))))) as u16);
    snd_soc_component_update_bits(component, ((ec_hq_reg) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    ec_hq_reg = (((((7172 as i32)).wrapping_add((((64 as i32)).wrapping_mul(ec_tx))))) as u16);
    snd_soc_component_update_bits(component, ((ec_hq_reg) as u32), (((30 as i32)) as u32), (((8 as i32)) as u32));
    return (0 as i32);
}

// source line 4366
unsafe extern "C" fn lpass_cdc_rx_macro_core_vote(mut handle: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = ((handle) as *mut lpass_cdc_rx_macro_priv);
    if ((rx_priv) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_macro_core_vote\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: rx priv data is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_core_vote\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((*(rx_priv)).pre_dev_up))) && ((((enable) as i32)) != 0)) {
        (0 as i32);
        return ((22 as i32)).wrapping_neg();
    }
    if enable {
        pm_runtime_get_sync((*(rx_priv)).dev);
        if lpass_cdc_check_core_votes((*(rx_priv)).dev) {
            rc = (0 as i32);
        } else {
            rc = ((522 as i32)).wrapping_neg();
        }
    } else {
        pm_runtime_put_autosuspend((*(rx_priv)).dev);
        pm_runtime_mark_last_busy((*(rx_priv)).dev);
    }
    return rc;
}

// source line 4394
unsafe extern "C" fn rx_swrm_clock(mut handle: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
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
        rx_priv = ((handle) as *mut lpass_cdc_rx_macro_priv);
        regmap = dev_get_regmap((*((*(rx_priv)).dev)).parent, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
        ret = (0 as i32);
        if ((regmap) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rx_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: regmap is NULL\n\0".as_ptr()) as *const u8), ((b"rx_swrm_clock\0".as_ptr()) as *const u8));
 };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(rx_priv)).swr_clk_lock)) as *mut mutex));
        {  };
        if enable {
            pm_runtime_get_sync((*(rx_priv)).dev);
            if (((*(rx_priv)).swr_clk_users) == ((0 as i32))) {
                ret = msm_cdc_pinctrl_select_active_state((*(rx_priv)).rx_swr_gpio_p);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"rx_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: rx swr pinctrl enable failed\n\0".as_ptr()) as *const u8), ((b"rx_swrm_clock\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    pm_runtime_mark_last_busy((*(rx_priv)).dev);
                    pm_runtime_put_autosuspend((*(rx_priv)).dev);
                    break '__lbl_exit;
                }
                ret = lpass_cdc_rx_macro_mclk_enable(rx_priv, ((1 as i32)) != 0, ((1 as i32)) != 0);
                if ((ret) < ((0 as i32))) {
                    msm_cdc_pinctrl_select_sleep_state((*(rx_priv)).rx_swr_gpio_p);
                    {
                        if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"rx_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: rx request clock enable failed\n\0".as_ptr()) as *const u8), ((b"rx_swrm_clock\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    pm_runtime_mark_last_busy((*(rx_priv)).dev);
                    pm_runtime_put_autosuspend((*(rx_priv)).dev);
                    break '__lbl_exit;
                }
                if (*(rx_priv)).reset_swr {
                    regmap_update_bits(regmap, (((4360 as i32)) as u32), (((2 as i32)) as u32), (((2 as i32)) as u32));
                }
                regmap_update_bits(regmap, (((4360 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
                if (*(rx_priv)).reset_swr {
                    regmap_update_bits(regmap, (((4360 as i32)) as u32), (((2 as i32)) as u32), (0 as u32));
                }
                (*(rx_priv)).reset_swr = ((0 as i32)) != 0;
            }
            pm_runtime_mark_last_busy((*(rx_priv)).dev);
            pm_runtime_put_autosuspend((*(rx_priv)).dev);
            { let __lp = ((&raw mut (*(rx_priv)).swr_clk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if (((*(rx_priv)).swr_clk_users) <= ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"rx_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: rx swrm clock users already reset\n\0".as_ptr()) as *const u8), ((b"rx_swrm_clock\0".as_ptr()) as *const u8));
 };
                    }
                }
                (*(rx_priv)).swr_clk_users = (0 as i32);
                break '__lbl_exit;
            }
            { let __lp = ((&raw mut (*(rx_priv)).swr_clk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((*(rx_priv)).swr_clk_users) == ((0 as i32))) {
                regmap_update_bits(regmap, (((4360 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
                lpass_cdc_rx_macro_mclk_enable(rx_priv, ((0 as i32)) != 0, ((1 as i32)) != 0);
                ret = msm_cdc_pinctrl_select_sleep_state((*(rx_priv)).rx_swr_gpio_p);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"rx_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: rx swr pinctrl disable failed\n\0".as_ptr()) as *const u8), ((b"rx_swrm_clock\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__lbl_exit;
                }
            }
        }
        {  };
    } // label: exit
    mutex_unlock((((&raw mut (*(rx_priv)).swr_clk_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 4488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_cdc_rx_set_fir_capability(mut component: *mut snd_soc_component, mut capable: bool) -> i32 {
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(!(component).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_cdc_rx_set_fir_capability\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: component is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_set_fir_capability\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_set_fir_capability\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(rx_priv)).is_fir_capable = capable;
    return (0 as i32);
}

// source line 4517
unsafe extern "C" fn lpass_cdc_rx_macro_init(mut component: *mut snd_soc_component) -> i32 {
    let mut dapm: *mut snd_soc_dapm_context = snd_soc_component_to_dapm(component);
    let mut ret: i32 = (0 as i32);
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    let mut i: i32 = 0 as i32;
    rx_dev = lpass_cdc_get_device_ptr((*(component)).dev, (((1 as i32)) as u16));
    if (!(!(rx_dev).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: null device for macro!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_init\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rx_priv = ((dev_get_drvdata(((rx_dev) as *const device))) as *mut lpass_cdc_rx_macro_priv);
    if (!(!(rx_priv).is_null())) {
        { {
}
_dev_err((((*(component)).dev) as *const device), ((b"%s: priv is null for macro!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_init\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ret = snd_soc_dapm_new_controls(dapm, (((&raw const (lpass_cdc_rx_macro_dapm_widgets))) as *const snd_soc_dapm_widget), (((76 as u64)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((rx_dev) as *const device), ((b"%s: failed to add controls\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = snd_soc_dapm_add_routes(dapm, (((&raw const (rx_audio_map))) as *const snd_soc_dapm_route), (((292 as u64)) as i32));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((rx_dev) as *const device), ((b"%s: failed to add routes\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = snd_soc_dapm_new_widgets(snd_soc_dapm_to_card(dapm));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((rx_dev) as *const device), ((b"%s: failed to add widgets\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = snd_soc_component_add_controls(component, (((((&raw const (lpass_cdc_rx_macro_snd_controls))) as *const [snd_kcontrol_new; 51])) as *const snd_kcontrol_new), (((51 as u64)) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((rx_dev) as *const device), ((b"%s: failed to add snd_ctls\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_init\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    (*(rx_priv)).dev_up = ((1 as i32)) != 0;
    (*(rx_priv)).rx0_gain_val = (0 as i8);
    (*(rx_priv)).rx1_gain_val = (0 as i8);
    snd_soc_dapm_ignore_suspend(dapm, ((b"RX_MACRO_AIF1 Playback\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"RX_MACRO_AIF2 Playback\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"RX_MACRO_AIF3 Playback\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"RX_MACRO_AIF4 Playback\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"RX_MACRO_AIF5 Playback\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"RX_MACRO_AIF6 Playback\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"HPHL_OUT\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"HPHR_OUT\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"AUX_OUT\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"PCM_OUT\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"RX_TX DEC0_INP\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"RX_TX DEC1_INP\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"RX_TX DEC2_INP\0".as_ptr()) as *const u8));
    snd_soc_dapm_ignore_suspend(dapm, ((b"RX_TX DEC3_INP\0".as_ptr()) as *const u8));
    snd_soc_dapm_sync(dapm);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((6 as u64)))) { break '__kf_loop_1; }
            snd_soc_component_update_bits(component, ((((*((((&raw const (lpass_cdc_rx_macro_reg_init))) as *const lpass_cdc_rx_macro_reg_mask_val)).wrapping_offset((i) as isize))).reg) as u32), ((((*((((&raw const (lpass_cdc_rx_macro_reg_init))) as *const lpass_cdc_rx_macro_reg_mask_val)).wrapping_offset((i) as isize))).mask) as u32), ((((*((((&raw const (lpass_cdc_rx_macro_reg_init))) as *const lpass_cdc_rx_macro_reg_mask_val)).wrapping_offset((i) as isize))).val) as u32));
        }
    }
    (*(rx_priv)).component = component;
    return (0 as i32);
}

// source line 4592
unsafe extern "C" fn lpass_cdc_rx_macro_deinit(mut component: *mut snd_soc_component) -> i32 {
    let mut rx_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    if (!(lpass_cdc_rx_macro_get_data(component, (((&raw mut (rx_dev))) as *mut *mut device), (((&raw mut (rx_priv))) as *mut *mut lpass_cdc_rx_macro_priv), ((b"lpass_cdc_rx_macro_deinit\0".as_ptr()) as *const u8)))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(rx_priv)).component = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_soc_component);
    return (0 as i32);
}

// source line 4605
unsafe extern "C" fn lpass_cdc_rx_macro_add_child_devices(mut work: *mut work_struct) {
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut swr_ctrl_data: *mut rx_swr_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_swr_ctrl_data);
    let mut temp: *mut rx_swr_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_swr_ctrl_data);
    let mut ret: i32 = 0 as i32;
    let mut count: u16 = 0 as u16;
    let mut ctrl_num: u16 = 0 as u16;
    let mut platdata: *mut rx_swr_ctrl_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_swr_ctrl_platform_data);
    let mut plat_dev_name: [u8; 80] = core::mem::zeroed::<[u8; 80]>();
    let mut rx_swr_master_node: bool = false;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        '__lbl_fail_pdev_add: {
            rx_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
            pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
            node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            swr_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_swr_ctrl_data);
            temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_swr_ctrl_data);
            ret = (0 as i32);
            count = (0 as u16);
            ctrl_num = (0 as u16);
            platdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_swr_ctrl_platform_data);
            plat_dev_name = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
            rx_swr_master_node = ((0 as i32)) != 0;
            rx_priv = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lpass_cdc_rx_macro_priv) };
            if (!(!(rx_priv).is_null())) {
                { {
}
_printk(((b"\x013%s: Memory for rx_priv does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_add_child_devices\0".as_ptr()) as *const u8)) };
                return;
            }
            if (!(!((*(rx_priv)).dev).is_null())) {
                { {
}
_printk(((b"\x013%s: RX device does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_add_child_devices\0".as_ptr()) as *const u8)) };
                return;
            }
            if (!(!((*((*(rx_priv)).dev)).of_node).is_null())) {
                { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: DT node for RX dev does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_add_child_devices\0".as_ptr()) as *const u8));
 };
                return;
            }
            platdata = (((&raw mut (*(rx_priv)).swr_plat_data)) as *mut rx_swr_ctrl_platform_data);
            (*(rx_priv)).child_count = (0 as i32);
            {
                node = of_get_next_available_child((((*((*(rx_priv)).dev)).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child((((*((*(rx_priv)).dev)).of_node) as *const device_node), node); node = __v; __v }; }
                    if !(((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                    rx_swr_master_node = ((0 as i32)) != 0;
                    if ((strnstr((*(node)).name, ((b"rx_swr_master\0".as_ptr()) as *const u8), strlen(((b"rx_swr_master\0".as_ptr()) as *const u8)))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                        rx_swr_master_node = ((1 as i32)) != 0;
                    }
                    if rx_swr_master_node {
                        sized_strscpy((((&raw mut (plat_dev_name))) as *mut u8), ((b"rx_swr_ctrl\0".as_ptr()) as *const u8), (((79 as i32)) as u64));
                    } else {
                        sized_strscpy((((&raw mut (plat_dev_name))) as *mut u8), (*(node)).name, (((79 as i32)) as u64));
                    }
                    pdev = platform_device_alloc((((((&raw mut (plat_dev_name))) as *mut u8)) as *const u8), ((1 as i32)).wrapping_neg());
                    if (!(!(pdev).is_null())) {
                        { {
}
_dev_err((((*(rx_priv)).dev) as *const device), ((b"%s: pdev memory alloc failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_add_child_devices\0".as_ptr()) as *const u8));
 };
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err;
                    }
                    ((*(pdev)).dev).parent = (*(rx_priv)).dev;
                    ((*(pdev)).dev).of_node = node;
                    if rx_swr_master_node {
                        ret = platform_device_add_data(pdev, ((platdata) as *const core::ffi::c_void), (56u64));
                        if (ret) != 0 {
                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: cannot add plat data ctrl:%d\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_add_child_devices\0".as_ptr()) as *const u8), ((ctrl_num) as i32));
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
_res } }) as *mut rx_swr_ctrl_data);
                        if (!(!(temp).is_null())) {
                            ret = ((12 as i32)).wrapping_neg();
                            break '__lbl_fail_pdev_add;
                        }
                        swr_ctrl_data = temp;
                        ((*(swr_ctrl_data).wrapping_offset((ctrl_num) as isize))).rx_swr_pdev = pdev;
                        { let __old = ctrl_num; let __nv = (__old).wrapping_add(1); ctrl_num = __nv; __old };
                        {  };
                        (*(rx_priv)).swr_ctrl_data = swr_ctrl_data;
                    }
                    ret = platform_device_add(pdev);
                    if (ret) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Cannot add platform device\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_add_child_devices\0".as_ptr()) as *const u8));
 };
                        break '__lbl_fail_pdev_add;
                    }
                    if (((*(rx_priv)).child_count) < ((3 as i32))) {
                        (*((((&raw mut (*(rx_priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset(({ let __lp = ((&raw mut (*(rx_priv)).child_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = pdev;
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
                if !(((((count) as i32)) < ((*(rx_priv)).child_count))) { break '__kf_loop_2; }
                platform_device_put((*((((&raw mut (*(rx_priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset((count) as isize)));
            }
        }
    } // label: err
    return;
}

// source line 4711
unsafe extern "C" fn lpass_cdc_rx_macro_init_ops(mut ops: *mut macro_ops, mut rx_io_base: *mut u8) {
    memset(((ops) as *mut core::ffi::c_void), (0 as i32), (112u64));
    (*(ops)).init = Some(lpass_cdc_rx_macro_init);
    (*(ops)).exit = Some(lpass_cdc_rx_macro_deinit);
    (*(ops)).io_base = rx_io_base;
    (*(ops)).dai_ptr = (((&raw mut (lpass_cdc_rx_macro_dai))) as *mut snd_soc_dai_driver);
    (*(ops)).num_dais = (((7 as u64)) as u16);
    (*(ops)).event_handler = Some(lpass_cdc_rx_macro_event_handler);
    (*(ops)).set_port_map = Some(lpass_cdc_rx_macro_set_port_map);
}

// source line 4723
unsafe extern "C" fn lpass_cdc_rx_macro_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ops: macro_ops = core::mem::zeroed::<macro_ops>();
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    let mut rx_base_addr: u32 = 0 as u32;
    let mut muxsel: u32 = 0 as u32;
    let mut rx_io_base: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut muxsel_io: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut default_clk_id: u32 = 0 as u32;
    let mut hifi_fir_clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut is_used_rx_swr_gpio: u32 = 0 as u32;
    let mut is_used_rx_swr_gpio_dt: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_reg_macro: {
        ops = { let mut __init: macro_ops = core::mem::zeroed();
__init.init = (Option::<unsafe extern "C" fn(*mut snd_soc_component) -> i32>::None);
__init };
        rx_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
        rx_base_addr = (0 as u32);
        muxsel = (0 as u32);
        rx_io_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        muxsel_io = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ret = (0 as i32);
        default_clk_id = (0 as u32);
        hifi_fir_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        is_used_rx_swr_gpio = (((1 as i32)) as u32);
        is_used_rx_swr_gpio_dt = ((b"qcom,is-used-swr-gpio\0".as_ptr()) as *const u8);
        if (!(lpass_cdc_is_va_macro_registered((((&raw mut (*(pdev)).dev)) as *mut device)))) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: va-macro not registered yet, defer\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((517 as i32)).wrapping_neg();
        }
        rx_priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (2312u64), (3264 as u32))) as *mut lpass_cdc_rx_macro_priv);
        if (!(!(rx_priv).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(rx_priv)).pre_dev_up = ((1 as i32)) != 0;
        (*(rx_priv)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((&raw mut (rx_base_addr))) as *mut u32));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_probe\0".as_ptr()) as *const u8), ((b"reg\0".as_ptr()) as *mut u8));
 };
            return ret;
        }
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,rx_mclk_mode_muxsel\0".as_ptr()) as *const u8), (((&raw mut (muxsel))) as *mut u32));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_probe\0".as_ptr()) as *const u8), ((b"reg\0".as_ptr()) as *mut u8));
 };
            return ret;
        }
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,default-clk-id\0".as_ptr()) as *const u8), (((&raw mut (default_clk_id))) as *mut u32));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: could not find %s entry in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_probe\0".as_ptr()) as *const u8), ((b"qcom,default-clk-id\0".as_ptr()) as *mut u8));
 };
            default_clk_id = (((1 as i32)) as u32);
        }
        if !(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), is_used_rx_swr_gpio_dt, (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), is_used_rx_swr_gpio_dt, (((&raw mut (is_used_rx_swr_gpio))) as *mut u32));
            if (ret) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: error reading %s in dt\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_probe\0".as_ptr()) as *const u8), is_used_rx_swr_gpio_dt);
 };
                is_used_rx_swr_gpio = (((1 as i32)) as u32);
            }
        }
        (*(rx_priv)).rx_swr_gpio_p = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,rx-swr-gpios\0".as_ptr()) as *const u8), (0 as i32));
        if (((!(!((*(rx_priv)).rx_swr_gpio_p).is_null()))) && ((is_used_rx_swr_gpio) != 0)) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swr_gpios handle not provided!\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((msm_cdc_pinctrl_get_state((*(rx_priv)).rx_swr_gpio_p)) < ((0 as i32)))) && ((is_used_rx_swr_gpio) != 0)) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: failed to get swr pin state\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((517 as i32)).wrapping_neg();
        }
        msm_cdc_pinctrl_set_wakeup_capable((*(rx_priv)).rx_swr_gpio_p, ((0 as i32)) != 0);
        rx_io_base = ((devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), ((rx_base_addr) as u64), (((4096 as i32)) as u64))) as *mut u8);
        if (!(!(rx_io_base).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: ioremap failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        (*(rx_priv)).rx_io_base = rx_io_base;
        muxsel_io = ((devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), ((muxsel) as u64), (((4 as i32)) as u64))) as *mut u8);
        if (!(!(muxsel_io).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: ioremap failed for muxsel\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_probe\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        (*(rx_priv)).rx_mclk_mode_muxsel = muxsel_io;
        (*(rx_priv)).reset_swr = ((1 as i32)) != 0;
        {
            {
                __init_work((((&raw mut (*(rx_priv)).lpass_cdc_rx_macro_add_child_devices_work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(rx_priv)).lpass_cdc_rx_macro_add_child_devices_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(rx_priv)).lpass_cdc_rx_macro_add_child_devices_work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(rx_priv)).lpass_cdc_rx_macro_add_child_devices_work)) as *mut work_struct))).func = Some(lpass_cdc_rx_macro_add_child_devices);
            }
        }
        ((*(rx_priv)).swr_plat_data).handle = ((rx_priv) as *mut core::ffi::c_void);
        ((*(rx_priv)).swr_plat_data).read = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32>::None);
        ((*(rx_priv)).swr_plat_data).write = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32, i32) -> i32>::None);
        ((*(rx_priv)).swr_plat_data).bulk_write = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32, *mut u32, u64) -> i32>::None);
        ((*(rx_priv)).swr_plat_data).clk = Some(rx_swrm_clock);
        ((*(rx_priv)).swr_plat_data).core_vote = Some(lpass_cdc_rx_macro_core_vote);
        ((*(rx_priv)).swr_plat_data).handle_irq = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, *mut core::ffi::c_void, i32) -> i32>::None);
        (*(rx_priv)).clk_id = ((default_clk_id) as u16);
        (*(rx_priv)).default_clk_id = ((default_clk_id) as u16);
        (ops).clk_id_req = (*(rx_priv)).clk_id;
        (ops).default_clk_id = ((default_clk_id) as u16);
        hifi_fir_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"rx_mclk2_2x_clk\0".as_ptr()) as *const u8));
        if __kforge_is_err(((hifi_fir_clk) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err(((hifi_fir_clk) as *const core::ffi::c_void))) as i32);
            {  };
            hifi_fir_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        }
        (*(rx_priv)).hifi_fir_clk = hifi_fir_clk;
        (*(rx_priv)).is_aux_hpf_on = (1 as i32);
        dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((rx_priv) as *mut core::ffi::c_void));
        {
            __mutex_init((((&raw mut (*(rx_priv)).mclk_lock)) as *mut mutex), ((b"&rx_priv->mclk_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
        }
        {
            __mutex_init((((&raw mut (*(rx_priv)).swr_clk_lock)) as *mut mutex), ((b"&rx_priv->swr_clk_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
        }
        lpass_cdc_rx_macro_init_ops((((&raw mut (ops))) as *mut macro_ops), rx_io_base);
        ret = lpass_cdc_register_macro((((&raw mut (*(pdev)).dev)) as *mut device), (((1 as i32)) as u16), (((&raw mut (ops))) as *mut macro_ops));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: register macro failed\n\0".as_ptr()) as *const u8), ((b"lpass_cdc_rx_macro_probe\0".as_ptr()) as *const u8));
 };
            break '__lbl_err_reg_macro;
        }
        pm_runtime_set_autosuspend_delay((((&raw mut (*(pdev)).dev)) as *mut device), (50 as i32));
        pm_runtime_use_autosuspend((((&raw mut (*(pdev)).dev)) as *mut device));
        pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
        pm_suspend_ignore_children((((&raw mut (*(pdev)).dev)) as *mut device), ((1 as i32)) != 0);
        pm_runtime_enable((((&raw mut (*(pdev)).dev)) as *mut device));
        schedule_work((((&raw mut (*(rx_priv)).lpass_cdc_rx_macro_add_child_devices_work)) as *mut work_struct));
        return (0 as i32);
    } // label: err_reg_macro
    mutex_destroy((((&raw mut (*(rx_priv)).mclk_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(rx_priv)).swr_clk_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 4862
unsafe extern "C" fn lpass_cdc_rx_macro_remove(mut pdev: *mut platform_device) {
    let mut rx_priv: *mut lpass_cdc_rx_macro_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_cdc_rx_macro_priv);
    let mut count: u16 = (0 as u16);
    rx_priv = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut lpass_cdc_rx_macro_priv);
    if (!(!(rx_priv).is_null())) {
        return;
    }
    {
        count = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((((((count) as i32)) < ((*(rx_priv)).child_count))) && (((((count) as i32)) < ((3 as i32)))))) { break '__kf_loop_1; }
            platform_device_unregister((*((((&raw mut (*(rx_priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset((count) as isize)));
        }
    }
    pm_runtime_disable((((&raw mut (*(pdev)).dev)) as *mut device));
    pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
    lpass_cdc_unregister_macro((((&raw mut (*(pdev)).dev)) as *mut device), (((1 as i32)) as u16));
    mutex_destroy((((&raw mut (*(rx_priv)).mclk_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(rx_priv)).swr_clk_lock)) as *mut mutex));
    kfree((((*(rx_priv)).swr_ctrl_data) as *const core::ffi::c_void));
}

// source line 46
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn lpass_cdc_rx_macro_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (lpass_cdc_rx_macro_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"lpass_cdc_rx_macro_dlkm\0".as_ptr()) as *const u8));
}

// source line 54
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn lpass_cdc_rx_macro_driver_exit() {
    platform_driver_unregister((((&raw mut (lpass_cdc_rx_macro_driver))) as *mut platform_driver));
}

