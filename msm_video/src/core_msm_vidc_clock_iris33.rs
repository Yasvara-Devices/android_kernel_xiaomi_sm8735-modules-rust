// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_clock_iris33
// Source: qcom/opensource/video-driver/driver/variant/iris33/src/msm_vidc_clock_iris33.c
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
    pub static mut codec_encoder_gop_complexity_table_fp: [[u32; 3]; 8] = [[0 as u32; 3]; 8];
    pub static mut codec_mbspersession_iris33: u32 = 0 as u32;
    pub static mut input_bitrate_fp: u32 = 0 as u32;
    pub static mut frequency_table_iris33: [[u32; 6]; 2] = unsafe { { let mut __init: [[u32; 6]; 2] = core::mem::zeroed();
__init[0][0] = (((533 as i32)) as u32);
__init[0][1] = (((480 as i32)) as u32);
__init[0][2] = (((435 as i32)) as u32);
__init[0][3] = (((380 as i32)) as u32);
__init[0][4] = (((300 as i32)) as u32);
__init[0][5] = (((196 as i32)) as u32);
__init[1][0] = (((840 as i32)) as u32);
__init[1][1] = (((720 as i32)) as u32);
__init[1][2] = (((652 as i32)) as u32);
__init[1][3] = (((570 as i32)) as u32);
__init[1][4] = (((450 as i32)) as u32);
__init[1][5] = (((294 as i32)) as u32);
__init } };
    pub static mut frequency_table_iris33_2p: [[u32; 6]; 2] = unsafe { { let mut __init: [[u32; 6]; 2] = core::mem::zeroed();
__init[0][0] = (((533 as i32)) as u32);
__init[0][1] = (((444 as i32)) as u32);
__init[0][2] = (((366 as i32)) as u32);
__init[0][3] = (((338 as i32)) as u32);
__init[0][4] = (((240 as i32)) as u32);
__init[0][5] = (((192 as i32)) as u32);
__init[1][0] = (((800 as i32)) as u32);
__init[1][1] = (((666 as i32)) as u32);
__init[1][2] = (((549 as i32)) as u32);
__init[1][3] = (((507 as i32)) as u32);
__init[1][4] = (((360 as i32)) as u32);
__init[1][5] = (((288 as i32)) as u32);
__init } };
    pub static decoder_vpp_target_clk_per_mb_iris33: u32 = (((200 as i32)) as u32);
    pub static mut pipe_penalty_iris33: [[u32; 3]; 3] = unsafe { { let mut __init: [[u32; 3]; 3] = core::mem::zeroed();
__init[0][0] = (((1059 as i32)) as u32);
__init[0][1] = (((1059 as i32)) as u32);
__init[0][2] = (((1059 as i32)) as u32);
__init[1][0] = (((1410 as i32)) as u32);
__init[1][1] = (((1248 as i32)) as u32);
__init[1][2] = (((1226 as i32)) as u32);
__init[2][0] = (((2039 as i32)) as u32);
__init[2][1] = (((2464 as i32)) as u32);
__init[2][2] = (((1191 as i32)) as u32);
__init } };
    pub static mut pipe_penalty_iris33_2p: [[u32; 3]; 3] = unsafe { { let mut __init: [[u32; 3]; 3] = core::mem::zeroed();
__init[0][0] = (((1059 as i32)) as u32);
__init[0][1] = (((1059 as i32)) as u32);
__init[0][2] = (((1059 as i32)) as u32);
__init[1][0] = (((1123 as i32)) as u32);
__init[1][1] = (((1079 as i32)) as u32);
__init[1][2] = (((1079 as i32)) as u32);
__init[2][0] = (((1197 as i32)) as u32);
__init[2][1] = (((1287 as i32)) as u32);
__init[2][2] = (((1051 as i32)) as u32);
__init } };
    pub static mut bitrate_table_iris33_2stage_fp: [[u32; 10]; 5] = unsafe { { let mut __init: [[u32; 10]; 5] = core::mem::zeroed();
__init[0][0] = (0 as u32);
__init[0][1] = (((220 as i32)) as u32);
__init[0][2] = (((220 as i32)) as u32);
__init[0][3] = (((220 as i32)) as u32);
__init[0][4] = (((220 as i32)) as u32);
__init[0][5] = (((220 as i32)) as u32);
__init[0][6] = (((220 as i32)) as u32);
__init[0][7] = (((220 as i32)) as u32);
__init[0][8] = (((220 as i32)) as u32);
__init[0][9] = (((220 as i32)) as u32);
__init[1][0] = (0 as u32);
__init[1][1] = (((140 as i32)) as u32);
__init[1][2] = (((150 as i32)) as u32);
__init[1][3] = (((160 as i32)) as u32);
__init[1][4] = (((175 as i32)) as u32);
__init[1][5] = (((190 as i32)) as u32);
__init[1][6] = (((190 as i32)) as u32);
__init[1][7] = (((190 as i32)) as u32);
__init[1][8] = (((190 as i32)) as u32);
__init[1][9] = (((190 as i32)) as u32);
__init[2][0] = (((90 as i32)) as u32);
__init[2][1] = (((140 as i32)) as u32);
__init[2][2] = (((160 as i32)) as u32);
__init[2][3] = (((180 as i32)) as u32);
__init[2][4] = (((190 as i32)) as u32);
__init[2][5] = (((200 as i32)) as u32);
__init[2][6] = (((200 as i32)) as u32);
__init[2][7] = (((200 as i32)) as u32);
__init[2][8] = (((200 as i32)) as u32);
__init[2][9] = (((200 as i32)) as u32);
__init[3][0] = (((90 as i32)) as u32);
__init[3][1] = (((90 as i32)) as u32);
__init[3][2] = (((90 as i32)) as u32);
__init[3][3] = (((90 as i32)) as u32);
__init[3][4] = (((90 as i32)) as u32);
__init[3][5] = (((90 as i32)) as u32);
__init[3][6] = (((90 as i32)) as u32);
__init[3][7] = (((90 as i32)) as u32);
__init[3][8] = (((90 as i32)) as u32);
__init[3][9] = (((90 as i32)) as u32);
__init[4][0] = (((130 as i32)) as u32);
__init[4][1] = (((130 as i32)) as u32);
__init[4][2] = (((120 as i32)) as u32);
__init[4][3] = (((120 as i32)) as u32);
__init[4][4] = (((120 as i32)) as u32);
__init[4][5] = (((120 as i32)) as u32);
__init[4][6] = (((120 as i32)) as u32);
__init[4][7] = (((120 as i32)) as u32);
__init[4][8] = (((120 as i32)) as u32);
__init[4][9] = (((120 as i32)) as u32);
__init } };
    pub static mut bitrate_table_iris33_2p_2stage_fp: [[u32; 10]; 5] = unsafe { { let mut __init: [[u32; 10]; 5] = core::mem::zeroed();
__init[0][0] = (0 as u32);
__init[0][1] = (((220 as i32)) as u32);
__init[0][2] = (((220 as i32)) as u32);
__init[0][3] = (((220 as i32)) as u32);
__init[0][4] = (((220 as i32)) as u32);
__init[0][5] = (((220 as i32)) as u32);
__init[0][6] = (((220 as i32)) as u32);
__init[0][7] = (((220 as i32)) as u32);
__init[0][8] = (((220 as i32)) as u32);
__init[0][9] = (((220 as i32)) as u32);
__init[1][0] = (0 as u32);
__init[1][1] = (((140 as i32)) as u32);
__init[1][2] = (((150 as i32)) as u32);
__init[1][3] = (((160 as i32)) as u32);
__init[1][4] = (((160 as i32)) as u32);
__init[1][5] = (((160 as i32)) as u32);
__init[1][6] = (((160 as i32)) as u32);
__init[1][7] = (((160 as i32)) as u32);
__init[1][8] = (((160 as i32)) as u32);
__init[1][9] = (((160 as i32)) as u32);
__init[2][0] = (((90 as i32)) as u32);
__init[2][1] = (((140 as i32)) as u32);
__init[2][2] = (((160 as i32)) as u32);
__init[2][3] = (((160 as i32)) as u32);
__init[2][4] = (((160 as i32)) as u32);
__init[2][5] = (((160 as i32)) as u32);
__init[2][6] = (((160 as i32)) as u32);
__init[2][7] = (((160 as i32)) as u32);
__init[2][8] = (((160 as i32)) as u32);
__init[2][9] = (((160 as i32)) as u32);
__init[3][0] = (((90 as i32)) as u32);
__init[3][1] = (((90 as i32)) as u32);
__init[3][2] = (((90 as i32)) as u32);
__init[3][3] = (((90 as i32)) as u32);
__init[3][4] = (((90 as i32)) as u32);
__init[3][5] = (((90 as i32)) as u32);
__init[3][6] = (((90 as i32)) as u32);
__init[3][7] = (((90 as i32)) as u32);
__init[3][8] = (((90 as i32)) as u32);
__init[3][9] = (((90 as i32)) as u32);
__init[4][0] = (((130 as i32)) as u32);
__init[4][1] = (((130 as i32)) as u32);
__init[4][2] = (((120 as i32)) as u32);
__init[4][3] = (((120 as i32)) as u32);
__init[4][4] = (((120 as i32)) as u32);
__init[4][5] = (((120 as i32)) as u32);
__init[4][6] = (((120 as i32)) as u32);
__init[4][7] = (((120 as i32)) as u32);
__init[4][8] = (((120 as i32)) as u32);
__init[4][9] = (((120 as i32)) as u32);
__init } };
    pub static mut bitrate_table_iris33_1stage_fp: [[u32; 10]; 5] = unsafe { { let mut __init: [[u32; 10]; 5] = core::mem::zeroed();
__init[0][0] = (0 as u32);
__init[0][1] = (((220 as i32)) as u32);
__init[0][2] = (((220 as i32)) as u32);
__init[0][3] = (((220 as i32)) as u32);
__init[0][4] = (((220 as i32)) as u32);
__init[0][5] = (((220 as i32)) as u32);
__init[0][6] = (((220 as i32)) as u32);
__init[0][7] = (((220 as i32)) as u32);
__init[0][8] = (((220 as i32)) as u32);
__init[0][9] = (((220 as i32)) as u32);
__init[1][0] = (0 as u32);
__init[1][1] = (((110 as i32)) as u32);
__init[1][2] = (((150 as i32)) as u32);
__init[1][3] = (((150 as i32)) as u32);
__init[1][4] = (((150 as i32)) as u32);
__init[1][5] = (((150 as i32)) as u32);
__init[1][6] = (((150 as i32)) as u32);
__init[1][7] = (((150 as i32)) as u32);
__init[1][8] = (((150 as i32)) as u32);
__init[1][9] = (((150 as i32)) as u32);
__init[2][0] = (0 as u32);
__init[2][1] = (((140 as i32)) as u32);
__init[2][2] = (((150 as i32)) as u32);
__init[2][3] = (((150 as i32)) as u32);
__init[2][4] = (((150 as i32)) as u32);
__init[2][5] = (((150 as i32)) as u32);
__init[2][6] = (((150 as i32)) as u32);
__init[2][7] = (((150 as i32)) as u32);
__init[2][8] = (((150 as i32)) as u32);
__init[2][9] = (((150 as i32)) as u32);
__init[3][0] = (0 as u32);
__init[3][1] = (((70 as i32)) as u32);
__init[3][2] = (((70 as i32)) as u32);
__init[3][3] = (((70 as i32)) as u32);
__init[3][4] = (((70 as i32)) as u32);
__init[3][5] = (((70 as i32)) as u32);
__init[3][6] = (((70 as i32)) as u32);
__init[3][7] = (((70 as i32)) as u32);
__init[3][8] = (((70 as i32)) as u32);
__init[3][9] = (((70 as i32)) as u32);
__init[4][0] = (0 as u32);
__init[4][1] = (((100 as i32)) as u32);
__init[4][2] = (((100 as i32)) as u32);
__init[4][3] = (((100 as i32)) as u32);
__init[4][4] = (((100 as i32)) as u32);
__init[4][5] = (((100 as i32)) as u32);
__init[4][6] = (((100 as i32)) as u32);
__init[4][7] = (((100 as i32)) as u32);
__init[4][8] = (((100 as i32)) as u32);
__init[4][9] = (((100 as i32)) as u32);
__init } };
    pub static fp_pixel_count_bar0: u32 = (((1990656000 as i32)) as u32);
    pub static fp_pixel_count_bar1: u32 = (((1990656000 as i32)) as u32);
    pub static fp_pixel_count_bar2: u32 = (((1492992000 as i32)) as u32);
    pub static fp_pixel_count_bar3: u32 = (((995328000 as i32)) as u32);
    pub static fp_pixel_count_bar4: u32 = (((746496000 as i32)) as u32);
    pub static fp_pixel_count_bar5: u32 = (((497664000 as i32)) as u32);
    pub static fp_pixel_count_bar6: u32 = (((248832000 as i32)) as u32);
    pub static fp_pixel_count_bar7: u32 = (((124416000 as i32)) as u32);
    pub static fp_pixel_count_bar8: u32 = (((62208000 as i32)) as u32);
    pub static fp_pixel_count_bar9: u32 = (((27648000 as i32)) as u32);
}
use __globals::codec_encoder_gop_complexity_table_fp;
use __globals::codec_mbspersession_iris33;
use __globals::input_bitrate_fp;
use __globals::frequency_table_iris33;
use __globals::frequency_table_iris33_2p;
use __globals::decoder_vpp_target_clk_per_mb_iris33;
use __globals::pipe_penalty_iris33;
use __globals::pipe_penalty_iris33_2p;
use __globals::bitrate_table_iris33_2stage_fp;
use __globals::bitrate_table_iris33_2p_2stage_fp;
use __globals::bitrate_table_iris33_1stage_fp;
use __globals::fp_pixel_count_bar0;
use __globals::fp_pixel_count_bar1;
use __globals::fp_pixel_count_bar2;
use __globals::fp_pixel_count_bar3;
use __globals::fp_pixel_count_bar4;
use __globals::fp_pixel_count_bar5;
use __globals::fp_pixel_count_bar6;
use __globals::fp_pixel_count_bar7;
use __globals::fp_pixel_count_bar8;
use __globals::fp_pixel_count_bar9;

// source line 154
unsafe extern "C" fn calculate_number_mbs_iris33(mut width: u32, mut height: u32, mut lcu_size: u32) -> u32 {
    let mut mbs_width: u32 = (if ({ let __a: u32 = width; let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 { (({ let __a: u32 = width; let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32))) } else { { let __a: u32 = width; let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } });
    let mut mbs_height: u32 = (if ({ let __a: u32 = height; let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 { (({ let __a: u32 = height; let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32))) } else { { let __a: u32 = height; let __b: u32 = lcu_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } });
    return ((((((mbs_width).wrapping_mul(mbs_height))).wrapping_mul({ let __a: u32 = lcu_size; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_mul({ let __a: u32 = lcu_size; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
}

// source line 165
unsafe extern "C" fn initialize_encoder_complexity_table() -> i32 {
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((70000 as i32)) as u32);
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((10000 as i32)) as u32);
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul((((150 as i32)) as u32)))).wrapping_add((((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_mul((((100 as i32)) as u32)))));
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_add((((((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))))).wrapping_sub((((1 as i32)) as u32)))));
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = { let __a: u32 = (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)); let __b: u32 = (((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((3 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((30000 as i32)) as u32);
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((10000 as i32)) as u32);
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul((((150 as i32)) as u32)))).wrapping_add((((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_mul((((100 as i32)) as u32)))));
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_add((((((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))))).wrapping_sub((((1 as i32)) as u32)))));
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = { let __a: u32 = (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)); let __b: u32 = (((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((2 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((10000 as i32)) as u32);
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((10000 as i32)) as u32);
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul((((150 as i32)) as u32)))).wrapping_add((((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_mul((((100 as i32)) as u32)))));
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_add((((((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))))).wrapping_sub((((1 as i32)) as u32)))));
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = { let __a: u32 = (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)); let __b: u32 = (((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul((((150 as i32)) as u32)))).wrapping_add((((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_mul((((100 as i32)) as u32)))));
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_add((((((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))))).wrapping_sub((((1 as i32)) as u32)))));
    (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = { let __a: u32 = (*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)); let __b: u32 = (((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    return (0 as i32);
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_bitrate_entry_iris33(mut pixle_count: u32) -> u32 {
    let mut bitrate_entry: u32 = (0 as u32);
    if ((pixle_count) >= (fp_pixel_count_bar1)) {
        bitrate_entry = (((1 as i32)) as u32);
    } else {
        if ((pixle_count) >= (fp_pixel_count_bar2)) {
            bitrate_entry = (((2 as i32)) as u32);
        } else {
            if ((pixle_count) >= (fp_pixel_count_bar3)) {
                bitrate_entry = (((3 as i32)) as u32);
            } else {
                if ((pixle_count) >= (fp_pixel_count_bar4)) {
                    bitrate_entry = (((4 as i32)) as u32);
                } else {
                    if ((pixle_count) >= (fp_pixel_count_bar5)) {
                        bitrate_entry = (((5 as i32)) as u32);
                    } else {
                        if ((pixle_count) >= (fp_pixel_count_bar6)) {
                            bitrate_entry = (((6 as i32)) as u32);
                        } else {
                            if ((pixle_count) >= (fp_pixel_count_bar7)) {
                                bitrate_entry = (((7 as i32)) as u32);
                            } else {
                                if ((pixle_count) >= (fp_pixel_count_bar8)) {
                                    bitrate_entry = (((8 as i32)) as u32);
                                } else {
                                    if ((pixle_count) >= (fp_pixel_count_bar9)) {
                                        bitrate_entry = (((9 as i32)) as u32);
                                    } else {
                                        bitrate_entry = (((9 as i32)) as u32);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return bitrate_entry;
}

// source line 323
unsafe extern "C" fn calculate_vsp_min_freq(mut codec_input: api_calculation_input, mut codec_output: *mut api_calculation_freq_output) -> i32 {
    let mut frequency_table_value: *mut [u32; 6] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [u32; 6]);
    let mut bitrate_table_2stage_value: *mut [u32; 10] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [u32; 10]);
    let mut vsp_hw_min_frequency: u32 = (0 as u32);
    let mut fw_sw_vsp_offset: u32 = (((1055 as i32)) as u32);
    let mut codec: u32 = (codec_input).codec;
    let mut pixle_count: u32 = (((((codec_input).frame_width).wrapping_mul((codec_input).frame_height))).wrapping_mul((codec_input).frame_rate));
    let mut bitrate_entry: u8 = ((get_bitrate_entry_iris33(pixle_count)) as u8);
    input_bitrate_fp = { let __a: u32 = (((((codec_input).bitrate_mbps).wrapping_mul((((100 as i32)) as u32)))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (((codec_input).vpu_ver) == ((((1 as i32)) as u32))) {
        frequency_table_value = (((&raw mut (frequency_table_iris33))) as *mut [u32; 6]);
        bitrate_table_2stage_value = (((&raw mut (bitrate_table_iris33_2stage_fp))) as *mut [u32; 10]);
    } else {
        if (((codec_input).vpu_ver) == ((((2 as i32)) as u32))) {
            frequency_table_value = (((&raw mut (frequency_table_iris33_2p))) as *mut [u32; 6]);
            bitrate_table_2stage_value = (((&raw mut (bitrate_table_iris33_2p_2stage_fp))) as *mut [u32; 10]);
        }
    }
    if ((((pixle_count) >= (fp_pixel_count_bar0))) && ((((codec_input).hierachical_layer) != ((0 as u32))))) {
        vsp_hw_min_frequency = (((((*(((((frequency_table_value).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_mul(input_bitrate_fp))).wrapping_mul((((1000 as i32)) as u32)));
        if (((codec_input).codec) == ((((4 as i32)) as u32))) {
            vsp_hw_min_frequency = (((((*(((((frequency_table_value).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_mul(input_bitrate_fp))).wrapping_mul((((1000 as i32)) as u32)));
        }
        if (((((codec_input).codec) == ((((1 as i32)) as u32)))) || ((((codec_input).codec) == ((0 as u32))))) {
            vsp_hw_min_frequency = (((((*(((((frequency_table_value).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add(((fw_sw_vsp_offset).wrapping_sub((((1 as i32)) as u32)))));
            vsp_hw_min_frequency = { let __a: u32 = ((((vsp_hw_min_frequency).wrapping_add(fw_sw_vsp_offset))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = fw_sw_vsp_offset; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        } else {
            if (((codec_input).vsp_vpp_mode) == ((((2 as i32)) as u32))) {
                vsp_hw_min_frequency = ((vsp_hw_min_frequency).wrapping_add((((((*(((((bitrate_table_2stage_value).wrapping_offset((codec) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul(fw_sw_vsp_offset))).wrapping_sub((((1 as i32)) as u32)))));
                vsp_hw_min_frequency = { let __a: u32 = ((((vsp_hw_min_frequency).wrapping_add((((*(((((bitrate_table_2stage_value).wrapping_offset((codec) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul(fw_sw_vsp_offset))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((*(((((bitrate_table_2stage_value).wrapping_offset((codec) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul(fw_sw_vsp_offset)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            } else {
                vsp_hw_min_frequency = ((vsp_hw_min_frequency).wrapping_add((((((*((((((((&raw mut (bitrate_table_iris33_1stage_fp))) as *mut [u32; 10])).wrapping_offset((codec) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul(fw_sw_vsp_offset))).wrapping_sub((((1 as i32)) as u32)))));
                vsp_hw_min_frequency = { let __a: u32 = ((((vsp_hw_min_frequency).wrapping_add((((*((((((((&raw mut (bitrate_table_iris33_1stage_fp))) as *mut [u32; 10])).wrapping_offset((codec) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul(fw_sw_vsp_offset))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((*((((((((&raw mut (bitrate_table_iris33_1stage_fp))) as *mut [u32; 10])).wrapping_offset((codec) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_mul(fw_sw_vsp_offset)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
        }
    } else {
        vsp_hw_min_frequency = (((((*(((((frequency_table_value).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_mul(input_bitrate_fp))).wrapping_mul((((1000 as i32)) as u32)));
        if (((((codec_input).codec) == ((((4 as i32)) as u32)))) && (((((bitrate_entry) as i32)) == ((1 as i32))))) {
            vsp_hw_min_frequency = (((((*(((((frequency_table_value).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_mul(input_bitrate_fp))).wrapping_mul((((1000 as i32)) as u32)));
        }
        if (((codec_input).vsp_vpp_mode) == ((((2 as i32)) as u32))) {
            vsp_hw_min_frequency = ((vsp_hw_min_frequency).wrapping_add((((((*(((((bitrate_table_2stage_value).wrapping_offset((codec) as isize))) as *mut u32)).wrapping_offset((bitrate_entry) as isize))).wrapping_mul(fw_sw_vsp_offset))).wrapping_sub((((1 as i32)) as u32)))));
            vsp_hw_min_frequency = { let __a: u32 = ((((vsp_hw_min_frequency).wrapping_add((((*(((((bitrate_table_2stage_value).wrapping_offset((codec) as isize))) as *mut u32)).wrapping_offset((bitrate_entry) as isize))).wrapping_mul(fw_sw_vsp_offset))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((*(((((bitrate_table_2stage_value).wrapping_offset((codec) as isize))) as *mut u32)).wrapping_offset((bitrate_entry) as isize))).wrapping_mul(fw_sw_vsp_offset)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        } else {
            vsp_hw_min_frequency = ((vsp_hw_min_frequency).wrapping_add((((((*((((((((&raw mut (bitrate_table_iris33_1stage_fp))) as *mut [u32; 10])).wrapping_offset((codec) as isize))) as *mut u32)).wrapping_offset((bitrate_entry) as isize))).wrapping_mul(fw_sw_vsp_offset))).wrapping_sub((((1 as i32)) as u32)))));
            vsp_hw_min_frequency = { let __a: u32 = ((((vsp_hw_min_frequency).wrapping_add((((*((((((((&raw mut (bitrate_table_iris33_1stage_fp))) as *mut [u32; 10])).wrapping_offset((codec) as isize))) as *mut u32)).wrapping_offset((bitrate_entry) as isize))).wrapping_mul(fw_sw_vsp_offset))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((*((((((((&raw mut (bitrate_table_iris33_1stage_fp))) as *mut [u32; 10])).wrapping_offset((codec) as isize))) as *mut u32)).wrapping_offset((bitrate_entry) as isize))).wrapping_mul(fw_sw_vsp_offset)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
    }
    (*(codec_output)).vsp_min_freq = vsp_hw_min_frequency;
    return (0 as i32);
}

// source line 433
unsafe extern "C" fn calculate_pipe_penalty(mut codec_input: api_calculation_input) -> u32 {
    let mut pipe_penalty_codec: u32 = (0 as u32);
    let mut avid_commercial_content: u8 = (0 as u8);
    let mut pixel_count: u32 = (0 as u32);
    let mut pipe_penalty_value: *mut [u32; 3] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut [u32; 3]);
    if (((codec_input).vpu_ver) == ((((1 as i32)) as u32))) {
        pipe_penalty_value = (((&raw mut (pipe_penalty_iris33))) as *mut [u32; 3]);
    } else {
        if (((codec_input).vpu_ver) == ((((2 as i32)) as u32))) {
            pipe_penalty_value = (((&raw mut (pipe_penalty_iris33_2p))) as *mut [u32; 3]);
        }
    }
    if (((codec_input).decoder_or_encoder) == ((((2 as i32)) as u32))) {
        pipe_penalty_codec = (*(((((pipe_penalty_value).wrapping_offset(((0 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        avid_commercial_content = (((codec_input).av1d_commer_tile_enable) as u8);
        if (((codec_input).codec) == ((((4 as i32)) as u32))) {
            pixel_count = (((codec_input).frame_width).wrapping_mul((codec_input).frame_height));
            if ((pixel_count) <= ((((2073600 as i32)) as u32))) {
                pipe_penalty_codec = (*(((((pipe_penalty_value).wrapping_offset((((((avid_commercial_content) as i32)).wrapping_add((1 as i32)))) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            } else {
                if ((pixel_count) < ((((8294400 as i32)) as u32))) {
                    pipe_penalty_codec = { let __a: u32 = (((*(((((pipe_penalty_value).wrapping_offset((((((avid_commercial_content) as i32)).wrapping_add((1 as i32)))) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((*(((((pipe_penalty_value).wrapping_offset((((((avid_commercial_content) as i32)).wrapping_add((1 as i32)))) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                } else {
                    if ((((((pixel_count) == ((((8294400 as i32)) as u32)))) || (((pixel_count) == ((((8847360 as i32)) as u32)))))) || (((pixel_count) == ((((9437184 as i32)) as u32))))) {
                        pipe_penalty_codec = (*(((((pipe_penalty_value).wrapping_offset((((((avid_commercial_content) as i32)).wrapping_add((1 as i32)))) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                    } else {
                        if ((pixel_count) < ((((33177600 as i32)) as u32))) {
                            pipe_penalty_codec = { let __a: u32 = (((*(((((pipe_penalty_value).wrapping_offset((((((avid_commercial_content) as i32)).wrapping_add((1 as i32)))) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add((*(((((pipe_penalty_value).wrapping_offset((((((avid_commercial_content) as i32)).wrapping_add((1 as i32)))) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                        } else {
                            pipe_penalty_codec = (*(((((pipe_penalty_value).wrapping_offset((((((avid_commercial_content) as i32)).wrapping_add((1 as i32)))) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
                        }
                    }
                }
            }
        }
    } else {
        pipe_penalty_codec = (((101 as i32)) as u32);
    }
    return pipe_penalty_codec;
}

// source line 477
unsafe extern "C" fn calculate_vpp_min_freq(mut codec_input: api_calculation_input, mut codec_output: *mut api_calculation_freq_output) -> i32 {
    let mut vpp_hw_min_frequency: u32 = (0 as u32);
    let mut fmin: u32 = (0 as u32);
    let mut tensilica_min_frequency: u32 = (0 as u32);
    let mut decoder_vsp_fw_overhead: u32 = (((105 as i32)) as u32);
    let mut vsp_hw_min_frequency: u32 = (*(codec_output)).vsp_min_freq;
    let mut pipe_penalty_codec: u32 = (0 as u32);
    let mut fmin_fwoverhead105: u32 = (0 as u32);
    let mut fmin_measured_fwoverhead: u32 = (0 as u32);
    let mut lpmode_uhd_cycle_permb: u32 = (0 as u32);
    let mut hqmode1080p_cycle_permb: u32 = (0 as u32);
    let mut encoder_vpp_target_clk_per_mb: u32 = (0 as u32);
    let mut decoder_vpp_fw_overhead: u32 = (0 as u32);
    codec_mbspersession_iris33 = ((calculate_number_mbs_iris33((codec_input).frame_width, (codec_input).frame_height, (codec_input).lcu_size)).wrapping_mul((codec_input).frame_rate));
    if (((codec_input).decoder_or_encoder) == ((((2 as i32)) as u32))) {
        vpp_hw_min_frequency = { let __a: u32 = ((((((decoder_vpp_target_clk_per_mb_iris33).wrapping_mul(codec_mbspersession_iris33))).wrapping_add((codec_input).pipe_num))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (codec_input).pipe_num; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        vpp_hw_min_frequency = { let __a: u32 = ((vpp_hw_min_frequency).wrapping_add((((99999 as i32)) as u32))); let __b: u32 = (((1000000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        if (((codec_input).pipe_num) > ((((1 as i32)) as u32))) {
            pipe_penalty_codec = calculate_pipe_penalty(codec_input);
            vpp_hw_min_frequency = { let __a: u32 = ((((vpp_hw_min_frequency).wrapping_mul(pipe_penalty_codec))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        if (((codec_input).codec) == ((((4 as i32)) as u32))) {
            decoder_vpp_fw_overhead = (((120000 as i32)) as u32);
        } else {
            decoder_vpp_fw_overhead = (((90000 as i32)) as u32);
        }
        if (((codec_input).vsp_vpp_mode) == ((((2 as i32)) as u32))) {
            decoder_vpp_fw_overhead = { let __a: u32 = ((((((((decoder_vpp_fw_overhead).wrapping_mul((((10 as i32)) as u32)))).wrapping_mul((codec_input).frame_rate))).wrapping_add((((15 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((15 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            decoder_vpp_fw_overhead = { let __a: u32 = ((((((decoder_vpp_fw_overhead).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add({ let __a: u32 = ((codec_mbspersession_iris33).wrapping_mul(decoder_vpp_target_clk_per_mb_iris33)); let __b: u32 = (codec_input).pipe_num; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = { let __a: u32 = ((codec_mbspersession_iris33).wrapping_mul(decoder_vpp_target_clk_per_mb_iris33)); let __b: u32 = (codec_input).pipe_num; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            { let __old = decoder_vpp_fw_overhead; let __nv = __old.wrapping_add((((1000 as i32)) as u32)); decoder_vpp_fw_overhead = __nv; __nv };
            decoder_vpp_fw_overhead = (if ((decoder_vpp_fw_overhead) < ((((1050 as i32)) as u32))) { (((1050 as i32)) as u32) } else { decoder_vpp_fw_overhead });
            if (((((codec_input).linear_opb) == ((((1 as i32)) as u32)))) && ((((codec_input).bitdepth) == ((((10 as i32)) as u32))))) {
                decoder_vpp_fw_overhead = (((((((1200 as i32)) as u32)).wrapping_add(decoder_vpp_fw_overhead))).wrapping_sub((((1000 as i32)) as u32)));
            }
            vpp_hw_min_frequency = { let __a: u32 = ((((vpp_hw_min_frequency).wrapping_mul(decoder_vpp_fw_overhead))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            vsp_hw_min_frequency = { let __a: u32 = ((((vsp_hw_min_frequency).wrapping_mul(decoder_vsp_fw_overhead))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            fmin = (if ((vpp_hw_min_frequency) > (vsp_hw_min_frequency)) { vpp_hw_min_frequency } else { vsp_hw_min_frequency });
        } else {
            if (((((codec_input).linear_opb) == ((((1 as i32)) as u32)))) && ((((codec_input).bitdepth) == ((((10 as i32)) as u32))))) {
                vpp_hw_min_frequency = { let __a: u32 = ((((vpp_hw_min_frequency).wrapping_mul((((1200 as i32)) as u32)))).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            }
            fmin = (if ((vpp_hw_min_frequency) > (vsp_hw_min_frequency)) { vpp_hw_min_frequency } else { vsp_hw_min_frequency });
            fmin_fwoverhead105 = { let __a: u32 = ((((fmin).wrapping_mul((((105 as i32)) as u32)))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            fmin_measured_fwoverhead = ((fmin).wrapping_add({ let __a: u32 = (({ let __a: u32 = (({ let __a: u32 = (((((((((93000 as i32)) as u32)).wrapping_mul((codec_input).frame_rate))).wrapping_mul((((10 as i32)) as u32)))).wrapping_add((((14 as i32)) as u32))); let __b: u32 = (((15 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
            fmin = (if ((fmin_fwoverhead105) > (fmin_measured_fwoverhead)) { fmin_fwoverhead105 } else { fmin_measured_fwoverhead });
        }
        tensilica_min_frequency = (((326389 as i32)) as u32);
        tensilica_min_frequency = { let __a: u32 = ((tensilica_min_frequency).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        tensilica_min_frequency = ((tensilica_min_frequency).wrapping_mul((codec_input).frame_rate));
        tensilica_min_frequency = { let __a: u32 = ((tensilica_min_frequency).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        fmin = (if ((tensilica_min_frequency) > (fmin)) { tensilica_min_frequency } else { fmin });
    } else {
        let mut hq_mode: u8 = (0 as u8);
        if (((codec_input).pipe_num) > ((((1 as i32)) as u32))) {
            if (((((codec_input).frame_width).wrapping_mul((codec_input).frame_height))) <= ((((2073600 as i32)) as u32))) {
                if (((((((codec_input).frame_width).wrapping_mul((codec_input).frame_height))).wrapping_mul((codec_input).frame_rate))) <= ((((124416000 as i32)) as u32))) {
                    hq_mode = (((1 as i32)) as u8);
                }
            }
        }
        (*(codec_output)).enc_hqmode = ((hq_mode) as u32);
        initialize_encoder_complexity_table();
        lpmode_uhd_cycle_permb = { let __a: u32 = (((((((320 as i32)) as u32)).wrapping_mul((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((codec_input).hierachical_layer) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        if (((((((codec_input).frame_width) == ((((1920 as i32)) as u32)))) && ((((((codec_input).frame_height) == ((((1080 as i32)) as u32)))) || ((((codec_input).frame_height) == ((((1088 as i32)) as u32)))))))) && ((((codec_input).frame_rate) >= ((((480 as i32)) as u32))))) {
            lpmode_uhd_cycle_permb = { let __a: u32 = (((((((360 as i32)) as u32)).wrapping_mul((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((codec_input).hierachical_layer) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        if (((((((codec_input).frame_width) == ((((1280 as i32)) as u32)))) && ((((((codec_input).frame_height) == ((((720 as i32)) as u32)))) || ((((codec_input).frame_height) == ((((768 as i32)) as u32)))))))) && ((((codec_input).frame_rate) >= ((((960 as i32)) as u32))))) {
            lpmode_uhd_cycle_permb = { let __a: u32 = (((((((396 as i32)) as u32)).wrapping_mul((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((codec_input).hierachical_layer) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        hqmode1080p_cycle_permb = { let __a: u32 = (((((((675 as i32)) as u32)).wrapping_mul((*((((((((&raw mut (codec_encoder_gop_complexity_table_fp))) as *mut [u32; 3])).wrapping_offset(((codec_input).hierachical_layer) as isize))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        encoder_vpp_target_clk_per_mb = (if (((hq_mode) as i32)) != 0 { hqmode1080p_cycle_permb } else { lpmode_uhd_cycle_permb });
        vpp_hw_min_frequency = { let __a: u32 = ((((((encoder_vpp_target_clk_per_mb).wrapping_mul(codec_mbspersession_iris33))).wrapping_add((codec_input).pipe_num))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (codec_input).pipe_num; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        vpp_hw_min_frequency = { let __a: u32 = ((vpp_hw_min_frequency).wrapping_add((((99999 as i32)) as u32))); let __b: u32 = (((1000000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        if (((codec_input).pipe_num) > ((((1 as i32)) as u32))) {
            let mut pipe_penalty_codec: u32 = (((101 as i32)) as u32);
            vpp_hw_min_frequency = { let __a: u32 = ((((vpp_hw_min_frequency).wrapping_mul(pipe_penalty_codec))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        if (((codec_input).vsp_vpp_mode) == ((((2 as i32)) as u32))) {
            let mut encoder_vpp_fw_overhead: u64 = (0 as u64);
            encoder_vpp_fw_overhead = (({ let __a: u32 = (((((((((1035000 as i32)) as u32)).wrapping_mul((codec_input).frame_rate))).wrapping_add((((15 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((15 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
            encoder_vpp_fw_overhead = { let __a: u64 = ((((((encoder_vpp_fw_overhead).wrapping_mul((((1000 as i32)) as u64)))).wrapping_add((({ let __a: u32 = ((codec_mbspersession_iris33).wrapping_mul(encoder_vpp_target_clk_per_mb)); let __b: u32 = (codec_input).pipe_num; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (({ let __a: u32 = ((codec_mbspersession_iris33).wrapping_mul(encoder_vpp_target_clk_per_mb)); let __b: u32 = (codec_input).pipe_num; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            { let __old = encoder_vpp_fw_overhead; let __nv = __old.wrapping_add((((1000 as i32)) as u64)); encoder_vpp_fw_overhead = __nv; __nv };
            encoder_vpp_fw_overhead = (if ((encoder_vpp_fw_overhead) < ((((1050 as i32)) as u64))) { (((1050 as i32)) as u64) } else { encoder_vpp_fw_overhead });
            vpp_hw_min_frequency = (({ let __a: u64 = ((((((vpp_hw_min_frequency) as u64)).wrapping_mul(encoder_vpp_fw_overhead))).wrapping_add((((999 as i32)) as u64))); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
            vsp_hw_min_frequency = { let __a: u32 = ((((vsp_hw_min_frequency).wrapping_mul(decoder_vsp_fw_overhead))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            fmin = (if ((vpp_hw_min_frequency) > (vsp_hw_min_frequency)) { vpp_hw_min_frequency } else { vsp_hw_min_frequency });
        } else {
            fmin = (if ((vpp_hw_min_frequency) > (vsp_hw_min_frequency)) { vpp_hw_min_frequency } else { vsp_hw_min_frequency });
            fmin_fwoverhead105 = { let __a: u32 = ((((fmin).wrapping_mul((((105 as i32)) as u32)))).wrapping_add((((99 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            fmin_measured_fwoverhead = ((fmin).wrapping_add({ let __a: u32 = (({ let __a: u32 = (({ let __a: u32 = (((((((((93000 as i32)) as u32)).wrapping_mul((codec_input).frame_rate))).wrapping_mul((((10 as i32)) as u32)))).wrapping_add((((14 as i32)) as u32))); let __b: u32 = (((15 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
            fmin = (if ((fmin_fwoverhead105) > (fmin_measured_fwoverhead)) { fmin_fwoverhead105 } else { fmin_measured_fwoverhead });
        }
        tensilica_min_frequency = (((326389 as i32)) as u32);
        tensilica_min_frequency = { let __a: u32 = ((tensilica_min_frequency).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        tensilica_min_frequency = ((tensilica_min_frequency).wrapping_mul((codec_input).frame_rate));
        tensilica_min_frequency = { let __a: u32 = ((tensilica_min_frequency).wrapping_add((((999 as i32)) as u32))); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        fmin = (if ((tensilica_min_frequency) > (fmin)) { tensilica_min_frequency } else { fmin });
    }
    (*(codec_output)).vpp_min_freq = vpp_hw_min_frequency;
    (*(codec_output)).vsp_min_freq = vsp_hw_min_frequency;
    (*(codec_output)).tensilica_min_freq = tensilica_min_frequency;
    (*(codec_output)).hw_min_freq = fmin;
    return (0 as i32);
}

// source line 712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_calculate_frequency_iris33(mut codec_input: api_calculation_input, mut codec_output: *mut api_calculation_freq_output) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = calculate_vsp_min_freq(codec_input, codec_output);
    if (rc) != 0 {
        return rc;
    }
    rc = calculate_vpp_min_freq(codec_input, codec_output);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

