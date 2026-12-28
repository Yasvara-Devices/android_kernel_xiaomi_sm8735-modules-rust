// ===========================================================================
// LAYER 1: Module Core Logic — reg_services_common
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_services_common.c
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
    #[unsafe(no_mangle)]
    pub static mut channel_map: *const chan_map = (core::ptr::null::<core::ffi::c_void>() as *const chan_map);
    #[unsafe(no_mangle)]
    pub static mut g_reg_max_5g_chan_num: u8 = 0 as u8;
    pub static bonded_chan_40mhz_list_freq: [bonded_channel_freq; 43] = unsafe { { let mut __init: [bonded_channel_freq; 43] = core::mem::zeroed();
__init[0].start_freq = (((5180 as i32)) as u16);
__init[0].end_freq = (((5200 as i32)) as u16);
__init[1].start_freq = (((5220 as i32)) as u16);
__init[1].end_freq = (((5240 as i32)) as u16);
__init[2].start_freq = (((5260 as i32)) as u16);
__init[2].end_freq = (((5280 as i32)) as u16);
__init[3].start_freq = (((5300 as i32)) as u16);
__init[3].end_freq = (((5320 as i32)) as u16);
__init[4].start_freq = (((5500 as i32)) as u16);
__init[4].end_freq = (((5520 as i32)) as u16);
__init[5].start_freq = (((5540 as i32)) as u16);
__init[5].end_freq = (((5560 as i32)) as u16);
__init[6].start_freq = (((5580 as i32)) as u16);
__init[6].end_freq = (((5600 as i32)) as u16);
__init[7].start_freq = (((5620 as i32)) as u16);
__init[7].end_freq = (((5640 as i32)) as u16);
__init[8].start_freq = (((5660 as i32)) as u16);
__init[8].end_freq = (((5680 as i32)) as u16);
__init[9].start_freq = (((5700 as i32)) as u16);
__init[9].end_freq = (((5720 as i32)) as u16);
__init[10].start_freq = (((5745 as i32)) as u16);
__init[10].end_freq = (((5765 as i32)) as u16);
__init[11].start_freq = (((5785 as i32)) as u16);
__init[11].end_freq = (((5805 as i32)) as u16);
__init[12].start_freq = (((5825 as i32)) as u16);
__init[12].end_freq = (((5845 as i32)) as u16);
__init[13].start_freq = (((5865 as i32)) as u16);
__init[13].end_freq = (((5885 as i32)) as u16);
__init[14].start_freq = (((5955 as i32)) as u16);
__init[14].end_freq = (((5975 as i32)) as u16);
__init[15].start_freq = (((5995 as i32)) as u16);
__init[15].end_freq = (((6015 as i32)) as u16);
__init[16].start_freq = (((6035 as i32)) as u16);
__init[16].end_freq = (((6055 as i32)) as u16);
__init[17].start_freq = (((6075 as i32)) as u16);
__init[17].end_freq = (((6095 as i32)) as u16);
__init[18].start_freq = (((6115 as i32)) as u16);
__init[18].end_freq = (((6135 as i32)) as u16);
__init[19].start_freq = (((6155 as i32)) as u16);
__init[19].end_freq = (((6175 as i32)) as u16);
__init[20].start_freq = (((6195 as i32)) as u16);
__init[20].end_freq = (((6215 as i32)) as u16);
__init[21].start_freq = (((6235 as i32)) as u16);
__init[21].end_freq = (((6255 as i32)) as u16);
__init[22].start_freq = (((6275 as i32)) as u16);
__init[22].end_freq = (((6295 as i32)) as u16);
__init[23].start_freq = (((6315 as i32)) as u16);
__init[23].end_freq = (((6335 as i32)) as u16);
__init[24].start_freq = (((6355 as i32)) as u16);
__init[24].end_freq = (((6375 as i32)) as u16);
__init[25].start_freq = (((6395 as i32)) as u16);
__init[25].end_freq = (((6415 as i32)) as u16);
__init[26].start_freq = (((6435 as i32)) as u16);
__init[26].end_freq = (((6455 as i32)) as u16);
__init[27].start_freq = (((6475 as i32)) as u16);
__init[27].end_freq = (((6495 as i32)) as u16);
__init[28].start_freq = (((6515 as i32)) as u16);
__init[28].end_freq = (((6535 as i32)) as u16);
__init[29].start_freq = (((6555 as i32)) as u16);
__init[29].end_freq = (((6575 as i32)) as u16);
__init[30].start_freq = (((6595 as i32)) as u16);
__init[30].end_freq = (((6615 as i32)) as u16);
__init[31].start_freq = (((6635 as i32)) as u16);
__init[31].end_freq = (((6655 as i32)) as u16);
__init[32].start_freq = (((6675 as i32)) as u16);
__init[32].end_freq = (((6695 as i32)) as u16);
__init[33].start_freq = (((6715 as i32)) as u16);
__init[33].end_freq = (((6735 as i32)) as u16);
__init[34].start_freq = (((6755 as i32)) as u16);
__init[34].end_freq = (((6775 as i32)) as u16);
__init[35].start_freq = (((6795 as i32)) as u16);
__init[35].end_freq = (((6815 as i32)) as u16);
__init[36].start_freq = (((6835 as i32)) as u16);
__init[36].end_freq = (((6855 as i32)) as u16);
__init[37].start_freq = (((6875 as i32)) as u16);
__init[37].end_freq = (((6895 as i32)) as u16);
__init[38].start_freq = (((6915 as i32)) as u16);
__init[38].end_freq = (((6935 as i32)) as u16);
__init[39].start_freq = (((6955 as i32)) as u16);
__init[39].end_freq = (((6975 as i32)) as u16);
__init[40].start_freq = (((6995 as i32)) as u16);
__init[40].end_freq = (((7015 as i32)) as u16);
__init[41].start_freq = (((7035 as i32)) as u16);
__init[41].end_freq = (((7055 as i32)) as u16);
__init[42].start_freq = (((7075 as i32)) as u16);
__init[42].end_freq = (((7095 as i32)) as u16);
__init } };
    pub static bonded_chan_80mhz_list_freq: [bonded_channel_freq; 21] = unsafe { { let mut __init: [bonded_channel_freq; 21] = core::mem::zeroed();
__init[0].start_freq = (((5180 as i32)) as u16);
__init[0].end_freq = (((5240 as i32)) as u16);
__init[1].start_freq = (((5260 as i32)) as u16);
__init[1].end_freq = (((5320 as i32)) as u16);
__init[2].start_freq = (((5500 as i32)) as u16);
__init[2].end_freq = (((5560 as i32)) as u16);
__init[3].start_freq = (((5580 as i32)) as u16);
__init[3].end_freq = (((5640 as i32)) as u16);
__init[4].start_freq = (((5660 as i32)) as u16);
__init[4].end_freq = (((5720 as i32)) as u16);
__init[5].start_freq = (((5745 as i32)) as u16);
__init[5].end_freq = (((5805 as i32)) as u16);
__init[6].start_freq = (((5825 as i32)) as u16);
__init[6].end_freq = (((5885 as i32)) as u16);
__init[7].start_freq = (((5955 as i32)) as u16);
__init[7].end_freq = (((6015 as i32)) as u16);
__init[8].start_freq = (((6035 as i32)) as u16);
__init[8].end_freq = (((6095 as i32)) as u16);
__init[9].start_freq = (((6115 as i32)) as u16);
__init[9].end_freq = (((6175 as i32)) as u16);
__init[10].start_freq = (((6195 as i32)) as u16);
__init[10].end_freq = (((6255 as i32)) as u16);
__init[11].start_freq = (((6275 as i32)) as u16);
__init[11].end_freq = (((6335 as i32)) as u16);
__init[12].start_freq = (((6355 as i32)) as u16);
__init[12].end_freq = (((6415 as i32)) as u16);
__init[13].start_freq = (((6435 as i32)) as u16);
__init[13].end_freq = (((6495 as i32)) as u16);
__init[14].start_freq = (((6515 as i32)) as u16);
__init[14].end_freq = (((6575 as i32)) as u16);
__init[15].start_freq = (((6595 as i32)) as u16);
__init[15].end_freq = (((6655 as i32)) as u16);
__init[16].start_freq = (((6675 as i32)) as u16);
__init[16].end_freq = (((6735 as i32)) as u16);
__init[17].start_freq = (((6755 as i32)) as u16);
__init[17].end_freq = (((6815 as i32)) as u16);
__init[18].start_freq = (((6835 as i32)) as u16);
__init[18].end_freq = (((6895 as i32)) as u16);
__init[19].start_freq = (((6915 as i32)) as u16);
__init[19].end_freq = (((6975 as i32)) as u16);
__init[20].start_freq = (((6995 as i32)) as u16);
__init[20].end_freq = (((7055 as i32)) as u16);
__init } };
    pub static bonded_chan_160mhz_list_freq: [bonded_channel_freq; 10] = unsafe { { let mut __init: [bonded_channel_freq; 10] = core::mem::zeroed();
__init[0].start_freq = (((5180 as i32)) as u16);
__init[0].end_freq = (((5320 as i32)) as u16);
__init[1].start_freq = (((5500 as i32)) as u16);
__init[1].end_freq = (((5640 as i32)) as u16);
__init[2].start_freq = (((5745 as i32)) as u16);
__init[2].end_freq = (((5885 as i32)) as u16);
__init[3].start_freq = (((5955 as i32)) as u16);
__init[3].end_freq = (((6095 as i32)) as u16);
__init[4].start_freq = (((6115 as i32)) as u16);
__init[4].end_freq = (((6255 as i32)) as u16);
__init[5].start_freq = (((6275 as i32)) as u16);
__init[5].end_freq = (((6415 as i32)) as u16);
__init[6].start_freq = (((6435 as i32)) as u16);
__init[6].end_freq = (((6575 as i32)) as u16);
__init[7].start_freq = (((6595 as i32)) as u16);
__init[7].end_freq = (((6735 as i32)) as u16);
__init[8].start_freq = (((6755 as i32)) as u16);
__init[8].end_freq = (((6895 as i32)) as u16);
__init[9].start_freq = (((6915 as i32)) as u16);
__init[9].end_freq = (((7055 as i32)) as u16);
__init } };
    pub static bonded_chan_320mhz_list_freq: [bonded_channel_freq; 7] = unsafe { { let mut __init: [bonded_channel_freq; 7] = core::mem::zeroed();
__init[0].start_freq = (((5500 as i32)) as u16);
__init[0].end_freq = (((5720 as i32)) as u16);
__init[1].start_freq = (((5955 as i32)) as u16);
__init[1].end_freq = (((6255 as i32)) as u16);
__init[2].start_freq = (((6115 as i32)) as u16);
__init[2].end_freq = (((6415 as i32)) as u16);
__init[3].start_freq = (((6275 as i32)) as u16);
__init[3].end_freq = (((6575 as i32)) as u16);
__init[4].start_freq = (((6435 as i32)) as u16);
__init[4].end_freq = (((6735 as i32)) as u16);
__init[5].start_freq = (((6595 as i32)) as u16);
__init[5].end_freq = (((6895 as i32)) as u16);
__init[6].start_freq = (((6755 as i32)) as u16);
__init[6].end_freq = (((7055 as i32)) as u16);
__init } };
    pub static bw_bonded_array_pair_map: [bw_bonded_array_pair; 5] = unsafe { { let mut __init: [bw_bonded_array_pair; 5] = core::mem::zeroed();
__init[0].chwidth = (((7 as i32)) as u32);
__init[0].bonded_chan_arr = (((&raw const (bonded_chan_320mhz_list_freq))) as *const bonded_channel_freq);
__init[0].array_size = (((7 as u64)) as u16);
__init[1].chwidth = (((3 as i32)) as u32);
__init[1].bonded_chan_arr = (((&raw const (bonded_chan_160mhz_list_freq))) as *const bonded_channel_freq);
__init[1].array_size = (((10 as u64)) as u16);
__init[2].chwidth = (((4 as i32)) as u32);
__init[2].bonded_chan_arr = (((&raw const (bonded_chan_80mhz_list_freq))) as *const bonded_channel_freq);
__init[2].array_size = (((21 as u64)) as u16);
__init[3].chwidth = (((2 as i32)) as u32);
__init[3].bonded_chan_arr = (((&raw const (bonded_chan_80mhz_list_freq))) as *const bonded_channel_freq);
__init[3].array_size = (((21 as u64)) as u16);
__init[4].chwidth = (((1 as i32)) as u32);
__init[4].bonded_chan_arr = (((&raw const (bonded_chan_40mhz_list_freq))) as *const bonded_channel_freq);
__init[4].array_size = (((43 as u64)) as u16);
__init } };
    pub static chan_80mhz_puncture_bitmap: [u16; 4] = unsafe { { let mut __init: [u16; 4] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u16);
__init[1] = (((2 as i32)) as u16);
__init[2] = (((4 as i32)) as u16);
__init[3] = (((8 as i32)) as u16);
__init } };
    pub static chan_160mhz_puncture_bitmap: [u16; 12] = unsafe { { let mut __init: [u16; 12] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u16);
__init[1] = (((2 as i32)) as u16);
__init[2] = (((4 as i32)) as u16);
__init[3] = (((8 as i32)) as u16);
__init[4] = (((16 as i32)) as u16);
__init[5] = (((32 as i32)) as u16);
__init[6] = (((64 as i32)) as u16);
__init[7] = (((128 as i32)) as u16);
__init[8] = (((3 as i32)) as u16);
__init[9] = (((12 as i32)) as u16);
__init[10] = (((48 as i32)) as u16);
__init[11] = (((192 as i32)) as u16);
__init } };
    pub static chan_320mhz_puncture_bitmap: [u16; 24] = unsafe { { let mut __init: [u16; 24] = core::mem::zeroed();
__init[0] = (((3 as i32)) as u16);
__init[1] = (((12 as i32)) as u16);
__init[2] = (((48 as i32)) as u16);
__init[3] = (((192 as i32)) as u16);
__init[4] = (((768 as i32)) as u16);
__init[5] = (((3072 as i32)) as u16);
__init[6] = (((12288 as i32)) as u16);
__init[7] = (((49152 as i32)) as u16);
__init[8] = (((15 as i32)) as u16);
__init[9] = (((240 as i32)) as u16);
__init[10] = (((3840 as i32)) as u16);
__init[11] = (((61440 as i32)) as u16);
__init[12] = (((63 as i32)) as u16);
__init[13] = (((207 as i32)) as u16);
__init[14] = (((783 as i32)) as u16);
__init[15] = (((3087 as i32)) as u16);
__init[16] = (((12303 as i32)) as u16);
__init[17] = (((49167 as i32)) as u16);
__init[18] = (((61443 as i32)) as u16);
__init[19] = (((61452 as i32)) as u16);
__init[20] = (((61488 as i32)) as u16);
__init[21] = (((61632 as i32)) as u16);
__init[22] = (((62208 as i32)) as u16);
__init[23] = (((64512 as i32)) as u16);
__init } };
    pub static bw_puncture_bitmap_pair_map: [bw_puncture_bitmap_pair; 3] = unsafe { { let mut __init: [bw_puncture_bitmap_pair; 3] = core::mem::zeroed();
__init[0].chwidth = (((7 as i32)) as u32);
__init[0].puncture_bitmap_arr = (((&raw const (chan_320mhz_puncture_bitmap))) as *const u16);
__init[0].array_size = (((24 as u64)) as u16);
__init[1].chwidth = (((3 as i32)) as u32);
__init[1].puncture_bitmap_arr = (((&raw const (chan_160mhz_puncture_bitmap))) as *const u16);
__init[1].array_size = (((12 as u64)) as u16);
__init[2].chwidth = (((2 as i32)) as u32);
__init[2].puncture_bitmap_arr = (((&raw const (chan_80mhz_puncture_bitmap))) as *const u16);
__init[2].array_size = (((4 as u64)) as u16);
__init } };
    pub static next_higher_bw: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((2 as i32)) as u32);
__init[2] = (((3 as i32)) as u32);
__init[5] = (((6 as i32)) as u32);
__init[6] = (0 as u32);
__init[3] = (((7 as i32)) as u32);
__init[7] = (((8 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static channel_map_us: [chan_map; 102] = unsafe { { let mut __init: [chan_map; 102] = core::mem::zeroed();
__init[0].center_freq = (((2412 as i32)) as u32);
__init[0].chan_num = (((1 as i32)) as u8);
__init[0].min_bw = (((20 as i32)) as u16);
__init[0].max_bw = (((40 as i32)) as u16);
__init[1].center_freq = (((2417 as i32)) as u32);
__init[1].chan_num = (((2 as i32)) as u8);
__init[1].min_bw = (((20 as i32)) as u16);
__init[1].max_bw = (((40 as i32)) as u16);
__init[2].center_freq = (((2422 as i32)) as u32);
__init[2].chan_num = (((3 as i32)) as u8);
__init[2].min_bw = (((20 as i32)) as u16);
__init[2].max_bw = (((40 as i32)) as u16);
__init[3].center_freq = (((2427 as i32)) as u32);
__init[3].chan_num = (((4 as i32)) as u8);
__init[3].min_bw = (((20 as i32)) as u16);
__init[3].max_bw = (((40 as i32)) as u16);
__init[4].center_freq = (((2432 as i32)) as u32);
__init[4].chan_num = (((5 as i32)) as u8);
__init[4].min_bw = (((20 as i32)) as u16);
__init[4].max_bw = (((40 as i32)) as u16);
__init[5].center_freq = (((2437 as i32)) as u32);
__init[5].chan_num = (((6 as i32)) as u8);
__init[5].min_bw = (((20 as i32)) as u16);
__init[5].max_bw = (((40 as i32)) as u16);
__init[6].center_freq = (((2442 as i32)) as u32);
__init[6].chan_num = (((7 as i32)) as u8);
__init[6].min_bw = (((20 as i32)) as u16);
__init[6].max_bw = (((40 as i32)) as u16);
__init[7].center_freq = (((2447 as i32)) as u32);
__init[7].chan_num = (((8 as i32)) as u8);
__init[7].min_bw = (((20 as i32)) as u16);
__init[7].max_bw = (((40 as i32)) as u16);
__init[8].center_freq = (((2452 as i32)) as u32);
__init[8].chan_num = (((9 as i32)) as u8);
__init[8].min_bw = (((20 as i32)) as u16);
__init[8].max_bw = (((40 as i32)) as u16);
__init[9].center_freq = (((2457 as i32)) as u32);
__init[9].chan_num = (((10 as i32)) as u8);
__init[9].min_bw = (((20 as i32)) as u16);
__init[9].max_bw = (((40 as i32)) as u16);
__init[10].center_freq = (((2462 as i32)) as u32);
__init[10].chan_num = (((11 as i32)) as u8);
__init[10].min_bw = (((20 as i32)) as u16);
__init[10].max_bw = (((40 as i32)) as u16);
__init[11].center_freq = (((2467 as i32)) as u32);
__init[11].chan_num = (((12 as i32)) as u8);
__init[11].min_bw = (((20 as i32)) as u16);
__init[11].max_bw = (((40 as i32)) as u16);
__init[12].center_freq = (((2472 as i32)) as u32);
__init[12].chan_num = (((13 as i32)) as u8);
__init[12].min_bw = (((20 as i32)) as u16);
__init[12].max_bw = (((40 as i32)) as u16);
__init[13].center_freq = (((2484 as i32)) as u32);
__init[13].chan_num = (((14 as i32)) as u8);
__init[13].min_bw = (((20 as i32)) as u16);
__init[13].max_bw = (((20 as i32)) as u16);
__init[14].center_freq = (((5180 as i32)) as u32);
__init[14].chan_num = (((36 as i32)) as u8);
__init[14].min_bw = (((2 as i32)) as u16);
__init[14].max_bw = (((160 as i32)) as u16);
__init[15].center_freq = (((5200 as i32)) as u32);
__init[15].chan_num = (((40 as i32)) as u8);
__init[15].min_bw = (((2 as i32)) as u16);
__init[15].max_bw = (((160 as i32)) as u16);
__init[16].center_freq = (((5220 as i32)) as u32);
__init[16].chan_num = (((44 as i32)) as u8);
__init[16].min_bw = (((2 as i32)) as u16);
__init[16].max_bw = (((160 as i32)) as u16);
__init[17].center_freq = (((5240 as i32)) as u32);
__init[17].chan_num = (((48 as i32)) as u8);
__init[17].min_bw = (((2 as i32)) as u16);
__init[17].max_bw = (((160 as i32)) as u16);
__init[18].center_freq = (((5260 as i32)) as u32);
__init[18].chan_num = (((52 as i32)) as u8);
__init[18].min_bw = (((2 as i32)) as u16);
__init[18].max_bw = (((160 as i32)) as u16);
__init[19].center_freq = (((5280 as i32)) as u32);
__init[19].chan_num = (((56 as i32)) as u8);
__init[19].min_bw = (((2 as i32)) as u16);
__init[19].max_bw = (((160 as i32)) as u16);
__init[20].center_freq = (((5300 as i32)) as u32);
__init[20].chan_num = (((60 as i32)) as u8);
__init[20].min_bw = (((2 as i32)) as u16);
__init[20].max_bw = (((160 as i32)) as u16);
__init[21].center_freq = (((5320 as i32)) as u32);
__init[21].chan_num = (((64 as i32)) as u8);
__init[21].min_bw = (((2 as i32)) as u16);
__init[21].max_bw = (((160 as i32)) as u16);
__init[22].center_freq = (((5500 as i32)) as u32);
__init[22].chan_num = (((100 as i32)) as u8);
__init[22].min_bw = (((2 as i32)) as u16);
__init[22].max_bw = (((240 as i32)) as u16);
__init[23].center_freq = (((5520 as i32)) as u32);
__init[23].chan_num = (((104 as i32)) as u8);
__init[23].min_bw = (((2 as i32)) as u16);
__init[23].max_bw = (((240 as i32)) as u16);
__init[24].center_freq = (((5540 as i32)) as u32);
__init[24].chan_num = (((108 as i32)) as u8);
__init[24].min_bw = (((2 as i32)) as u16);
__init[24].max_bw = (((240 as i32)) as u16);
__init[25].center_freq = (((5560 as i32)) as u32);
__init[25].chan_num = (((112 as i32)) as u8);
__init[25].min_bw = (((2 as i32)) as u16);
__init[25].max_bw = (((240 as i32)) as u16);
__init[26].center_freq = (((5580 as i32)) as u32);
__init[26].chan_num = (((116 as i32)) as u8);
__init[26].min_bw = (((2 as i32)) as u16);
__init[26].max_bw = (((240 as i32)) as u16);
__init[27].center_freq = (((5600 as i32)) as u32);
__init[27].chan_num = (((120 as i32)) as u8);
__init[27].min_bw = (((2 as i32)) as u16);
__init[27].max_bw = (((240 as i32)) as u16);
__init[28].center_freq = (((5620 as i32)) as u32);
__init[28].chan_num = (((124 as i32)) as u8);
__init[28].min_bw = (((2 as i32)) as u16);
__init[28].max_bw = (((240 as i32)) as u16);
__init[29].center_freq = (((5640 as i32)) as u32);
__init[29].chan_num = (((128 as i32)) as u8);
__init[29].min_bw = (((2 as i32)) as u16);
__init[29].max_bw = (((240 as i32)) as u16);
__init[30].center_freq = (((5660 as i32)) as u32);
__init[30].chan_num = (((132 as i32)) as u8);
__init[30].min_bw = (((2 as i32)) as u16);
__init[30].max_bw = (((240 as i32)) as u16);
__init[31].center_freq = (((5680 as i32)) as u32);
__init[31].chan_num = (((136 as i32)) as u8);
__init[31].min_bw = (((2 as i32)) as u16);
__init[31].max_bw = (((240 as i32)) as u16);
__init[32].center_freq = (((5700 as i32)) as u32);
__init[32].chan_num = (((140 as i32)) as u8);
__init[32].min_bw = (((2 as i32)) as u16);
__init[32].max_bw = (((240 as i32)) as u16);
__init[33].center_freq = (((5720 as i32)) as u32);
__init[33].chan_num = (((144 as i32)) as u8);
__init[33].min_bw = (((2 as i32)) as u16);
__init[33].max_bw = (((240 as i32)) as u16);
__init[34].center_freq = (((5745 as i32)) as u32);
__init[34].chan_num = (((149 as i32)) as u8);
__init[34].min_bw = (((2 as i32)) as u16);
__init[34].max_bw = (((160 as i32)) as u16);
__init[35].center_freq = (((5765 as i32)) as u32);
__init[35].chan_num = (((153 as i32)) as u8);
__init[35].min_bw = (((2 as i32)) as u16);
__init[35].max_bw = (((160 as i32)) as u16);
__init[36].center_freq = (((5785 as i32)) as u32);
__init[36].chan_num = (((157 as i32)) as u8);
__init[36].min_bw = (((2 as i32)) as u16);
__init[36].max_bw = (((160 as i32)) as u16);
__init[37].center_freq = (((5805 as i32)) as u32);
__init[37].chan_num = (((161 as i32)) as u8);
__init[37].min_bw = (((2 as i32)) as u16);
__init[37].max_bw = (((160 as i32)) as u16);
__init[38].center_freq = (((5825 as i32)) as u32);
__init[38].chan_num = (((165 as i32)) as u8);
__init[38].min_bw = (((2 as i32)) as u16);
__init[38].max_bw = (((160 as i32)) as u16);
__init[39].center_freq = (((5845 as i32)) as u32);
__init[39].chan_num = (((169 as i32)) as u8);
__init[39].min_bw = (((2 as i32)) as u16);
__init[39].max_bw = (((160 as i32)) as u16);
__init[40].center_freq = (((5865 as i32)) as u32);
__init[40].chan_num = (((173 as i32)) as u8);
__init[40].min_bw = (((2 as i32)) as u16);
__init[40].max_bw = (((160 as i32)) as u16);
__init[41].center_freq = (((5885 as i32)) as u32);
__init[41].chan_num = (((177 as i32)) as u8);
__init[41].min_bw = (((2 as i32)) as u16);
__init[41].max_bw = (((160 as i32)) as u16);
__init[42].center_freq = (((5935 as i32)) as u32);
__init[42].chan_num = (((2 as i32)) as u8);
__init[42].min_bw = (((2 as i32)) as u16);
__init[42].max_bw = (((20 as i32)) as u16);
__init[43].center_freq = (((5955 as i32)) as u32);
__init[43].chan_num = (((1 as i32)) as u8);
__init[43].min_bw = (((2 as i32)) as u16);
__init[43].max_bw = (((320 as i32)) as u16);
__init[44].center_freq = (((5975 as i32)) as u32);
__init[44].chan_num = (((5 as i32)) as u8);
__init[44].min_bw = (((2 as i32)) as u16);
__init[44].max_bw = (((320 as i32)) as u16);
__init[45].center_freq = (((5995 as i32)) as u32);
__init[45].chan_num = (((9 as i32)) as u8);
__init[45].min_bw = (((2 as i32)) as u16);
__init[45].max_bw = (((320 as i32)) as u16);
__init[46].center_freq = (((6015 as i32)) as u32);
__init[46].chan_num = (((13 as i32)) as u8);
__init[46].min_bw = (((2 as i32)) as u16);
__init[46].max_bw = (((320 as i32)) as u16);
__init[47].center_freq = (((6035 as i32)) as u32);
__init[47].chan_num = (((17 as i32)) as u8);
__init[47].min_bw = (((2 as i32)) as u16);
__init[47].max_bw = (((320 as i32)) as u16);
__init[48].center_freq = (((6055 as i32)) as u32);
__init[48].chan_num = (((21 as i32)) as u8);
__init[48].min_bw = (((2 as i32)) as u16);
__init[48].max_bw = (((320 as i32)) as u16);
__init[49].center_freq = (((6075 as i32)) as u32);
__init[49].chan_num = (((25 as i32)) as u8);
__init[49].min_bw = (((2 as i32)) as u16);
__init[49].max_bw = (((320 as i32)) as u16);
__init[50].center_freq = (((6095 as i32)) as u32);
__init[50].chan_num = (((29 as i32)) as u8);
__init[50].min_bw = (((2 as i32)) as u16);
__init[50].max_bw = (((320 as i32)) as u16);
__init[51].center_freq = (((6115 as i32)) as u32);
__init[51].chan_num = (((33 as i32)) as u8);
__init[51].min_bw = (((2 as i32)) as u16);
__init[51].max_bw = (((320 as i32)) as u16);
__init[52].center_freq = (((6135 as i32)) as u32);
__init[52].chan_num = (((37 as i32)) as u8);
__init[52].min_bw = (((2 as i32)) as u16);
__init[52].max_bw = (((320 as i32)) as u16);
__init[53].center_freq = (((6155 as i32)) as u32);
__init[53].chan_num = (((41 as i32)) as u8);
__init[53].min_bw = (((2 as i32)) as u16);
__init[53].max_bw = (((320 as i32)) as u16);
__init[54].center_freq = (((6175 as i32)) as u32);
__init[54].chan_num = (((45 as i32)) as u8);
__init[54].min_bw = (((2 as i32)) as u16);
__init[54].max_bw = (((320 as i32)) as u16);
__init[55].center_freq = (((6195 as i32)) as u32);
__init[55].chan_num = (((49 as i32)) as u8);
__init[55].min_bw = (((2 as i32)) as u16);
__init[55].max_bw = (((320 as i32)) as u16);
__init[56].center_freq = (((6215 as i32)) as u32);
__init[56].chan_num = (((53 as i32)) as u8);
__init[56].min_bw = (((2 as i32)) as u16);
__init[56].max_bw = (((320 as i32)) as u16);
__init[57].center_freq = (((6235 as i32)) as u32);
__init[57].chan_num = (((57 as i32)) as u8);
__init[57].min_bw = (((2 as i32)) as u16);
__init[57].max_bw = (((320 as i32)) as u16);
__init[58].center_freq = (((6255 as i32)) as u32);
__init[58].chan_num = (((61 as i32)) as u8);
__init[58].min_bw = (((2 as i32)) as u16);
__init[58].max_bw = (((320 as i32)) as u16);
__init[59].center_freq = (((6275 as i32)) as u32);
__init[59].chan_num = (((65 as i32)) as u8);
__init[59].min_bw = (((2 as i32)) as u16);
__init[59].max_bw = (((320 as i32)) as u16);
__init[60].center_freq = (((6295 as i32)) as u32);
__init[60].chan_num = (((69 as i32)) as u8);
__init[60].min_bw = (((2 as i32)) as u16);
__init[60].max_bw = (((320 as i32)) as u16);
__init[61].center_freq = (((6315 as i32)) as u32);
__init[61].chan_num = (((73 as i32)) as u8);
__init[61].min_bw = (((2 as i32)) as u16);
__init[61].max_bw = (((320 as i32)) as u16);
__init[62].center_freq = (((6335 as i32)) as u32);
__init[62].chan_num = (((77 as i32)) as u8);
__init[62].min_bw = (((2 as i32)) as u16);
__init[62].max_bw = (((320 as i32)) as u16);
__init[63].center_freq = (((6355 as i32)) as u32);
__init[63].chan_num = (((81 as i32)) as u8);
__init[63].min_bw = (((2 as i32)) as u16);
__init[63].max_bw = (((320 as i32)) as u16);
__init[64].center_freq = (((6375 as i32)) as u32);
__init[64].chan_num = (((85 as i32)) as u8);
__init[64].min_bw = (((2 as i32)) as u16);
__init[64].max_bw = (((320 as i32)) as u16);
__init[65].center_freq = (((6395 as i32)) as u32);
__init[65].chan_num = (((89 as i32)) as u8);
__init[65].min_bw = (((2 as i32)) as u16);
__init[65].max_bw = (((320 as i32)) as u16);
__init[66].center_freq = (((6415 as i32)) as u32);
__init[66].chan_num = (((93 as i32)) as u8);
__init[66].min_bw = (((2 as i32)) as u16);
__init[66].max_bw = (((320 as i32)) as u16);
__init[67].center_freq = (((6435 as i32)) as u32);
__init[67].chan_num = (((97 as i32)) as u8);
__init[67].min_bw = (((2 as i32)) as u16);
__init[67].max_bw = (((320 as i32)) as u16);
__init[68].center_freq = (((6455 as i32)) as u32);
__init[68].chan_num = (((101 as i32)) as u8);
__init[68].min_bw = (((2 as i32)) as u16);
__init[68].max_bw = (((320 as i32)) as u16);
__init[69].center_freq = (((6475 as i32)) as u32);
__init[69].chan_num = (((105 as i32)) as u8);
__init[69].min_bw = (((2 as i32)) as u16);
__init[69].max_bw = (((320 as i32)) as u16);
__init[70].center_freq = (((6495 as i32)) as u32);
__init[70].chan_num = (((109 as i32)) as u8);
__init[70].min_bw = (((2 as i32)) as u16);
__init[70].max_bw = (((320 as i32)) as u16);
__init[71].center_freq = (((6515 as i32)) as u32);
__init[71].chan_num = (((113 as i32)) as u8);
__init[71].min_bw = (((2 as i32)) as u16);
__init[71].max_bw = (((320 as i32)) as u16);
__init[72].center_freq = (((6535 as i32)) as u32);
__init[72].chan_num = (((117 as i32)) as u8);
__init[72].min_bw = (((2 as i32)) as u16);
__init[72].max_bw = (((320 as i32)) as u16);
__init[73].center_freq = (((6555 as i32)) as u32);
__init[73].chan_num = (((121 as i32)) as u8);
__init[73].min_bw = (((2 as i32)) as u16);
__init[73].max_bw = (((320 as i32)) as u16);
__init[74].center_freq = (((6575 as i32)) as u32);
__init[74].chan_num = (((125 as i32)) as u8);
__init[74].min_bw = (((2 as i32)) as u16);
__init[74].max_bw = (((320 as i32)) as u16);
__init[75].center_freq = (((6595 as i32)) as u32);
__init[75].chan_num = (((129 as i32)) as u8);
__init[75].min_bw = (((2 as i32)) as u16);
__init[75].max_bw = (((320 as i32)) as u16);
__init[76].center_freq = (((6615 as i32)) as u32);
__init[76].chan_num = (((133 as i32)) as u8);
__init[76].min_bw = (((2 as i32)) as u16);
__init[76].max_bw = (((320 as i32)) as u16);
__init[77].center_freq = (((6635 as i32)) as u32);
__init[77].chan_num = (((137 as i32)) as u8);
__init[77].min_bw = (((2 as i32)) as u16);
__init[77].max_bw = (((320 as i32)) as u16);
__init[78].center_freq = (((6655 as i32)) as u32);
__init[78].chan_num = (((141 as i32)) as u8);
__init[78].min_bw = (((2 as i32)) as u16);
__init[78].max_bw = (((320 as i32)) as u16);
__init[79].center_freq = (((6675 as i32)) as u32);
__init[79].chan_num = (((145 as i32)) as u8);
__init[79].min_bw = (((2 as i32)) as u16);
__init[79].max_bw = (((320 as i32)) as u16);
__init[80].center_freq = (((6695 as i32)) as u32);
__init[80].chan_num = (((149 as i32)) as u8);
__init[80].min_bw = (((2 as i32)) as u16);
__init[80].max_bw = (((320 as i32)) as u16);
__init[81].center_freq = (((6715 as i32)) as u32);
__init[81].chan_num = (((153 as i32)) as u8);
__init[81].min_bw = (((2 as i32)) as u16);
__init[81].max_bw = (((320 as i32)) as u16);
__init[82].center_freq = (((6735 as i32)) as u32);
__init[82].chan_num = (((157 as i32)) as u8);
__init[82].min_bw = (((2 as i32)) as u16);
__init[82].max_bw = (((320 as i32)) as u16);
__init[83].center_freq = (((6755 as i32)) as u32);
__init[83].chan_num = (((161 as i32)) as u8);
__init[83].min_bw = (((2 as i32)) as u16);
__init[83].max_bw = (((320 as i32)) as u16);
__init[84].center_freq = (((6775 as i32)) as u32);
__init[84].chan_num = (((165 as i32)) as u8);
__init[84].min_bw = (((2 as i32)) as u16);
__init[84].max_bw = (((320 as i32)) as u16);
__init[85].center_freq = (((6795 as i32)) as u32);
__init[85].chan_num = (((169 as i32)) as u8);
__init[85].min_bw = (((2 as i32)) as u16);
__init[85].max_bw = (((320 as i32)) as u16);
__init[86].center_freq = (((6815 as i32)) as u32);
__init[86].chan_num = (((173 as i32)) as u8);
__init[86].min_bw = (((2 as i32)) as u16);
__init[86].max_bw = (((320 as i32)) as u16);
__init[87].center_freq = (((6835 as i32)) as u32);
__init[87].chan_num = (((177 as i32)) as u8);
__init[87].min_bw = (((2 as i32)) as u16);
__init[87].max_bw = (((320 as i32)) as u16);
__init[88].center_freq = (((6855 as i32)) as u32);
__init[88].chan_num = (((181 as i32)) as u8);
__init[88].min_bw = (((2 as i32)) as u16);
__init[88].max_bw = (((320 as i32)) as u16);
__init[89].center_freq = (((6875 as i32)) as u32);
__init[89].chan_num = (((185 as i32)) as u8);
__init[89].min_bw = (((2 as i32)) as u16);
__init[89].max_bw = (((320 as i32)) as u16);
__init[90].center_freq = (((6895 as i32)) as u32);
__init[90].chan_num = (((189 as i32)) as u8);
__init[90].min_bw = (((2 as i32)) as u16);
__init[90].max_bw = (((320 as i32)) as u16);
__init[91].center_freq = (((6915 as i32)) as u32);
__init[91].chan_num = (((193 as i32)) as u8);
__init[91].min_bw = (((2 as i32)) as u16);
__init[91].max_bw = (((320 as i32)) as u16);
__init[92].center_freq = (((6935 as i32)) as u32);
__init[92].chan_num = (((197 as i32)) as u8);
__init[92].min_bw = (((2 as i32)) as u16);
__init[92].max_bw = (((320 as i32)) as u16);
__init[93].center_freq = (((6955 as i32)) as u32);
__init[93].chan_num = (((201 as i32)) as u8);
__init[93].min_bw = (((2 as i32)) as u16);
__init[93].max_bw = (((320 as i32)) as u16);
__init[94].center_freq = (((6975 as i32)) as u32);
__init[94].chan_num = (((205 as i32)) as u8);
__init[94].min_bw = (((2 as i32)) as u16);
__init[94].max_bw = (((320 as i32)) as u16);
__init[95].center_freq = (((6995 as i32)) as u32);
__init[95].chan_num = (((209 as i32)) as u8);
__init[95].min_bw = (((2 as i32)) as u16);
__init[95].max_bw = (((320 as i32)) as u16);
__init[96].center_freq = (((7015 as i32)) as u32);
__init[96].chan_num = (((213 as i32)) as u8);
__init[96].min_bw = (((2 as i32)) as u16);
__init[96].max_bw = (((320 as i32)) as u16);
__init[97].center_freq = (((7035 as i32)) as u32);
__init[97].chan_num = (((217 as i32)) as u8);
__init[97].min_bw = (((2 as i32)) as u16);
__init[97].max_bw = (((320 as i32)) as u16);
__init[98].center_freq = (((7055 as i32)) as u32);
__init[98].chan_num = (((221 as i32)) as u8);
__init[98].min_bw = (((2 as i32)) as u16);
__init[98].max_bw = (((320 as i32)) as u16);
__init[99].center_freq = (((7075 as i32)) as u32);
__init[99].chan_num = (((225 as i32)) as u8);
__init[99].min_bw = (((2 as i32)) as u16);
__init[99].max_bw = (((160 as i32)) as u16);
__init[100].center_freq = (((7095 as i32)) as u32);
__init[100].chan_num = (((229 as i32)) as u8);
__init[100].min_bw = (((2 as i32)) as u16);
__init[100].max_bw = (((160 as i32)) as u16);
__init[101].center_freq = (((7115 as i32)) as u32);
__init[101].chan_num = (((233 as i32)) as u8);
__init[101].min_bw = (((2 as i32)) as u16);
__init[101].max_bw = (((160 as i32)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static channel_map_eu: [chan_map; 102] = unsafe { { let mut __init: [chan_map; 102] = core::mem::zeroed();
__init[0].center_freq = (((2412 as i32)) as u32);
__init[0].chan_num = (((1 as i32)) as u8);
__init[0].min_bw = (((20 as i32)) as u16);
__init[0].max_bw = (((40 as i32)) as u16);
__init[1].center_freq = (((2417 as i32)) as u32);
__init[1].chan_num = (((2 as i32)) as u8);
__init[1].min_bw = (((20 as i32)) as u16);
__init[1].max_bw = (((40 as i32)) as u16);
__init[2].center_freq = (((2422 as i32)) as u32);
__init[2].chan_num = (((3 as i32)) as u8);
__init[2].min_bw = (((20 as i32)) as u16);
__init[2].max_bw = (((40 as i32)) as u16);
__init[3].center_freq = (((2427 as i32)) as u32);
__init[3].chan_num = (((4 as i32)) as u8);
__init[3].min_bw = (((20 as i32)) as u16);
__init[3].max_bw = (((40 as i32)) as u16);
__init[4].center_freq = (((2432 as i32)) as u32);
__init[4].chan_num = (((5 as i32)) as u8);
__init[4].min_bw = (((20 as i32)) as u16);
__init[4].max_bw = (((40 as i32)) as u16);
__init[5].center_freq = (((2437 as i32)) as u32);
__init[5].chan_num = (((6 as i32)) as u8);
__init[5].min_bw = (((20 as i32)) as u16);
__init[5].max_bw = (((40 as i32)) as u16);
__init[6].center_freq = (((2442 as i32)) as u32);
__init[6].chan_num = (((7 as i32)) as u8);
__init[6].min_bw = (((20 as i32)) as u16);
__init[6].max_bw = (((40 as i32)) as u16);
__init[7].center_freq = (((2447 as i32)) as u32);
__init[7].chan_num = (((8 as i32)) as u8);
__init[7].min_bw = (((20 as i32)) as u16);
__init[7].max_bw = (((40 as i32)) as u16);
__init[8].center_freq = (((2452 as i32)) as u32);
__init[8].chan_num = (((9 as i32)) as u8);
__init[8].min_bw = (((20 as i32)) as u16);
__init[8].max_bw = (((40 as i32)) as u16);
__init[9].center_freq = (((2457 as i32)) as u32);
__init[9].chan_num = (((10 as i32)) as u8);
__init[9].min_bw = (((20 as i32)) as u16);
__init[9].max_bw = (((40 as i32)) as u16);
__init[10].center_freq = (((2462 as i32)) as u32);
__init[10].chan_num = (((11 as i32)) as u8);
__init[10].min_bw = (((20 as i32)) as u16);
__init[10].max_bw = (((40 as i32)) as u16);
__init[11].center_freq = (((2467 as i32)) as u32);
__init[11].chan_num = (((12 as i32)) as u8);
__init[11].min_bw = (((20 as i32)) as u16);
__init[11].max_bw = (((40 as i32)) as u16);
__init[12].center_freq = (((2472 as i32)) as u32);
__init[12].chan_num = (((13 as i32)) as u8);
__init[12].min_bw = (((20 as i32)) as u16);
__init[12].max_bw = (((40 as i32)) as u16);
__init[13].center_freq = (((2484 as i32)) as u32);
__init[13].chan_num = (((14 as i32)) as u8);
__init[13].min_bw = (((20 as i32)) as u16);
__init[13].max_bw = (((20 as i32)) as u16);
__init[14].center_freq = (((5180 as i32)) as u32);
__init[14].chan_num = (((36 as i32)) as u8);
__init[14].min_bw = (((2 as i32)) as u16);
__init[14].max_bw = (((160 as i32)) as u16);
__init[15].center_freq = (((5200 as i32)) as u32);
__init[15].chan_num = (((40 as i32)) as u8);
__init[15].min_bw = (((2 as i32)) as u16);
__init[15].max_bw = (((160 as i32)) as u16);
__init[16].center_freq = (((5220 as i32)) as u32);
__init[16].chan_num = (((44 as i32)) as u8);
__init[16].min_bw = (((2 as i32)) as u16);
__init[16].max_bw = (((160 as i32)) as u16);
__init[17].center_freq = (((5240 as i32)) as u32);
__init[17].chan_num = (((48 as i32)) as u8);
__init[17].min_bw = (((2 as i32)) as u16);
__init[17].max_bw = (((160 as i32)) as u16);
__init[18].center_freq = (((5260 as i32)) as u32);
__init[18].chan_num = (((52 as i32)) as u8);
__init[18].min_bw = (((2 as i32)) as u16);
__init[18].max_bw = (((160 as i32)) as u16);
__init[19].center_freq = (((5280 as i32)) as u32);
__init[19].chan_num = (((56 as i32)) as u8);
__init[19].min_bw = (((2 as i32)) as u16);
__init[19].max_bw = (((160 as i32)) as u16);
__init[20].center_freq = (((5300 as i32)) as u32);
__init[20].chan_num = (((60 as i32)) as u8);
__init[20].min_bw = (((2 as i32)) as u16);
__init[20].max_bw = (((160 as i32)) as u16);
__init[21].center_freq = (((5320 as i32)) as u32);
__init[21].chan_num = (((64 as i32)) as u8);
__init[21].min_bw = (((2 as i32)) as u16);
__init[21].max_bw = (((160 as i32)) as u16);
__init[22].center_freq = (((5500 as i32)) as u32);
__init[22].chan_num = (((100 as i32)) as u8);
__init[22].min_bw = (((2 as i32)) as u16);
__init[22].max_bw = (((240 as i32)) as u16);
__init[23].center_freq = (((5520 as i32)) as u32);
__init[23].chan_num = (((104 as i32)) as u8);
__init[23].min_bw = (((2 as i32)) as u16);
__init[23].max_bw = (((240 as i32)) as u16);
__init[24].center_freq = (((5540 as i32)) as u32);
__init[24].chan_num = (((108 as i32)) as u8);
__init[24].min_bw = (((2 as i32)) as u16);
__init[24].max_bw = (((240 as i32)) as u16);
__init[25].center_freq = (((5560 as i32)) as u32);
__init[25].chan_num = (((112 as i32)) as u8);
__init[25].min_bw = (((2 as i32)) as u16);
__init[25].max_bw = (((240 as i32)) as u16);
__init[26].center_freq = (((5580 as i32)) as u32);
__init[26].chan_num = (((116 as i32)) as u8);
__init[26].min_bw = (((2 as i32)) as u16);
__init[26].max_bw = (((240 as i32)) as u16);
__init[27].center_freq = (((5600 as i32)) as u32);
__init[27].chan_num = (((120 as i32)) as u8);
__init[27].min_bw = (((2 as i32)) as u16);
__init[27].max_bw = (((240 as i32)) as u16);
__init[28].center_freq = (((5620 as i32)) as u32);
__init[28].chan_num = (((124 as i32)) as u8);
__init[28].min_bw = (((2 as i32)) as u16);
__init[28].max_bw = (((240 as i32)) as u16);
__init[29].center_freq = (((5640 as i32)) as u32);
__init[29].chan_num = (((128 as i32)) as u8);
__init[29].min_bw = (((2 as i32)) as u16);
__init[29].max_bw = (((240 as i32)) as u16);
__init[30].center_freq = (((5660 as i32)) as u32);
__init[30].chan_num = (((132 as i32)) as u8);
__init[30].min_bw = (((2 as i32)) as u16);
__init[30].max_bw = (((240 as i32)) as u16);
__init[31].center_freq = (((5680 as i32)) as u32);
__init[31].chan_num = (((136 as i32)) as u8);
__init[31].min_bw = (((2 as i32)) as u16);
__init[31].max_bw = (((240 as i32)) as u16);
__init[32].center_freq = (((5700 as i32)) as u32);
__init[32].chan_num = (((140 as i32)) as u8);
__init[32].min_bw = (((2 as i32)) as u16);
__init[32].max_bw = (((240 as i32)) as u16);
__init[33].center_freq = (((5720 as i32)) as u32);
__init[33].chan_num = (((144 as i32)) as u8);
__init[33].min_bw = (((2 as i32)) as u16);
__init[33].max_bw = (((240 as i32)) as u16);
__init[34].center_freq = (((5745 as i32)) as u32);
__init[34].chan_num = (((149 as i32)) as u8);
__init[34].min_bw = (((2 as i32)) as u16);
__init[34].max_bw = (((160 as i32)) as u16);
__init[35].center_freq = (((5765 as i32)) as u32);
__init[35].chan_num = (((153 as i32)) as u8);
__init[35].min_bw = (((2 as i32)) as u16);
__init[35].max_bw = (((160 as i32)) as u16);
__init[36].center_freq = (((5785 as i32)) as u32);
__init[36].chan_num = (((157 as i32)) as u8);
__init[36].min_bw = (((2 as i32)) as u16);
__init[36].max_bw = (((160 as i32)) as u16);
__init[37].center_freq = (((5805 as i32)) as u32);
__init[37].chan_num = (((161 as i32)) as u8);
__init[37].min_bw = (((2 as i32)) as u16);
__init[37].max_bw = (((160 as i32)) as u16);
__init[38].center_freq = (((5825 as i32)) as u32);
__init[38].chan_num = (((165 as i32)) as u8);
__init[38].min_bw = (((2 as i32)) as u16);
__init[38].max_bw = (((160 as i32)) as u16);
__init[39].center_freq = (((5845 as i32)) as u32);
__init[39].chan_num = (((169 as i32)) as u8);
__init[39].min_bw = (((2 as i32)) as u16);
__init[39].max_bw = (((160 as i32)) as u16);
__init[40].center_freq = (((5865 as i32)) as u32);
__init[40].chan_num = (((173 as i32)) as u8);
__init[40].min_bw = (((2 as i32)) as u16);
__init[40].max_bw = (((160 as i32)) as u16);
__init[41].center_freq = (((5885 as i32)) as u32);
__init[41].chan_num = (((177 as i32)) as u8);
__init[41].min_bw = (((2 as i32)) as u16);
__init[41].max_bw = (((160 as i32)) as u16);
__init[42].center_freq = (((5935 as i32)) as u32);
__init[42].chan_num = (((2 as i32)) as u8);
__init[42].min_bw = (((2 as i32)) as u16);
__init[42].max_bw = (((20 as i32)) as u16);
__init[43].center_freq = (((5955 as i32)) as u32);
__init[43].chan_num = (((1 as i32)) as u8);
__init[43].min_bw = (((2 as i32)) as u16);
__init[43].max_bw = (((320 as i32)) as u16);
__init[44].center_freq = (((5975 as i32)) as u32);
__init[44].chan_num = (((5 as i32)) as u8);
__init[44].min_bw = (((2 as i32)) as u16);
__init[44].max_bw = (((320 as i32)) as u16);
__init[45].center_freq = (((5995 as i32)) as u32);
__init[45].chan_num = (((9 as i32)) as u8);
__init[45].min_bw = (((2 as i32)) as u16);
__init[45].max_bw = (((320 as i32)) as u16);
__init[46].center_freq = (((6015 as i32)) as u32);
__init[46].chan_num = (((13 as i32)) as u8);
__init[46].min_bw = (((2 as i32)) as u16);
__init[46].max_bw = (((320 as i32)) as u16);
__init[47].center_freq = (((6035 as i32)) as u32);
__init[47].chan_num = (((17 as i32)) as u8);
__init[47].min_bw = (((2 as i32)) as u16);
__init[47].max_bw = (((320 as i32)) as u16);
__init[48].center_freq = (((6055 as i32)) as u32);
__init[48].chan_num = (((21 as i32)) as u8);
__init[48].min_bw = (((2 as i32)) as u16);
__init[48].max_bw = (((320 as i32)) as u16);
__init[49].center_freq = (((6075 as i32)) as u32);
__init[49].chan_num = (((25 as i32)) as u8);
__init[49].min_bw = (((2 as i32)) as u16);
__init[49].max_bw = (((320 as i32)) as u16);
__init[50].center_freq = (((6095 as i32)) as u32);
__init[50].chan_num = (((29 as i32)) as u8);
__init[50].min_bw = (((2 as i32)) as u16);
__init[50].max_bw = (((320 as i32)) as u16);
__init[51].center_freq = (((6115 as i32)) as u32);
__init[51].chan_num = (((33 as i32)) as u8);
__init[51].min_bw = (((2 as i32)) as u16);
__init[51].max_bw = (((320 as i32)) as u16);
__init[52].center_freq = (((6135 as i32)) as u32);
__init[52].chan_num = (((37 as i32)) as u8);
__init[52].min_bw = (((2 as i32)) as u16);
__init[52].max_bw = (((320 as i32)) as u16);
__init[53].center_freq = (((6155 as i32)) as u32);
__init[53].chan_num = (((41 as i32)) as u8);
__init[53].min_bw = (((2 as i32)) as u16);
__init[53].max_bw = (((320 as i32)) as u16);
__init[54].center_freq = (((6175 as i32)) as u32);
__init[54].chan_num = (((45 as i32)) as u8);
__init[54].min_bw = (((2 as i32)) as u16);
__init[54].max_bw = (((320 as i32)) as u16);
__init[55].center_freq = (((6195 as i32)) as u32);
__init[55].chan_num = (((49 as i32)) as u8);
__init[55].min_bw = (((2 as i32)) as u16);
__init[55].max_bw = (((320 as i32)) as u16);
__init[56].center_freq = (((6215 as i32)) as u32);
__init[56].chan_num = (((53 as i32)) as u8);
__init[56].min_bw = (((2 as i32)) as u16);
__init[56].max_bw = (((320 as i32)) as u16);
__init[57].center_freq = (((6235 as i32)) as u32);
__init[57].chan_num = (((57 as i32)) as u8);
__init[57].min_bw = (((2 as i32)) as u16);
__init[57].max_bw = (((320 as i32)) as u16);
__init[58].center_freq = (((6255 as i32)) as u32);
__init[58].chan_num = (((61 as i32)) as u8);
__init[58].min_bw = (((2 as i32)) as u16);
__init[58].max_bw = (((320 as i32)) as u16);
__init[59].center_freq = (((6275 as i32)) as u32);
__init[59].chan_num = (((65 as i32)) as u8);
__init[59].min_bw = (((2 as i32)) as u16);
__init[59].max_bw = (((320 as i32)) as u16);
__init[60].center_freq = (((6295 as i32)) as u32);
__init[60].chan_num = (((69 as i32)) as u8);
__init[60].min_bw = (((2 as i32)) as u16);
__init[60].max_bw = (((320 as i32)) as u16);
__init[61].center_freq = (((6315 as i32)) as u32);
__init[61].chan_num = (((73 as i32)) as u8);
__init[61].min_bw = (((2 as i32)) as u16);
__init[61].max_bw = (((320 as i32)) as u16);
__init[62].center_freq = (((6335 as i32)) as u32);
__init[62].chan_num = (((77 as i32)) as u8);
__init[62].min_bw = (((2 as i32)) as u16);
__init[62].max_bw = (((320 as i32)) as u16);
__init[63].center_freq = (((6355 as i32)) as u32);
__init[63].chan_num = (((81 as i32)) as u8);
__init[63].min_bw = (((2 as i32)) as u16);
__init[63].max_bw = (((320 as i32)) as u16);
__init[64].center_freq = (((6375 as i32)) as u32);
__init[64].chan_num = (((85 as i32)) as u8);
__init[64].min_bw = (((2 as i32)) as u16);
__init[64].max_bw = (((320 as i32)) as u16);
__init[65].center_freq = (((6395 as i32)) as u32);
__init[65].chan_num = (((89 as i32)) as u8);
__init[65].min_bw = (((2 as i32)) as u16);
__init[65].max_bw = (((320 as i32)) as u16);
__init[66].center_freq = (((6415 as i32)) as u32);
__init[66].chan_num = (((93 as i32)) as u8);
__init[66].min_bw = (((2 as i32)) as u16);
__init[66].max_bw = (((320 as i32)) as u16);
__init[67].center_freq = (((6435 as i32)) as u32);
__init[67].chan_num = (((97 as i32)) as u8);
__init[67].min_bw = (((2 as i32)) as u16);
__init[67].max_bw = (((320 as i32)) as u16);
__init[68].center_freq = (((6455 as i32)) as u32);
__init[68].chan_num = (((101 as i32)) as u8);
__init[68].min_bw = (((2 as i32)) as u16);
__init[68].max_bw = (((320 as i32)) as u16);
__init[69].center_freq = (((6475 as i32)) as u32);
__init[69].chan_num = (((105 as i32)) as u8);
__init[69].min_bw = (((2 as i32)) as u16);
__init[69].max_bw = (((320 as i32)) as u16);
__init[70].center_freq = (((6495 as i32)) as u32);
__init[70].chan_num = (((109 as i32)) as u8);
__init[70].min_bw = (((2 as i32)) as u16);
__init[70].max_bw = (((320 as i32)) as u16);
__init[71].center_freq = (((6515 as i32)) as u32);
__init[71].chan_num = (((113 as i32)) as u8);
__init[71].min_bw = (((2 as i32)) as u16);
__init[71].max_bw = (((320 as i32)) as u16);
__init[72].center_freq = (((6535 as i32)) as u32);
__init[72].chan_num = (((117 as i32)) as u8);
__init[72].min_bw = (((2 as i32)) as u16);
__init[72].max_bw = (((320 as i32)) as u16);
__init[73].center_freq = (((6555 as i32)) as u32);
__init[73].chan_num = (((121 as i32)) as u8);
__init[73].min_bw = (((2 as i32)) as u16);
__init[73].max_bw = (((320 as i32)) as u16);
__init[74].center_freq = (((6575 as i32)) as u32);
__init[74].chan_num = (((125 as i32)) as u8);
__init[74].min_bw = (((2 as i32)) as u16);
__init[74].max_bw = (((320 as i32)) as u16);
__init[75].center_freq = (((6595 as i32)) as u32);
__init[75].chan_num = (((129 as i32)) as u8);
__init[75].min_bw = (((2 as i32)) as u16);
__init[75].max_bw = (((320 as i32)) as u16);
__init[76].center_freq = (((6615 as i32)) as u32);
__init[76].chan_num = (((133 as i32)) as u8);
__init[76].min_bw = (((2 as i32)) as u16);
__init[76].max_bw = (((320 as i32)) as u16);
__init[77].center_freq = (((6635 as i32)) as u32);
__init[77].chan_num = (((137 as i32)) as u8);
__init[77].min_bw = (((2 as i32)) as u16);
__init[77].max_bw = (((320 as i32)) as u16);
__init[78].center_freq = (((6655 as i32)) as u32);
__init[78].chan_num = (((141 as i32)) as u8);
__init[78].min_bw = (((2 as i32)) as u16);
__init[78].max_bw = (((320 as i32)) as u16);
__init[79].center_freq = (((6675 as i32)) as u32);
__init[79].chan_num = (((145 as i32)) as u8);
__init[79].min_bw = (((2 as i32)) as u16);
__init[79].max_bw = (((320 as i32)) as u16);
__init[80].center_freq = (((6695 as i32)) as u32);
__init[80].chan_num = (((149 as i32)) as u8);
__init[80].min_bw = (((2 as i32)) as u16);
__init[80].max_bw = (((320 as i32)) as u16);
__init[81].center_freq = (((6715 as i32)) as u32);
__init[81].chan_num = (((153 as i32)) as u8);
__init[81].min_bw = (((2 as i32)) as u16);
__init[81].max_bw = (((320 as i32)) as u16);
__init[82].center_freq = (((6735 as i32)) as u32);
__init[82].chan_num = (((157 as i32)) as u8);
__init[82].min_bw = (((2 as i32)) as u16);
__init[82].max_bw = (((320 as i32)) as u16);
__init[83].center_freq = (((6755 as i32)) as u32);
__init[83].chan_num = (((161 as i32)) as u8);
__init[83].min_bw = (((2 as i32)) as u16);
__init[83].max_bw = (((320 as i32)) as u16);
__init[84].center_freq = (((6775 as i32)) as u32);
__init[84].chan_num = (((165 as i32)) as u8);
__init[84].min_bw = (((2 as i32)) as u16);
__init[84].max_bw = (((320 as i32)) as u16);
__init[85].center_freq = (((6795 as i32)) as u32);
__init[85].chan_num = (((169 as i32)) as u8);
__init[85].min_bw = (((2 as i32)) as u16);
__init[85].max_bw = (((320 as i32)) as u16);
__init[86].center_freq = (((6815 as i32)) as u32);
__init[86].chan_num = (((173 as i32)) as u8);
__init[86].min_bw = (((2 as i32)) as u16);
__init[86].max_bw = (((320 as i32)) as u16);
__init[87].center_freq = (((6835 as i32)) as u32);
__init[87].chan_num = (((177 as i32)) as u8);
__init[87].min_bw = (((2 as i32)) as u16);
__init[87].max_bw = (((320 as i32)) as u16);
__init[88].center_freq = (((6855 as i32)) as u32);
__init[88].chan_num = (((181 as i32)) as u8);
__init[88].min_bw = (((2 as i32)) as u16);
__init[88].max_bw = (((320 as i32)) as u16);
__init[89].center_freq = (((6875 as i32)) as u32);
__init[89].chan_num = (((185 as i32)) as u8);
__init[89].min_bw = (((2 as i32)) as u16);
__init[89].max_bw = (((320 as i32)) as u16);
__init[90].center_freq = (((6895 as i32)) as u32);
__init[90].chan_num = (((189 as i32)) as u8);
__init[90].min_bw = (((2 as i32)) as u16);
__init[90].max_bw = (((320 as i32)) as u16);
__init[91].center_freq = (((6915 as i32)) as u32);
__init[91].chan_num = (((193 as i32)) as u8);
__init[91].min_bw = (((2 as i32)) as u16);
__init[91].max_bw = (((320 as i32)) as u16);
__init[92].center_freq = (((6935 as i32)) as u32);
__init[92].chan_num = (((197 as i32)) as u8);
__init[92].min_bw = (((2 as i32)) as u16);
__init[92].max_bw = (((320 as i32)) as u16);
__init[93].center_freq = (((6955 as i32)) as u32);
__init[93].chan_num = (((201 as i32)) as u8);
__init[93].min_bw = (((2 as i32)) as u16);
__init[93].max_bw = (((320 as i32)) as u16);
__init[94].center_freq = (((6975 as i32)) as u32);
__init[94].chan_num = (((205 as i32)) as u8);
__init[94].min_bw = (((2 as i32)) as u16);
__init[94].max_bw = (((320 as i32)) as u16);
__init[95].center_freq = (((6995 as i32)) as u32);
__init[95].chan_num = (((209 as i32)) as u8);
__init[95].min_bw = (((2 as i32)) as u16);
__init[95].max_bw = (((320 as i32)) as u16);
__init[96].center_freq = (((7015 as i32)) as u32);
__init[96].chan_num = (((213 as i32)) as u8);
__init[96].min_bw = (((2 as i32)) as u16);
__init[96].max_bw = (((320 as i32)) as u16);
__init[97].center_freq = (((7035 as i32)) as u32);
__init[97].chan_num = (((217 as i32)) as u8);
__init[97].min_bw = (((2 as i32)) as u16);
__init[97].max_bw = (((320 as i32)) as u16);
__init[98].center_freq = (((7055 as i32)) as u32);
__init[98].chan_num = (((221 as i32)) as u8);
__init[98].min_bw = (((2 as i32)) as u16);
__init[98].max_bw = (((320 as i32)) as u16);
__init[99].center_freq = (((7075 as i32)) as u32);
__init[99].chan_num = (((225 as i32)) as u8);
__init[99].min_bw = (((2 as i32)) as u16);
__init[99].max_bw = (((160 as i32)) as u16);
__init[100].center_freq = (((7095 as i32)) as u32);
__init[100].chan_num = (((229 as i32)) as u8);
__init[100].min_bw = (((2 as i32)) as u16);
__init[100].max_bw = (((160 as i32)) as u16);
__init[101].center_freq = (((7115 as i32)) as u32);
__init[101].chan_num = (((233 as i32)) as u8);
__init[101].min_bw = (((2 as i32)) as u16);
__init[101].max_bw = (((160 as i32)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static channel_map_jp: [chan_map; 102] = unsafe { { let mut __init: [chan_map; 102] = core::mem::zeroed();
__init[0].center_freq = (((2412 as i32)) as u32);
__init[0].chan_num = (((1 as i32)) as u8);
__init[0].min_bw = (((20 as i32)) as u16);
__init[0].max_bw = (((40 as i32)) as u16);
__init[1].center_freq = (((2417 as i32)) as u32);
__init[1].chan_num = (((2 as i32)) as u8);
__init[1].min_bw = (((20 as i32)) as u16);
__init[1].max_bw = (((40 as i32)) as u16);
__init[2].center_freq = (((2422 as i32)) as u32);
__init[2].chan_num = (((3 as i32)) as u8);
__init[2].min_bw = (((20 as i32)) as u16);
__init[2].max_bw = (((40 as i32)) as u16);
__init[3].center_freq = (((2427 as i32)) as u32);
__init[3].chan_num = (((4 as i32)) as u8);
__init[3].min_bw = (((20 as i32)) as u16);
__init[3].max_bw = (((40 as i32)) as u16);
__init[4].center_freq = (((2432 as i32)) as u32);
__init[4].chan_num = (((5 as i32)) as u8);
__init[4].min_bw = (((20 as i32)) as u16);
__init[4].max_bw = (((40 as i32)) as u16);
__init[5].center_freq = (((2437 as i32)) as u32);
__init[5].chan_num = (((6 as i32)) as u8);
__init[5].min_bw = (((20 as i32)) as u16);
__init[5].max_bw = (((40 as i32)) as u16);
__init[6].center_freq = (((2442 as i32)) as u32);
__init[6].chan_num = (((7 as i32)) as u8);
__init[6].min_bw = (((20 as i32)) as u16);
__init[6].max_bw = (((40 as i32)) as u16);
__init[7].center_freq = (((2447 as i32)) as u32);
__init[7].chan_num = (((8 as i32)) as u8);
__init[7].min_bw = (((20 as i32)) as u16);
__init[7].max_bw = (((40 as i32)) as u16);
__init[8].center_freq = (((2452 as i32)) as u32);
__init[8].chan_num = (((9 as i32)) as u8);
__init[8].min_bw = (((20 as i32)) as u16);
__init[8].max_bw = (((40 as i32)) as u16);
__init[9].center_freq = (((2457 as i32)) as u32);
__init[9].chan_num = (((10 as i32)) as u8);
__init[9].min_bw = (((20 as i32)) as u16);
__init[9].max_bw = (((40 as i32)) as u16);
__init[10].center_freq = (((2462 as i32)) as u32);
__init[10].chan_num = (((11 as i32)) as u8);
__init[10].min_bw = (((20 as i32)) as u16);
__init[10].max_bw = (((40 as i32)) as u16);
__init[11].center_freq = (((2467 as i32)) as u32);
__init[11].chan_num = (((12 as i32)) as u8);
__init[11].min_bw = (((20 as i32)) as u16);
__init[11].max_bw = (((40 as i32)) as u16);
__init[12].center_freq = (((2472 as i32)) as u32);
__init[12].chan_num = (((13 as i32)) as u8);
__init[12].min_bw = (((20 as i32)) as u16);
__init[12].max_bw = (((40 as i32)) as u16);
__init[13].center_freq = (((2484 as i32)) as u32);
__init[13].chan_num = (((14 as i32)) as u8);
__init[13].min_bw = (((20 as i32)) as u16);
__init[13].max_bw = (((20 as i32)) as u16);
__init[14].center_freq = (((5180 as i32)) as u32);
__init[14].chan_num = (((36 as i32)) as u8);
__init[14].min_bw = (((2 as i32)) as u16);
__init[14].max_bw = (((160 as i32)) as u16);
__init[15].center_freq = (((5200 as i32)) as u32);
__init[15].chan_num = (((40 as i32)) as u8);
__init[15].min_bw = (((2 as i32)) as u16);
__init[15].max_bw = (((160 as i32)) as u16);
__init[16].center_freq = (((5220 as i32)) as u32);
__init[16].chan_num = (((44 as i32)) as u8);
__init[16].min_bw = (((2 as i32)) as u16);
__init[16].max_bw = (((160 as i32)) as u16);
__init[17].center_freq = (((5240 as i32)) as u32);
__init[17].chan_num = (((48 as i32)) as u8);
__init[17].min_bw = (((2 as i32)) as u16);
__init[17].max_bw = (((160 as i32)) as u16);
__init[18].center_freq = (((5260 as i32)) as u32);
__init[18].chan_num = (((52 as i32)) as u8);
__init[18].min_bw = (((2 as i32)) as u16);
__init[18].max_bw = (((160 as i32)) as u16);
__init[19].center_freq = (((5280 as i32)) as u32);
__init[19].chan_num = (((56 as i32)) as u8);
__init[19].min_bw = (((2 as i32)) as u16);
__init[19].max_bw = (((160 as i32)) as u16);
__init[20].center_freq = (((5300 as i32)) as u32);
__init[20].chan_num = (((60 as i32)) as u8);
__init[20].min_bw = (((2 as i32)) as u16);
__init[20].max_bw = (((160 as i32)) as u16);
__init[21].center_freq = (((5320 as i32)) as u32);
__init[21].chan_num = (((64 as i32)) as u8);
__init[21].min_bw = (((2 as i32)) as u16);
__init[21].max_bw = (((160 as i32)) as u16);
__init[22].center_freq = (((5500 as i32)) as u32);
__init[22].chan_num = (((100 as i32)) as u8);
__init[22].min_bw = (((2 as i32)) as u16);
__init[22].max_bw = (((240 as i32)) as u16);
__init[23].center_freq = (((5520 as i32)) as u32);
__init[23].chan_num = (((104 as i32)) as u8);
__init[23].min_bw = (((2 as i32)) as u16);
__init[23].max_bw = (((240 as i32)) as u16);
__init[24].center_freq = (((5540 as i32)) as u32);
__init[24].chan_num = (((108 as i32)) as u8);
__init[24].min_bw = (((2 as i32)) as u16);
__init[24].max_bw = (((240 as i32)) as u16);
__init[25].center_freq = (((5560 as i32)) as u32);
__init[25].chan_num = (((112 as i32)) as u8);
__init[25].min_bw = (((2 as i32)) as u16);
__init[25].max_bw = (((240 as i32)) as u16);
__init[26].center_freq = (((5580 as i32)) as u32);
__init[26].chan_num = (((116 as i32)) as u8);
__init[26].min_bw = (((2 as i32)) as u16);
__init[26].max_bw = (((240 as i32)) as u16);
__init[27].center_freq = (((5600 as i32)) as u32);
__init[27].chan_num = (((120 as i32)) as u8);
__init[27].min_bw = (((2 as i32)) as u16);
__init[27].max_bw = (((240 as i32)) as u16);
__init[28].center_freq = (((5620 as i32)) as u32);
__init[28].chan_num = (((124 as i32)) as u8);
__init[28].min_bw = (((2 as i32)) as u16);
__init[28].max_bw = (((240 as i32)) as u16);
__init[29].center_freq = (((5640 as i32)) as u32);
__init[29].chan_num = (((128 as i32)) as u8);
__init[29].min_bw = (((2 as i32)) as u16);
__init[29].max_bw = (((240 as i32)) as u16);
__init[30].center_freq = (((5660 as i32)) as u32);
__init[30].chan_num = (((132 as i32)) as u8);
__init[30].min_bw = (((2 as i32)) as u16);
__init[30].max_bw = (((240 as i32)) as u16);
__init[31].center_freq = (((5680 as i32)) as u32);
__init[31].chan_num = (((136 as i32)) as u8);
__init[31].min_bw = (((2 as i32)) as u16);
__init[31].max_bw = (((240 as i32)) as u16);
__init[32].center_freq = (((5700 as i32)) as u32);
__init[32].chan_num = (((140 as i32)) as u8);
__init[32].min_bw = (((2 as i32)) as u16);
__init[32].max_bw = (((240 as i32)) as u16);
__init[33].center_freq = (((5720 as i32)) as u32);
__init[33].chan_num = (((144 as i32)) as u8);
__init[33].min_bw = (((2 as i32)) as u16);
__init[33].max_bw = (((240 as i32)) as u16);
__init[34].center_freq = (((5745 as i32)) as u32);
__init[34].chan_num = (((149 as i32)) as u8);
__init[34].min_bw = (((2 as i32)) as u16);
__init[34].max_bw = (((160 as i32)) as u16);
__init[35].center_freq = (((5765 as i32)) as u32);
__init[35].chan_num = (((153 as i32)) as u8);
__init[35].min_bw = (((2 as i32)) as u16);
__init[35].max_bw = (((160 as i32)) as u16);
__init[36].center_freq = (((5785 as i32)) as u32);
__init[36].chan_num = (((157 as i32)) as u8);
__init[36].min_bw = (((2 as i32)) as u16);
__init[36].max_bw = (((160 as i32)) as u16);
__init[37].center_freq = (((5805 as i32)) as u32);
__init[37].chan_num = (((161 as i32)) as u8);
__init[37].min_bw = (((2 as i32)) as u16);
__init[37].max_bw = (((160 as i32)) as u16);
__init[38].center_freq = (((5825 as i32)) as u32);
__init[38].chan_num = (((165 as i32)) as u8);
__init[38].min_bw = (((2 as i32)) as u16);
__init[38].max_bw = (((160 as i32)) as u16);
__init[39].center_freq = (((5845 as i32)) as u32);
__init[39].chan_num = (((169 as i32)) as u8);
__init[39].min_bw = (((2 as i32)) as u16);
__init[39].max_bw = (((160 as i32)) as u16);
__init[40].center_freq = (((5865 as i32)) as u32);
__init[40].chan_num = (0 as u8);
__init[40].min_bw = (((2 as i32)) as u16);
__init[40].max_bw = (((160 as i32)) as u16);
__init[41].center_freq = (((5885 as i32)) as u32);
__init[41].chan_num = (0 as u8);
__init[41].min_bw = (((2 as i32)) as u16);
__init[41].max_bw = (((160 as i32)) as u16);
__init[42].center_freq = (((5935 as i32)) as u32);
__init[42].chan_num = (((2 as i32)) as u8);
__init[42].min_bw = (((2 as i32)) as u16);
__init[42].max_bw = (((20 as i32)) as u16);
__init[43].center_freq = (((5955 as i32)) as u32);
__init[43].chan_num = (((1 as i32)) as u8);
__init[43].min_bw = (((2 as i32)) as u16);
__init[43].max_bw = (((320 as i32)) as u16);
__init[44].center_freq = (((5975 as i32)) as u32);
__init[44].chan_num = (((5 as i32)) as u8);
__init[44].min_bw = (((2 as i32)) as u16);
__init[44].max_bw = (((320 as i32)) as u16);
__init[45].center_freq = (((5995 as i32)) as u32);
__init[45].chan_num = (((9 as i32)) as u8);
__init[45].min_bw = (((2 as i32)) as u16);
__init[45].max_bw = (((320 as i32)) as u16);
__init[46].center_freq = (((6015 as i32)) as u32);
__init[46].chan_num = (((13 as i32)) as u8);
__init[46].min_bw = (((2 as i32)) as u16);
__init[46].max_bw = (((320 as i32)) as u16);
__init[47].center_freq = (((6035 as i32)) as u32);
__init[47].chan_num = (((17 as i32)) as u8);
__init[47].min_bw = (((2 as i32)) as u16);
__init[47].max_bw = (((320 as i32)) as u16);
__init[48].center_freq = (((6055 as i32)) as u32);
__init[48].chan_num = (((21 as i32)) as u8);
__init[48].min_bw = (((2 as i32)) as u16);
__init[48].max_bw = (((320 as i32)) as u16);
__init[49].center_freq = (((6075 as i32)) as u32);
__init[49].chan_num = (((25 as i32)) as u8);
__init[49].min_bw = (((2 as i32)) as u16);
__init[49].max_bw = (((320 as i32)) as u16);
__init[50].center_freq = (((6095 as i32)) as u32);
__init[50].chan_num = (((29 as i32)) as u8);
__init[50].min_bw = (((2 as i32)) as u16);
__init[50].max_bw = (((320 as i32)) as u16);
__init[51].center_freq = (((6115 as i32)) as u32);
__init[51].chan_num = (((33 as i32)) as u8);
__init[51].min_bw = (((2 as i32)) as u16);
__init[51].max_bw = (((320 as i32)) as u16);
__init[52].center_freq = (((6135 as i32)) as u32);
__init[52].chan_num = (((37 as i32)) as u8);
__init[52].min_bw = (((2 as i32)) as u16);
__init[52].max_bw = (((320 as i32)) as u16);
__init[53].center_freq = (((6155 as i32)) as u32);
__init[53].chan_num = (((41 as i32)) as u8);
__init[53].min_bw = (((2 as i32)) as u16);
__init[53].max_bw = (((320 as i32)) as u16);
__init[54].center_freq = (((6175 as i32)) as u32);
__init[54].chan_num = (((45 as i32)) as u8);
__init[54].min_bw = (((2 as i32)) as u16);
__init[54].max_bw = (((320 as i32)) as u16);
__init[55].center_freq = (((6195 as i32)) as u32);
__init[55].chan_num = (((49 as i32)) as u8);
__init[55].min_bw = (((2 as i32)) as u16);
__init[55].max_bw = (((320 as i32)) as u16);
__init[56].center_freq = (((6215 as i32)) as u32);
__init[56].chan_num = (((53 as i32)) as u8);
__init[56].min_bw = (((2 as i32)) as u16);
__init[56].max_bw = (((320 as i32)) as u16);
__init[57].center_freq = (((6235 as i32)) as u32);
__init[57].chan_num = (((57 as i32)) as u8);
__init[57].min_bw = (((2 as i32)) as u16);
__init[57].max_bw = (((320 as i32)) as u16);
__init[58].center_freq = (((6255 as i32)) as u32);
__init[58].chan_num = (((61 as i32)) as u8);
__init[58].min_bw = (((2 as i32)) as u16);
__init[58].max_bw = (((320 as i32)) as u16);
__init[59].center_freq = (((6275 as i32)) as u32);
__init[59].chan_num = (((65 as i32)) as u8);
__init[59].min_bw = (((2 as i32)) as u16);
__init[59].max_bw = (((320 as i32)) as u16);
__init[60].center_freq = (((6295 as i32)) as u32);
__init[60].chan_num = (((69 as i32)) as u8);
__init[60].min_bw = (((2 as i32)) as u16);
__init[60].max_bw = (((320 as i32)) as u16);
__init[61].center_freq = (((6315 as i32)) as u32);
__init[61].chan_num = (((73 as i32)) as u8);
__init[61].min_bw = (((2 as i32)) as u16);
__init[61].max_bw = (((320 as i32)) as u16);
__init[62].center_freq = (((6335 as i32)) as u32);
__init[62].chan_num = (((77 as i32)) as u8);
__init[62].min_bw = (((2 as i32)) as u16);
__init[62].max_bw = (((320 as i32)) as u16);
__init[63].center_freq = (((6355 as i32)) as u32);
__init[63].chan_num = (((81 as i32)) as u8);
__init[63].min_bw = (((2 as i32)) as u16);
__init[63].max_bw = (((320 as i32)) as u16);
__init[64].center_freq = (((6375 as i32)) as u32);
__init[64].chan_num = (((85 as i32)) as u8);
__init[64].min_bw = (((2 as i32)) as u16);
__init[64].max_bw = (((320 as i32)) as u16);
__init[65].center_freq = (((6395 as i32)) as u32);
__init[65].chan_num = (((89 as i32)) as u8);
__init[65].min_bw = (((2 as i32)) as u16);
__init[65].max_bw = (((320 as i32)) as u16);
__init[66].center_freq = (((6415 as i32)) as u32);
__init[66].chan_num = (((93 as i32)) as u8);
__init[66].min_bw = (((2 as i32)) as u16);
__init[66].max_bw = (((320 as i32)) as u16);
__init[67].center_freq = (((6435 as i32)) as u32);
__init[67].chan_num = (((97 as i32)) as u8);
__init[67].min_bw = (((2 as i32)) as u16);
__init[67].max_bw = (((320 as i32)) as u16);
__init[68].center_freq = (((6455 as i32)) as u32);
__init[68].chan_num = (((101 as i32)) as u8);
__init[68].min_bw = (((2 as i32)) as u16);
__init[68].max_bw = (((320 as i32)) as u16);
__init[69].center_freq = (((6475 as i32)) as u32);
__init[69].chan_num = (((105 as i32)) as u8);
__init[69].min_bw = (((2 as i32)) as u16);
__init[69].max_bw = (((320 as i32)) as u16);
__init[70].center_freq = (((6495 as i32)) as u32);
__init[70].chan_num = (((109 as i32)) as u8);
__init[70].min_bw = (((2 as i32)) as u16);
__init[70].max_bw = (((320 as i32)) as u16);
__init[71].center_freq = (((6515 as i32)) as u32);
__init[71].chan_num = (((113 as i32)) as u8);
__init[71].min_bw = (((2 as i32)) as u16);
__init[71].max_bw = (((320 as i32)) as u16);
__init[72].center_freq = (((6535 as i32)) as u32);
__init[72].chan_num = (((117 as i32)) as u8);
__init[72].min_bw = (((2 as i32)) as u16);
__init[72].max_bw = (((320 as i32)) as u16);
__init[73].center_freq = (((6555 as i32)) as u32);
__init[73].chan_num = (((121 as i32)) as u8);
__init[73].min_bw = (((2 as i32)) as u16);
__init[73].max_bw = (((320 as i32)) as u16);
__init[74].center_freq = (((6575 as i32)) as u32);
__init[74].chan_num = (((125 as i32)) as u8);
__init[74].min_bw = (((2 as i32)) as u16);
__init[74].max_bw = (((320 as i32)) as u16);
__init[75].center_freq = (((6595 as i32)) as u32);
__init[75].chan_num = (((129 as i32)) as u8);
__init[75].min_bw = (((2 as i32)) as u16);
__init[75].max_bw = (((320 as i32)) as u16);
__init[76].center_freq = (((6615 as i32)) as u32);
__init[76].chan_num = (((133 as i32)) as u8);
__init[76].min_bw = (((2 as i32)) as u16);
__init[76].max_bw = (((320 as i32)) as u16);
__init[77].center_freq = (((6635 as i32)) as u32);
__init[77].chan_num = (((137 as i32)) as u8);
__init[77].min_bw = (((2 as i32)) as u16);
__init[77].max_bw = (((320 as i32)) as u16);
__init[78].center_freq = (((6655 as i32)) as u32);
__init[78].chan_num = (((141 as i32)) as u8);
__init[78].min_bw = (((2 as i32)) as u16);
__init[78].max_bw = (((320 as i32)) as u16);
__init[79].center_freq = (((6675 as i32)) as u32);
__init[79].chan_num = (((145 as i32)) as u8);
__init[79].min_bw = (((2 as i32)) as u16);
__init[79].max_bw = (((320 as i32)) as u16);
__init[80].center_freq = (((6695 as i32)) as u32);
__init[80].chan_num = (((149 as i32)) as u8);
__init[80].min_bw = (((2 as i32)) as u16);
__init[80].max_bw = (((320 as i32)) as u16);
__init[81].center_freq = (((6715 as i32)) as u32);
__init[81].chan_num = (((153 as i32)) as u8);
__init[81].min_bw = (((2 as i32)) as u16);
__init[81].max_bw = (((320 as i32)) as u16);
__init[82].center_freq = (((6735 as i32)) as u32);
__init[82].chan_num = (((157 as i32)) as u8);
__init[82].min_bw = (((2 as i32)) as u16);
__init[82].max_bw = (((320 as i32)) as u16);
__init[83].center_freq = (((6755 as i32)) as u32);
__init[83].chan_num = (((161 as i32)) as u8);
__init[83].min_bw = (((2 as i32)) as u16);
__init[83].max_bw = (((320 as i32)) as u16);
__init[84].center_freq = (((6775 as i32)) as u32);
__init[84].chan_num = (((165 as i32)) as u8);
__init[84].min_bw = (((2 as i32)) as u16);
__init[84].max_bw = (((320 as i32)) as u16);
__init[85].center_freq = (((6795 as i32)) as u32);
__init[85].chan_num = (((169 as i32)) as u8);
__init[85].min_bw = (((2 as i32)) as u16);
__init[85].max_bw = (((320 as i32)) as u16);
__init[86].center_freq = (((6815 as i32)) as u32);
__init[86].chan_num = (((173 as i32)) as u8);
__init[86].min_bw = (((2 as i32)) as u16);
__init[86].max_bw = (((320 as i32)) as u16);
__init[87].center_freq = (((6835 as i32)) as u32);
__init[87].chan_num = (((177 as i32)) as u8);
__init[87].min_bw = (((2 as i32)) as u16);
__init[87].max_bw = (((320 as i32)) as u16);
__init[88].center_freq = (((6855 as i32)) as u32);
__init[88].chan_num = (((181 as i32)) as u8);
__init[88].min_bw = (((2 as i32)) as u16);
__init[88].max_bw = (((320 as i32)) as u16);
__init[89].center_freq = (((6875 as i32)) as u32);
__init[89].chan_num = (((185 as i32)) as u8);
__init[89].min_bw = (((2 as i32)) as u16);
__init[89].max_bw = (((320 as i32)) as u16);
__init[90].center_freq = (((6895 as i32)) as u32);
__init[90].chan_num = (((189 as i32)) as u8);
__init[90].min_bw = (((2 as i32)) as u16);
__init[90].max_bw = (((320 as i32)) as u16);
__init[91].center_freq = (((6915 as i32)) as u32);
__init[91].chan_num = (((193 as i32)) as u8);
__init[91].min_bw = (((2 as i32)) as u16);
__init[91].max_bw = (((320 as i32)) as u16);
__init[92].center_freq = (((6935 as i32)) as u32);
__init[92].chan_num = (((197 as i32)) as u8);
__init[92].min_bw = (((2 as i32)) as u16);
__init[92].max_bw = (((320 as i32)) as u16);
__init[93].center_freq = (((6955 as i32)) as u32);
__init[93].chan_num = (((201 as i32)) as u8);
__init[93].min_bw = (((2 as i32)) as u16);
__init[93].max_bw = (((320 as i32)) as u16);
__init[94].center_freq = (((6975 as i32)) as u32);
__init[94].chan_num = (((205 as i32)) as u8);
__init[94].min_bw = (((2 as i32)) as u16);
__init[94].max_bw = (((320 as i32)) as u16);
__init[95].center_freq = (((6995 as i32)) as u32);
__init[95].chan_num = (((209 as i32)) as u8);
__init[95].min_bw = (((2 as i32)) as u16);
__init[95].max_bw = (((320 as i32)) as u16);
__init[96].center_freq = (((7015 as i32)) as u32);
__init[96].chan_num = (((213 as i32)) as u8);
__init[96].min_bw = (((2 as i32)) as u16);
__init[96].max_bw = (((320 as i32)) as u16);
__init[97].center_freq = (((7035 as i32)) as u32);
__init[97].chan_num = (((217 as i32)) as u8);
__init[97].min_bw = (((2 as i32)) as u16);
__init[97].max_bw = (((320 as i32)) as u16);
__init[98].center_freq = (((7055 as i32)) as u32);
__init[98].chan_num = (((221 as i32)) as u8);
__init[98].min_bw = (((2 as i32)) as u16);
__init[98].max_bw = (((320 as i32)) as u16);
__init[99].center_freq = (((7075 as i32)) as u32);
__init[99].chan_num = (((225 as i32)) as u8);
__init[99].min_bw = (((2 as i32)) as u16);
__init[99].max_bw = (((160 as i32)) as u16);
__init[100].center_freq = (((7095 as i32)) as u32);
__init[100].chan_num = (((229 as i32)) as u8);
__init[100].min_bw = (((2 as i32)) as u16);
__init[100].max_bw = (((160 as i32)) as u16);
__init[101].center_freq = (((7115 as i32)) as u32);
__init[101].chan_num = (((233 as i32)) as u8);
__init[101].min_bw = (((2 as i32)) as u16);
__init[101].max_bw = (((160 as i32)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static channel_map_global: [chan_map; 102] = unsafe { { let mut __init: [chan_map; 102] = core::mem::zeroed();
__init[0].center_freq = (((2412 as i32)) as u32);
__init[0].chan_num = (((1 as i32)) as u8);
__init[0].min_bw = (((20 as i32)) as u16);
__init[0].max_bw = (((40 as i32)) as u16);
__init[1].center_freq = (((2417 as i32)) as u32);
__init[1].chan_num = (((2 as i32)) as u8);
__init[1].min_bw = (((20 as i32)) as u16);
__init[1].max_bw = (((40 as i32)) as u16);
__init[2].center_freq = (((2422 as i32)) as u32);
__init[2].chan_num = (((3 as i32)) as u8);
__init[2].min_bw = (((20 as i32)) as u16);
__init[2].max_bw = (((40 as i32)) as u16);
__init[3].center_freq = (((2427 as i32)) as u32);
__init[3].chan_num = (((4 as i32)) as u8);
__init[3].min_bw = (((20 as i32)) as u16);
__init[3].max_bw = (((40 as i32)) as u16);
__init[4].center_freq = (((2432 as i32)) as u32);
__init[4].chan_num = (((5 as i32)) as u8);
__init[4].min_bw = (((20 as i32)) as u16);
__init[4].max_bw = (((40 as i32)) as u16);
__init[5].center_freq = (((2437 as i32)) as u32);
__init[5].chan_num = (((6 as i32)) as u8);
__init[5].min_bw = (((20 as i32)) as u16);
__init[5].max_bw = (((40 as i32)) as u16);
__init[6].center_freq = (((2442 as i32)) as u32);
__init[6].chan_num = (((7 as i32)) as u8);
__init[6].min_bw = (((20 as i32)) as u16);
__init[6].max_bw = (((40 as i32)) as u16);
__init[7].center_freq = (((2447 as i32)) as u32);
__init[7].chan_num = (((8 as i32)) as u8);
__init[7].min_bw = (((20 as i32)) as u16);
__init[7].max_bw = (((40 as i32)) as u16);
__init[8].center_freq = (((2452 as i32)) as u32);
__init[8].chan_num = (((9 as i32)) as u8);
__init[8].min_bw = (((20 as i32)) as u16);
__init[8].max_bw = (((40 as i32)) as u16);
__init[9].center_freq = (((2457 as i32)) as u32);
__init[9].chan_num = (((10 as i32)) as u8);
__init[9].min_bw = (((20 as i32)) as u16);
__init[9].max_bw = (((40 as i32)) as u16);
__init[10].center_freq = (((2462 as i32)) as u32);
__init[10].chan_num = (((11 as i32)) as u8);
__init[10].min_bw = (((20 as i32)) as u16);
__init[10].max_bw = (((40 as i32)) as u16);
__init[11].center_freq = (((2467 as i32)) as u32);
__init[11].chan_num = (((12 as i32)) as u8);
__init[11].min_bw = (((20 as i32)) as u16);
__init[11].max_bw = (((40 as i32)) as u16);
__init[12].center_freq = (((2472 as i32)) as u32);
__init[12].chan_num = (((13 as i32)) as u8);
__init[12].min_bw = (((20 as i32)) as u16);
__init[12].max_bw = (((40 as i32)) as u16);
__init[13].center_freq = (((2484 as i32)) as u32);
__init[13].chan_num = (((14 as i32)) as u8);
__init[13].min_bw = (((20 as i32)) as u16);
__init[13].max_bw = (((20 as i32)) as u16);
__init[14].center_freq = (((5180 as i32)) as u32);
__init[14].chan_num = (((36 as i32)) as u8);
__init[14].min_bw = (((2 as i32)) as u16);
__init[14].max_bw = (((160 as i32)) as u16);
__init[15].center_freq = (((5200 as i32)) as u32);
__init[15].chan_num = (((40 as i32)) as u8);
__init[15].min_bw = (((2 as i32)) as u16);
__init[15].max_bw = (((160 as i32)) as u16);
__init[16].center_freq = (((5220 as i32)) as u32);
__init[16].chan_num = (((44 as i32)) as u8);
__init[16].min_bw = (((2 as i32)) as u16);
__init[16].max_bw = (((160 as i32)) as u16);
__init[17].center_freq = (((5240 as i32)) as u32);
__init[17].chan_num = (((48 as i32)) as u8);
__init[17].min_bw = (((2 as i32)) as u16);
__init[17].max_bw = (((160 as i32)) as u16);
__init[18].center_freq = (((5260 as i32)) as u32);
__init[18].chan_num = (((52 as i32)) as u8);
__init[18].min_bw = (((2 as i32)) as u16);
__init[18].max_bw = (((160 as i32)) as u16);
__init[19].center_freq = (((5280 as i32)) as u32);
__init[19].chan_num = (((56 as i32)) as u8);
__init[19].min_bw = (((2 as i32)) as u16);
__init[19].max_bw = (((160 as i32)) as u16);
__init[20].center_freq = (((5300 as i32)) as u32);
__init[20].chan_num = (((60 as i32)) as u8);
__init[20].min_bw = (((2 as i32)) as u16);
__init[20].max_bw = (((160 as i32)) as u16);
__init[21].center_freq = (((5320 as i32)) as u32);
__init[21].chan_num = (((64 as i32)) as u8);
__init[21].min_bw = (((2 as i32)) as u16);
__init[21].max_bw = (((160 as i32)) as u16);
__init[22].center_freq = (((5500 as i32)) as u32);
__init[22].chan_num = (((100 as i32)) as u8);
__init[22].min_bw = (((2 as i32)) as u16);
__init[22].max_bw = (((240 as i32)) as u16);
__init[23].center_freq = (((5520 as i32)) as u32);
__init[23].chan_num = (((104 as i32)) as u8);
__init[23].min_bw = (((2 as i32)) as u16);
__init[23].max_bw = (((240 as i32)) as u16);
__init[24].center_freq = (((5540 as i32)) as u32);
__init[24].chan_num = (((108 as i32)) as u8);
__init[24].min_bw = (((2 as i32)) as u16);
__init[24].max_bw = (((240 as i32)) as u16);
__init[25].center_freq = (((5560 as i32)) as u32);
__init[25].chan_num = (((112 as i32)) as u8);
__init[25].min_bw = (((2 as i32)) as u16);
__init[25].max_bw = (((240 as i32)) as u16);
__init[26].center_freq = (((5580 as i32)) as u32);
__init[26].chan_num = (((116 as i32)) as u8);
__init[26].min_bw = (((2 as i32)) as u16);
__init[26].max_bw = (((240 as i32)) as u16);
__init[27].center_freq = (((5600 as i32)) as u32);
__init[27].chan_num = (((120 as i32)) as u8);
__init[27].min_bw = (((2 as i32)) as u16);
__init[27].max_bw = (((240 as i32)) as u16);
__init[28].center_freq = (((5620 as i32)) as u32);
__init[28].chan_num = (((124 as i32)) as u8);
__init[28].min_bw = (((2 as i32)) as u16);
__init[28].max_bw = (((240 as i32)) as u16);
__init[29].center_freq = (((5640 as i32)) as u32);
__init[29].chan_num = (((128 as i32)) as u8);
__init[29].min_bw = (((2 as i32)) as u16);
__init[29].max_bw = (((240 as i32)) as u16);
__init[30].center_freq = (((5660 as i32)) as u32);
__init[30].chan_num = (((132 as i32)) as u8);
__init[30].min_bw = (((2 as i32)) as u16);
__init[30].max_bw = (((240 as i32)) as u16);
__init[31].center_freq = (((5680 as i32)) as u32);
__init[31].chan_num = (((136 as i32)) as u8);
__init[31].min_bw = (((2 as i32)) as u16);
__init[31].max_bw = (((240 as i32)) as u16);
__init[32].center_freq = (((5700 as i32)) as u32);
__init[32].chan_num = (((140 as i32)) as u8);
__init[32].min_bw = (((2 as i32)) as u16);
__init[32].max_bw = (((240 as i32)) as u16);
__init[33].center_freq = (((5720 as i32)) as u32);
__init[33].chan_num = (((144 as i32)) as u8);
__init[33].min_bw = (((2 as i32)) as u16);
__init[33].max_bw = (((240 as i32)) as u16);
__init[34].center_freq = (((5745 as i32)) as u32);
__init[34].chan_num = (((149 as i32)) as u8);
__init[34].min_bw = (((2 as i32)) as u16);
__init[34].max_bw = (((160 as i32)) as u16);
__init[35].center_freq = (((5765 as i32)) as u32);
__init[35].chan_num = (((153 as i32)) as u8);
__init[35].min_bw = (((2 as i32)) as u16);
__init[35].max_bw = (((160 as i32)) as u16);
__init[36].center_freq = (((5785 as i32)) as u32);
__init[36].chan_num = (((157 as i32)) as u8);
__init[36].min_bw = (((2 as i32)) as u16);
__init[36].max_bw = (((160 as i32)) as u16);
__init[37].center_freq = (((5805 as i32)) as u32);
__init[37].chan_num = (((161 as i32)) as u8);
__init[37].min_bw = (((2 as i32)) as u16);
__init[37].max_bw = (((160 as i32)) as u16);
__init[38].center_freq = (((5825 as i32)) as u32);
__init[38].chan_num = (((165 as i32)) as u8);
__init[38].min_bw = (((2 as i32)) as u16);
__init[38].max_bw = (((160 as i32)) as u16);
__init[39].center_freq = (((5845 as i32)) as u32);
__init[39].chan_num = (((169 as i32)) as u8);
__init[39].min_bw = (((2 as i32)) as u16);
__init[39].max_bw = (((160 as i32)) as u16);
__init[40].center_freq = (((5865 as i32)) as u32);
__init[40].chan_num = (((173 as i32)) as u8);
__init[40].min_bw = (((2 as i32)) as u16);
__init[40].max_bw = (((160 as i32)) as u16);
__init[41].center_freq = (((5885 as i32)) as u32);
__init[41].chan_num = (0 as u8);
__init[41].min_bw = (((2 as i32)) as u16);
__init[41].max_bw = (((160 as i32)) as u16);
__init[42].center_freq = (((5935 as i32)) as u32);
__init[42].chan_num = (((2 as i32)) as u8);
__init[42].min_bw = (((2 as i32)) as u16);
__init[42].max_bw = (((20 as i32)) as u16);
__init[43].center_freq = (((5955 as i32)) as u32);
__init[43].chan_num = (((1 as i32)) as u8);
__init[43].min_bw = (((2 as i32)) as u16);
__init[43].max_bw = (((320 as i32)) as u16);
__init[44].center_freq = (((5975 as i32)) as u32);
__init[44].chan_num = (((5 as i32)) as u8);
__init[44].min_bw = (((2 as i32)) as u16);
__init[44].max_bw = (((320 as i32)) as u16);
__init[45].center_freq = (((5995 as i32)) as u32);
__init[45].chan_num = (((9 as i32)) as u8);
__init[45].min_bw = (((2 as i32)) as u16);
__init[45].max_bw = (((320 as i32)) as u16);
__init[46].center_freq = (((6015 as i32)) as u32);
__init[46].chan_num = (((13 as i32)) as u8);
__init[46].min_bw = (((2 as i32)) as u16);
__init[46].max_bw = (((320 as i32)) as u16);
__init[47].center_freq = (((6035 as i32)) as u32);
__init[47].chan_num = (((17 as i32)) as u8);
__init[47].min_bw = (((2 as i32)) as u16);
__init[47].max_bw = (((320 as i32)) as u16);
__init[48].center_freq = (((6055 as i32)) as u32);
__init[48].chan_num = (((21 as i32)) as u8);
__init[48].min_bw = (((2 as i32)) as u16);
__init[48].max_bw = (((320 as i32)) as u16);
__init[49].center_freq = (((6075 as i32)) as u32);
__init[49].chan_num = (((25 as i32)) as u8);
__init[49].min_bw = (((2 as i32)) as u16);
__init[49].max_bw = (((320 as i32)) as u16);
__init[50].center_freq = (((6095 as i32)) as u32);
__init[50].chan_num = (((29 as i32)) as u8);
__init[50].min_bw = (((2 as i32)) as u16);
__init[50].max_bw = (((320 as i32)) as u16);
__init[51].center_freq = (((6115 as i32)) as u32);
__init[51].chan_num = (((33 as i32)) as u8);
__init[51].min_bw = (((2 as i32)) as u16);
__init[51].max_bw = (((320 as i32)) as u16);
__init[52].center_freq = (((6135 as i32)) as u32);
__init[52].chan_num = (((37 as i32)) as u8);
__init[52].min_bw = (((2 as i32)) as u16);
__init[52].max_bw = (((320 as i32)) as u16);
__init[53].center_freq = (((6155 as i32)) as u32);
__init[53].chan_num = (((41 as i32)) as u8);
__init[53].min_bw = (((2 as i32)) as u16);
__init[53].max_bw = (((320 as i32)) as u16);
__init[54].center_freq = (((6175 as i32)) as u32);
__init[54].chan_num = (((45 as i32)) as u8);
__init[54].min_bw = (((2 as i32)) as u16);
__init[54].max_bw = (((320 as i32)) as u16);
__init[55].center_freq = (((6195 as i32)) as u32);
__init[55].chan_num = (((49 as i32)) as u8);
__init[55].min_bw = (((2 as i32)) as u16);
__init[55].max_bw = (((320 as i32)) as u16);
__init[56].center_freq = (((6215 as i32)) as u32);
__init[56].chan_num = (((53 as i32)) as u8);
__init[56].min_bw = (((2 as i32)) as u16);
__init[56].max_bw = (((320 as i32)) as u16);
__init[57].center_freq = (((6235 as i32)) as u32);
__init[57].chan_num = (((57 as i32)) as u8);
__init[57].min_bw = (((2 as i32)) as u16);
__init[57].max_bw = (((320 as i32)) as u16);
__init[58].center_freq = (((6255 as i32)) as u32);
__init[58].chan_num = (((61 as i32)) as u8);
__init[58].min_bw = (((2 as i32)) as u16);
__init[58].max_bw = (((320 as i32)) as u16);
__init[59].center_freq = (((6275 as i32)) as u32);
__init[59].chan_num = (((65 as i32)) as u8);
__init[59].min_bw = (((2 as i32)) as u16);
__init[59].max_bw = (((320 as i32)) as u16);
__init[60].center_freq = (((6295 as i32)) as u32);
__init[60].chan_num = (((69 as i32)) as u8);
__init[60].min_bw = (((2 as i32)) as u16);
__init[60].max_bw = (((320 as i32)) as u16);
__init[61].center_freq = (((6315 as i32)) as u32);
__init[61].chan_num = (((73 as i32)) as u8);
__init[61].min_bw = (((2 as i32)) as u16);
__init[61].max_bw = (((320 as i32)) as u16);
__init[62].center_freq = (((6335 as i32)) as u32);
__init[62].chan_num = (((77 as i32)) as u8);
__init[62].min_bw = (((2 as i32)) as u16);
__init[62].max_bw = (((320 as i32)) as u16);
__init[63].center_freq = (((6355 as i32)) as u32);
__init[63].chan_num = (((81 as i32)) as u8);
__init[63].min_bw = (((2 as i32)) as u16);
__init[63].max_bw = (((320 as i32)) as u16);
__init[64].center_freq = (((6375 as i32)) as u32);
__init[64].chan_num = (((85 as i32)) as u8);
__init[64].min_bw = (((2 as i32)) as u16);
__init[64].max_bw = (((320 as i32)) as u16);
__init[65].center_freq = (((6395 as i32)) as u32);
__init[65].chan_num = (((89 as i32)) as u8);
__init[65].min_bw = (((2 as i32)) as u16);
__init[65].max_bw = (((320 as i32)) as u16);
__init[66].center_freq = (((6415 as i32)) as u32);
__init[66].chan_num = (((93 as i32)) as u8);
__init[66].min_bw = (((2 as i32)) as u16);
__init[66].max_bw = (((320 as i32)) as u16);
__init[67].center_freq = (((6435 as i32)) as u32);
__init[67].chan_num = (((97 as i32)) as u8);
__init[67].min_bw = (((2 as i32)) as u16);
__init[67].max_bw = (((320 as i32)) as u16);
__init[68].center_freq = (((6455 as i32)) as u32);
__init[68].chan_num = (((101 as i32)) as u8);
__init[68].min_bw = (((2 as i32)) as u16);
__init[68].max_bw = (((320 as i32)) as u16);
__init[69].center_freq = (((6475 as i32)) as u32);
__init[69].chan_num = (((105 as i32)) as u8);
__init[69].min_bw = (((2 as i32)) as u16);
__init[69].max_bw = (((320 as i32)) as u16);
__init[70].center_freq = (((6495 as i32)) as u32);
__init[70].chan_num = (((109 as i32)) as u8);
__init[70].min_bw = (((2 as i32)) as u16);
__init[70].max_bw = (((320 as i32)) as u16);
__init[71].center_freq = (((6515 as i32)) as u32);
__init[71].chan_num = (((113 as i32)) as u8);
__init[71].min_bw = (((2 as i32)) as u16);
__init[71].max_bw = (((320 as i32)) as u16);
__init[72].center_freq = (((6535 as i32)) as u32);
__init[72].chan_num = (((117 as i32)) as u8);
__init[72].min_bw = (((2 as i32)) as u16);
__init[72].max_bw = (((320 as i32)) as u16);
__init[73].center_freq = (((6555 as i32)) as u32);
__init[73].chan_num = (((121 as i32)) as u8);
__init[73].min_bw = (((2 as i32)) as u16);
__init[73].max_bw = (((320 as i32)) as u16);
__init[74].center_freq = (((6575 as i32)) as u32);
__init[74].chan_num = (((125 as i32)) as u8);
__init[74].min_bw = (((2 as i32)) as u16);
__init[74].max_bw = (((320 as i32)) as u16);
__init[75].center_freq = (((6595 as i32)) as u32);
__init[75].chan_num = (((129 as i32)) as u8);
__init[75].min_bw = (((2 as i32)) as u16);
__init[75].max_bw = (((320 as i32)) as u16);
__init[76].center_freq = (((6615 as i32)) as u32);
__init[76].chan_num = (((133 as i32)) as u8);
__init[76].min_bw = (((2 as i32)) as u16);
__init[76].max_bw = (((320 as i32)) as u16);
__init[77].center_freq = (((6635 as i32)) as u32);
__init[77].chan_num = (((137 as i32)) as u8);
__init[77].min_bw = (((2 as i32)) as u16);
__init[77].max_bw = (((320 as i32)) as u16);
__init[78].center_freq = (((6655 as i32)) as u32);
__init[78].chan_num = (((141 as i32)) as u8);
__init[78].min_bw = (((2 as i32)) as u16);
__init[78].max_bw = (((320 as i32)) as u16);
__init[79].center_freq = (((6675 as i32)) as u32);
__init[79].chan_num = (((145 as i32)) as u8);
__init[79].min_bw = (((2 as i32)) as u16);
__init[79].max_bw = (((320 as i32)) as u16);
__init[80].center_freq = (((6695 as i32)) as u32);
__init[80].chan_num = (((149 as i32)) as u8);
__init[80].min_bw = (((2 as i32)) as u16);
__init[80].max_bw = (((320 as i32)) as u16);
__init[81].center_freq = (((6715 as i32)) as u32);
__init[81].chan_num = (((153 as i32)) as u8);
__init[81].min_bw = (((2 as i32)) as u16);
__init[81].max_bw = (((320 as i32)) as u16);
__init[82].center_freq = (((6735 as i32)) as u32);
__init[82].chan_num = (((157 as i32)) as u8);
__init[82].min_bw = (((2 as i32)) as u16);
__init[82].max_bw = (((320 as i32)) as u16);
__init[83].center_freq = (((6755 as i32)) as u32);
__init[83].chan_num = (((161 as i32)) as u8);
__init[83].min_bw = (((2 as i32)) as u16);
__init[83].max_bw = (((320 as i32)) as u16);
__init[84].center_freq = (((6775 as i32)) as u32);
__init[84].chan_num = (((165 as i32)) as u8);
__init[84].min_bw = (((2 as i32)) as u16);
__init[84].max_bw = (((320 as i32)) as u16);
__init[85].center_freq = (((6795 as i32)) as u32);
__init[85].chan_num = (((169 as i32)) as u8);
__init[85].min_bw = (((2 as i32)) as u16);
__init[85].max_bw = (((320 as i32)) as u16);
__init[86].center_freq = (((6815 as i32)) as u32);
__init[86].chan_num = (((173 as i32)) as u8);
__init[86].min_bw = (((2 as i32)) as u16);
__init[86].max_bw = (((320 as i32)) as u16);
__init[87].center_freq = (((6835 as i32)) as u32);
__init[87].chan_num = (((177 as i32)) as u8);
__init[87].min_bw = (((2 as i32)) as u16);
__init[87].max_bw = (((320 as i32)) as u16);
__init[88].center_freq = (((6855 as i32)) as u32);
__init[88].chan_num = (((181 as i32)) as u8);
__init[88].min_bw = (((2 as i32)) as u16);
__init[88].max_bw = (((320 as i32)) as u16);
__init[89].center_freq = (((6875 as i32)) as u32);
__init[89].chan_num = (((185 as i32)) as u8);
__init[89].min_bw = (((2 as i32)) as u16);
__init[89].max_bw = (((320 as i32)) as u16);
__init[90].center_freq = (((6895 as i32)) as u32);
__init[90].chan_num = (((189 as i32)) as u8);
__init[90].min_bw = (((2 as i32)) as u16);
__init[90].max_bw = (((320 as i32)) as u16);
__init[91].center_freq = (((6915 as i32)) as u32);
__init[91].chan_num = (((193 as i32)) as u8);
__init[91].min_bw = (((2 as i32)) as u16);
__init[91].max_bw = (((320 as i32)) as u16);
__init[92].center_freq = (((6935 as i32)) as u32);
__init[92].chan_num = (((197 as i32)) as u8);
__init[92].min_bw = (((2 as i32)) as u16);
__init[92].max_bw = (((320 as i32)) as u16);
__init[93].center_freq = (((6955 as i32)) as u32);
__init[93].chan_num = (((201 as i32)) as u8);
__init[93].min_bw = (((2 as i32)) as u16);
__init[93].max_bw = (((320 as i32)) as u16);
__init[94].center_freq = (((6975 as i32)) as u32);
__init[94].chan_num = (((205 as i32)) as u8);
__init[94].min_bw = (((2 as i32)) as u16);
__init[94].max_bw = (((320 as i32)) as u16);
__init[95].center_freq = (((6995 as i32)) as u32);
__init[95].chan_num = (((209 as i32)) as u8);
__init[95].min_bw = (((2 as i32)) as u16);
__init[95].max_bw = (((320 as i32)) as u16);
__init[96].center_freq = (((7015 as i32)) as u32);
__init[96].chan_num = (((213 as i32)) as u8);
__init[96].min_bw = (((2 as i32)) as u16);
__init[96].max_bw = (((320 as i32)) as u16);
__init[97].center_freq = (((7035 as i32)) as u32);
__init[97].chan_num = (((217 as i32)) as u8);
__init[97].min_bw = (((2 as i32)) as u16);
__init[97].max_bw = (((320 as i32)) as u16);
__init[98].center_freq = (((7055 as i32)) as u32);
__init[98].chan_num = (((221 as i32)) as u8);
__init[98].min_bw = (((2 as i32)) as u16);
__init[98].max_bw = (((320 as i32)) as u16);
__init[99].center_freq = (((7075 as i32)) as u32);
__init[99].chan_num = (((225 as i32)) as u8);
__init[99].min_bw = (((2 as i32)) as u16);
__init[99].max_bw = (((160 as i32)) as u16);
__init[100].center_freq = (((7095 as i32)) as u32);
__init[100].chan_num = (((229 as i32)) as u8);
__init[100].min_bw = (((2 as i32)) as u16);
__init[100].max_bw = (((160 as i32)) as u16);
__init[101].center_freq = (((7115 as i32)) as u32);
__init[101].chan_num = (((233 as i32)) as u8);
__init[101].min_bw = (((2 as i32)) as u16);
__init[101].max_bw = (((160 as i32)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static channel_map_china: [chan_map; 102] = unsafe { { let mut __init: [chan_map; 102] = core::mem::zeroed();
__init[0].center_freq = (((2412 as i32)) as u32);
__init[0].chan_num = (((1 as i32)) as u8);
__init[0].min_bw = (((20 as i32)) as u16);
__init[0].max_bw = (((40 as i32)) as u16);
__init[1].center_freq = (((2417 as i32)) as u32);
__init[1].chan_num = (((2 as i32)) as u8);
__init[1].min_bw = (((20 as i32)) as u16);
__init[1].max_bw = (((40 as i32)) as u16);
__init[2].center_freq = (((2422 as i32)) as u32);
__init[2].chan_num = (((3 as i32)) as u8);
__init[2].min_bw = (((20 as i32)) as u16);
__init[2].max_bw = (((40 as i32)) as u16);
__init[3].center_freq = (((2427 as i32)) as u32);
__init[3].chan_num = (((4 as i32)) as u8);
__init[3].min_bw = (((20 as i32)) as u16);
__init[3].max_bw = (((40 as i32)) as u16);
__init[4].center_freq = (((2432 as i32)) as u32);
__init[4].chan_num = (((5 as i32)) as u8);
__init[4].min_bw = (((20 as i32)) as u16);
__init[4].max_bw = (((40 as i32)) as u16);
__init[5].center_freq = (((2437 as i32)) as u32);
__init[5].chan_num = (((6 as i32)) as u8);
__init[5].min_bw = (((20 as i32)) as u16);
__init[5].max_bw = (((40 as i32)) as u16);
__init[6].center_freq = (((2442 as i32)) as u32);
__init[6].chan_num = (((7 as i32)) as u8);
__init[6].min_bw = (((20 as i32)) as u16);
__init[6].max_bw = (((40 as i32)) as u16);
__init[7].center_freq = (((2447 as i32)) as u32);
__init[7].chan_num = (((8 as i32)) as u8);
__init[7].min_bw = (((20 as i32)) as u16);
__init[7].max_bw = (((40 as i32)) as u16);
__init[8].center_freq = (((2452 as i32)) as u32);
__init[8].chan_num = (((9 as i32)) as u8);
__init[8].min_bw = (((20 as i32)) as u16);
__init[8].max_bw = (((40 as i32)) as u16);
__init[9].center_freq = (((2457 as i32)) as u32);
__init[9].chan_num = (((10 as i32)) as u8);
__init[9].min_bw = (((20 as i32)) as u16);
__init[9].max_bw = (((40 as i32)) as u16);
__init[10].center_freq = (((2462 as i32)) as u32);
__init[10].chan_num = (((11 as i32)) as u8);
__init[10].min_bw = (((20 as i32)) as u16);
__init[10].max_bw = (((40 as i32)) as u16);
__init[11].center_freq = (((2467 as i32)) as u32);
__init[11].chan_num = (((12 as i32)) as u8);
__init[11].min_bw = (((20 as i32)) as u16);
__init[11].max_bw = (((40 as i32)) as u16);
__init[12].center_freq = (((2472 as i32)) as u32);
__init[12].chan_num = (((13 as i32)) as u8);
__init[12].min_bw = (((20 as i32)) as u16);
__init[12].max_bw = (((40 as i32)) as u16);
__init[13].center_freq = (((2484 as i32)) as u32);
__init[13].chan_num = (((14 as i32)) as u8);
__init[13].min_bw = (((20 as i32)) as u16);
__init[13].max_bw = (((20 as i32)) as u16);
__init[14].center_freq = (((5180 as i32)) as u32);
__init[14].chan_num = (((36 as i32)) as u8);
__init[14].min_bw = (((2 as i32)) as u16);
__init[14].max_bw = (((160 as i32)) as u16);
__init[15].center_freq = (((5200 as i32)) as u32);
__init[15].chan_num = (((40 as i32)) as u8);
__init[15].min_bw = (((2 as i32)) as u16);
__init[15].max_bw = (((160 as i32)) as u16);
__init[16].center_freq = (((5220 as i32)) as u32);
__init[16].chan_num = (((44 as i32)) as u8);
__init[16].min_bw = (((2 as i32)) as u16);
__init[16].max_bw = (((160 as i32)) as u16);
__init[17].center_freq = (((5240 as i32)) as u32);
__init[17].chan_num = (((48 as i32)) as u8);
__init[17].min_bw = (((2 as i32)) as u16);
__init[17].max_bw = (((160 as i32)) as u16);
__init[18].center_freq = (((5260 as i32)) as u32);
__init[18].chan_num = (((52 as i32)) as u8);
__init[18].min_bw = (((2 as i32)) as u16);
__init[18].max_bw = (((160 as i32)) as u16);
__init[19].center_freq = (((5280 as i32)) as u32);
__init[19].chan_num = (((56 as i32)) as u8);
__init[19].min_bw = (((2 as i32)) as u16);
__init[19].max_bw = (((160 as i32)) as u16);
__init[20].center_freq = (((5300 as i32)) as u32);
__init[20].chan_num = (((60 as i32)) as u8);
__init[20].min_bw = (((2 as i32)) as u16);
__init[20].max_bw = (((160 as i32)) as u16);
__init[21].center_freq = (((5320 as i32)) as u32);
__init[21].chan_num = (((64 as i32)) as u8);
__init[21].min_bw = (((2 as i32)) as u16);
__init[21].max_bw = (((160 as i32)) as u16);
__init[22].center_freq = (((5500 as i32)) as u32);
__init[22].chan_num = (((100 as i32)) as u8);
__init[22].min_bw = (((2 as i32)) as u16);
__init[22].max_bw = (((240 as i32)) as u16);
__init[23].center_freq = (((5520 as i32)) as u32);
__init[23].chan_num = (((104 as i32)) as u8);
__init[23].min_bw = (((2 as i32)) as u16);
__init[23].max_bw = (((240 as i32)) as u16);
__init[24].center_freq = (((5540 as i32)) as u32);
__init[24].chan_num = (((108 as i32)) as u8);
__init[24].min_bw = (((2 as i32)) as u16);
__init[24].max_bw = (((240 as i32)) as u16);
__init[25].center_freq = (((5560 as i32)) as u32);
__init[25].chan_num = (((112 as i32)) as u8);
__init[25].min_bw = (((2 as i32)) as u16);
__init[25].max_bw = (((240 as i32)) as u16);
__init[26].center_freq = (((5580 as i32)) as u32);
__init[26].chan_num = (((116 as i32)) as u8);
__init[26].min_bw = (((2 as i32)) as u16);
__init[26].max_bw = (((240 as i32)) as u16);
__init[27].center_freq = (((5600 as i32)) as u32);
__init[27].chan_num = (((120 as i32)) as u8);
__init[27].min_bw = (((2 as i32)) as u16);
__init[27].max_bw = (((240 as i32)) as u16);
__init[28].center_freq = (((5620 as i32)) as u32);
__init[28].chan_num = (((124 as i32)) as u8);
__init[28].min_bw = (((2 as i32)) as u16);
__init[28].max_bw = (((240 as i32)) as u16);
__init[29].center_freq = (((5640 as i32)) as u32);
__init[29].chan_num = (((128 as i32)) as u8);
__init[29].min_bw = (((2 as i32)) as u16);
__init[29].max_bw = (((240 as i32)) as u16);
__init[30].center_freq = (((5660 as i32)) as u32);
__init[30].chan_num = (((132 as i32)) as u8);
__init[30].min_bw = (((2 as i32)) as u16);
__init[30].max_bw = (((240 as i32)) as u16);
__init[31].center_freq = (((5680 as i32)) as u32);
__init[31].chan_num = (((136 as i32)) as u8);
__init[31].min_bw = (((2 as i32)) as u16);
__init[31].max_bw = (((240 as i32)) as u16);
__init[32].center_freq = (((5700 as i32)) as u32);
__init[32].chan_num = (((140 as i32)) as u8);
__init[32].min_bw = (((2 as i32)) as u16);
__init[32].max_bw = (((240 as i32)) as u16);
__init[33].center_freq = (((5720 as i32)) as u32);
__init[33].chan_num = (((144 as i32)) as u8);
__init[33].min_bw = (((2 as i32)) as u16);
__init[33].max_bw = (((240 as i32)) as u16);
__init[34].center_freq = (((5745 as i32)) as u32);
__init[34].chan_num = (((149 as i32)) as u8);
__init[34].min_bw = (((2 as i32)) as u16);
__init[34].max_bw = (((160 as i32)) as u16);
__init[35].center_freq = (((5765 as i32)) as u32);
__init[35].chan_num = (((153 as i32)) as u8);
__init[35].min_bw = (((2 as i32)) as u16);
__init[35].max_bw = (((160 as i32)) as u16);
__init[36].center_freq = (((5785 as i32)) as u32);
__init[36].chan_num = (((157 as i32)) as u8);
__init[36].min_bw = (((2 as i32)) as u16);
__init[36].max_bw = (((160 as i32)) as u16);
__init[37].center_freq = (((5805 as i32)) as u32);
__init[37].chan_num = (((161 as i32)) as u8);
__init[37].min_bw = (((2 as i32)) as u16);
__init[37].max_bw = (((160 as i32)) as u16);
__init[38].center_freq = (((5825 as i32)) as u32);
__init[38].chan_num = (((165 as i32)) as u8);
__init[38].min_bw = (((2 as i32)) as u16);
__init[38].max_bw = (((160 as i32)) as u16);
__init[39].center_freq = (((5845 as i32)) as u32);
__init[39].chan_num = (((169 as i32)) as u8);
__init[39].min_bw = (((2 as i32)) as u16);
__init[39].max_bw = (((160 as i32)) as u16);
__init[40].center_freq = (((5865 as i32)) as u32);
__init[40].chan_num = (0 as u8);
__init[40].min_bw = (((2 as i32)) as u16);
__init[40].max_bw = (((160 as i32)) as u16);
__init[41].center_freq = (((5885 as i32)) as u32);
__init[41].chan_num = (0 as u8);
__init[41].min_bw = (((2 as i32)) as u16);
__init[41].max_bw = (((160 as i32)) as u16);
__init[42].center_freq = (((5935 as i32)) as u32);
__init[42].chan_num = (((2 as i32)) as u8);
__init[42].min_bw = (((2 as i32)) as u16);
__init[42].max_bw = (((20 as i32)) as u16);
__init[43].center_freq = (((5955 as i32)) as u32);
__init[43].chan_num = (((1 as i32)) as u8);
__init[43].min_bw = (((2 as i32)) as u16);
__init[43].max_bw = (((320 as i32)) as u16);
__init[44].center_freq = (((5975 as i32)) as u32);
__init[44].chan_num = (((5 as i32)) as u8);
__init[44].min_bw = (((2 as i32)) as u16);
__init[44].max_bw = (((320 as i32)) as u16);
__init[45].center_freq = (((5995 as i32)) as u32);
__init[45].chan_num = (((9 as i32)) as u8);
__init[45].min_bw = (((2 as i32)) as u16);
__init[45].max_bw = (((320 as i32)) as u16);
__init[46].center_freq = (((6015 as i32)) as u32);
__init[46].chan_num = (((13 as i32)) as u8);
__init[46].min_bw = (((2 as i32)) as u16);
__init[46].max_bw = (((320 as i32)) as u16);
__init[47].center_freq = (((6035 as i32)) as u32);
__init[47].chan_num = (((17 as i32)) as u8);
__init[47].min_bw = (((2 as i32)) as u16);
__init[47].max_bw = (((320 as i32)) as u16);
__init[48].center_freq = (((6055 as i32)) as u32);
__init[48].chan_num = (((21 as i32)) as u8);
__init[48].min_bw = (((2 as i32)) as u16);
__init[48].max_bw = (((320 as i32)) as u16);
__init[49].center_freq = (((6075 as i32)) as u32);
__init[49].chan_num = (((25 as i32)) as u8);
__init[49].min_bw = (((2 as i32)) as u16);
__init[49].max_bw = (((320 as i32)) as u16);
__init[50].center_freq = (((6095 as i32)) as u32);
__init[50].chan_num = (((29 as i32)) as u8);
__init[50].min_bw = (((2 as i32)) as u16);
__init[50].max_bw = (((320 as i32)) as u16);
__init[51].center_freq = (((6115 as i32)) as u32);
__init[51].chan_num = (((33 as i32)) as u8);
__init[51].min_bw = (((2 as i32)) as u16);
__init[51].max_bw = (((320 as i32)) as u16);
__init[52].center_freq = (((6135 as i32)) as u32);
__init[52].chan_num = (((37 as i32)) as u8);
__init[52].min_bw = (((2 as i32)) as u16);
__init[52].max_bw = (((320 as i32)) as u16);
__init[53].center_freq = (((6155 as i32)) as u32);
__init[53].chan_num = (((41 as i32)) as u8);
__init[53].min_bw = (((2 as i32)) as u16);
__init[53].max_bw = (((320 as i32)) as u16);
__init[54].center_freq = (((6175 as i32)) as u32);
__init[54].chan_num = (((45 as i32)) as u8);
__init[54].min_bw = (((2 as i32)) as u16);
__init[54].max_bw = (((320 as i32)) as u16);
__init[55].center_freq = (((6195 as i32)) as u32);
__init[55].chan_num = (((49 as i32)) as u8);
__init[55].min_bw = (((2 as i32)) as u16);
__init[55].max_bw = (((320 as i32)) as u16);
__init[56].center_freq = (((6215 as i32)) as u32);
__init[56].chan_num = (((53 as i32)) as u8);
__init[56].min_bw = (((2 as i32)) as u16);
__init[56].max_bw = (((320 as i32)) as u16);
__init[57].center_freq = (((6235 as i32)) as u32);
__init[57].chan_num = (((57 as i32)) as u8);
__init[57].min_bw = (((2 as i32)) as u16);
__init[57].max_bw = (((320 as i32)) as u16);
__init[58].center_freq = (((6255 as i32)) as u32);
__init[58].chan_num = (((61 as i32)) as u8);
__init[58].min_bw = (((2 as i32)) as u16);
__init[58].max_bw = (((320 as i32)) as u16);
__init[59].center_freq = (((6275 as i32)) as u32);
__init[59].chan_num = (((65 as i32)) as u8);
__init[59].min_bw = (((2 as i32)) as u16);
__init[59].max_bw = (((320 as i32)) as u16);
__init[60].center_freq = (((6295 as i32)) as u32);
__init[60].chan_num = (((69 as i32)) as u8);
__init[60].min_bw = (((2 as i32)) as u16);
__init[60].max_bw = (((320 as i32)) as u16);
__init[61].center_freq = (((6315 as i32)) as u32);
__init[61].chan_num = (((73 as i32)) as u8);
__init[61].min_bw = (((2 as i32)) as u16);
__init[61].max_bw = (((320 as i32)) as u16);
__init[62].center_freq = (((6335 as i32)) as u32);
__init[62].chan_num = (((77 as i32)) as u8);
__init[62].min_bw = (((2 as i32)) as u16);
__init[62].max_bw = (((320 as i32)) as u16);
__init[63].center_freq = (((6355 as i32)) as u32);
__init[63].chan_num = (((81 as i32)) as u8);
__init[63].min_bw = (((2 as i32)) as u16);
__init[63].max_bw = (((320 as i32)) as u16);
__init[64].center_freq = (((6375 as i32)) as u32);
__init[64].chan_num = (((85 as i32)) as u8);
__init[64].min_bw = (((2 as i32)) as u16);
__init[64].max_bw = (((320 as i32)) as u16);
__init[65].center_freq = (((6395 as i32)) as u32);
__init[65].chan_num = (((89 as i32)) as u8);
__init[65].min_bw = (((2 as i32)) as u16);
__init[65].max_bw = (((320 as i32)) as u16);
__init[66].center_freq = (((6415 as i32)) as u32);
__init[66].chan_num = (((93 as i32)) as u8);
__init[66].min_bw = (((2 as i32)) as u16);
__init[66].max_bw = (((320 as i32)) as u16);
__init[67].center_freq = (((6435 as i32)) as u32);
__init[67].chan_num = (((97 as i32)) as u8);
__init[67].min_bw = (((2 as i32)) as u16);
__init[67].max_bw = (((320 as i32)) as u16);
__init[68].center_freq = (((6455 as i32)) as u32);
__init[68].chan_num = (((101 as i32)) as u8);
__init[68].min_bw = (((2 as i32)) as u16);
__init[68].max_bw = (((320 as i32)) as u16);
__init[69].center_freq = (((6475 as i32)) as u32);
__init[69].chan_num = (((105 as i32)) as u8);
__init[69].min_bw = (((2 as i32)) as u16);
__init[69].max_bw = (((320 as i32)) as u16);
__init[70].center_freq = (((6495 as i32)) as u32);
__init[70].chan_num = (((109 as i32)) as u8);
__init[70].min_bw = (((2 as i32)) as u16);
__init[70].max_bw = (((320 as i32)) as u16);
__init[71].center_freq = (((6515 as i32)) as u32);
__init[71].chan_num = (((113 as i32)) as u8);
__init[71].min_bw = (((2 as i32)) as u16);
__init[71].max_bw = (((320 as i32)) as u16);
__init[72].center_freq = (((6535 as i32)) as u32);
__init[72].chan_num = (((117 as i32)) as u8);
__init[72].min_bw = (((2 as i32)) as u16);
__init[72].max_bw = (((320 as i32)) as u16);
__init[73].center_freq = (((6555 as i32)) as u32);
__init[73].chan_num = (((121 as i32)) as u8);
__init[73].min_bw = (((2 as i32)) as u16);
__init[73].max_bw = (((320 as i32)) as u16);
__init[74].center_freq = (((6575 as i32)) as u32);
__init[74].chan_num = (((125 as i32)) as u8);
__init[74].min_bw = (((2 as i32)) as u16);
__init[74].max_bw = (((320 as i32)) as u16);
__init[75].center_freq = (((6595 as i32)) as u32);
__init[75].chan_num = (((129 as i32)) as u8);
__init[75].min_bw = (((2 as i32)) as u16);
__init[75].max_bw = (((320 as i32)) as u16);
__init[76].center_freq = (((6615 as i32)) as u32);
__init[76].chan_num = (((133 as i32)) as u8);
__init[76].min_bw = (((2 as i32)) as u16);
__init[76].max_bw = (((320 as i32)) as u16);
__init[77].center_freq = (((6635 as i32)) as u32);
__init[77].chan_num = (((137 as i32)) as u8);
__init[77].min_bw = (((2 as i32)) as u16);
__init[77].max_bw = (((320 as i32)) as u16);
__init[78].center_freq = (((6655 as i32)) as u32);
__init[78].chan_num = (((141 as i32)) as u8);
__init[78].min_bw = (((2 as i32)) as u16);
__init[78].max_bw = (((320 as i32)) as u16);
__init[79].center_freq = (((6675 as i32)) as u32);
__init[79].chan_num = (((145 as i32)) as u8);
__init[79].min_bw = (((2 as i32)) as u16);
__init[79].max_bw = (((320 as i32)) as u16);
__init[80].center_freq = (((6695 as i32)) as u32);
__init[80].chan_num = (((149 as i32)) as u8);
__init[80].min_bw = (((2 as i32)) as u16);
__init[80].max_bw = (((320 as i32)) as u16);
__init[81].center_freq = (((6715 as i32)) as u32);
__init[81].chan_num = (((153 as i32)) as u8);
__init[81].min_bw = (((2 as i32)) as u16);
__init[81].max_bw = (((320 as i32)) as u16);
__init[82].center_freq = (((6735 as i32)) as u32);
__init[82].chan_num = (((157 as i32)) as u8);
__init[82].min_bw = (((2 as i32)) as u16);
__init[82].max_bw = (((320 as i32)) as u16);
__init[83].center_freq = (((6755 as i32)) as u32);
__init[83].chan_num = (((161 as i32)) as u8);
__init[83].min_bw = (((2 as i32)) as u16);
__init[83].max_bw = (((320 as i32)) as u16);
__init[84].center_freq = (((6775 as i32)) as u32);
__init[84].chan_num = (((165 as i32)) as u8);
__init[84].min_bw = (((2 as i32)) as u16);
__init[84].max_bw = (((320 as i32)) as u16);
__init[85].center_freq = (((6795 as i32)) as u32);
__init[85].chan_num = (((169 as i32)) as u8);
__init[85].min_bw = (((2 as i32)) as u16);
__init[85].max_bw = (((320 as i32)) as u16);
__init[86].center_freq = (((6815 as i32)) as u32);
__init[86].chan_num = (((173 as i32)) as u8);
__init[86].min_bw = (((2 as i32)) as u16);
__init[86].max_bw = (((320 as i32)) as u16);
__init[87].center_freq = (((6835 as i32)) as u32);
__init[87].chan_num = (((177 as i32)) as u8);
__init[87].min_bw = (((2 as i32)) as u16);
__init[87].max_bw = (((320 as i32)) as u16);
__init[88].center_freq = (((6855 as i32)) as u32);
__init[88].chan_num = (((181 as i32)) as u8);
__init[88].min_bw = (((2 as i32)) as u16);
__init[88].max_bw = (((320 as i32)) as u16);
__init[89].center_freq = (((6875 as i32)) as u32);
__init[89].chan_num = (((185 as i32)) as u8);
__init[89].min_bw = (((2 as i32)) as u16);
__init[89].max_bw = (((320 as i32)) as u16);
__init[90].center_freq = (((6895 as i32)) as u32);
__init[90].chan_num = (((189 as i32)) as u8);
__init[90].min_bw = (((2 as i32)) as u16);
__init[90].max_bw = (((320 as i32)) as u16);
__init[91].center_freq = (((6915 as i32)) as u32);
__init[91].chan_num = (((193 as i32)) as u8);
__init[91].min_bw = (((2 as i32)) as u16);
__init[91].max_bw = (((320 as i32)) as u16);
__init[92].center_freq = (((6935 as i32)) as u32);
__init[92].chan_num = (((197 as i32)) as u8);
__init[92].min_bw = (((2 as i32)) as u16);
__init[92].max_bw = (((320 as i32)) as u16);
__init[93].center_freq = (((6955 as i32)) as u32);
__init[93].chan_num = (((201 as i32)) as u8);
__init[93].min_bw = (((2 as i32)) as u16);
__init[93].max_bw = (((320 as i32)) as u16);
__init[94].center_freq = (((6975 as i32)) as u32);
__init[94].chan_num = (((205 as i32)) as u8);
__init[94].min_bw = (((2 as i32)) as u16);
__init[94].max_bw = (((320 as i32)) as u16);
__init[95].center_freq = (((6995 as i32)) as u32);
__init[95].chan_num = (((209 as i32)) as u8);
__init[95].min_bw = (((2 as i32)) as u16);
__init[95].max_bw = (((320 as i32)) as u16);
__init[96].center_freq = (((7015 as i32)) as u32);
__init[96].chan_num = (((213 as i32)) as u8);
__init[96].min_bw = (((2 as i32)) as u16);
__init[96].max_bw = (((320 as i32)) as u16);
__init[97].center_freq = (((7035 as i32)) as u32);
__init[97].chan_num = (((217 as i32)) as u8);
__init[97].min_bw = (((2 as i32)) as u16);
__init[97].max_bw = (((320 as i32)) as u16);
__init[98].center_freq = (((7055 as i32)) as u32);
__init[98].chan_num = (((221 as i32)) as u8);
__init[98].min_bw = (((2 as i32)) as u16);
__init[98].max_bw = (((320 as i32)) as u16);
__init[99].center_freq = (((7075 as i32)) as u32);
__init[99].chan_num = (((225 as i32)) as u8);
__init[99].min_bw = (((2 as i32)) as u16);
__init[99].max_bw = (((160 as i32)) as u16);
__init[100].center_freq = (((7095 as i32)) as u32);
__init[100].chan_num = (((229 as i32)) as u8);
__init[100].min_bw = (((2 as i32)) as u16);
__init[100].max_bw = (((160 as i32)) as u16);
__init[101].center_freq = (((7115 as i32)) as u32);
__init[101].chan_num = (((233 as i32)) as u8);
__init[101].min_bw = (((2 as i32)) as u16);
__init[101].max_bw = (((160 as i32)) as u16);
__init } };
    pub static bw_wireless_modes_pair_map: [bw_wireless_modes_pair; 8] = unsafe { { let mut __init: [bw_wireless_modes_pair; 8] = core::mem::zeroed();
__init[0].ch_width = (((7 as i32)) as u32);
__init[0].wireless_modes = (1099511627776 as u64);
__init[1].ch_width = (((4 as i32)) as u32);
__init[1].wireless_modes = (2151677952 as u64);
__init[2].ch_width = (((3 as i32)) as u32);
__init[2].wireless_modes = (550831652864 as u64);
__init[3].ch_width = (((2 as i32)) as u32);
__init[3].wireless_modes = (275415826432 as u64);
__init[4].ch_width = (((1 as i32)) as u32);
__init[4].wireless_modes = (258202263552 as u64);
__init[5].ch_width = (0 as u32);
__init[5].wireless_modes = (12910205071 as u64);
__init[6].ch_width = (((6 as i32)) as u32);
__init[6].wireless_modes = (512 as u64);
__init[7].ch_width = (((5 as i32)) as u32);
__init[7].wireless_modes = (1024 as u64);
__init } };
}
pub use __globals::channel_map;
pub use __globals::g_reg_max_5g_chan_num;
use __globals::bonded_chan_40mhz_list_freq;
use __globals::bonded_chan_80mhz_list_freq;
use __globals::bonded_chan_160mhz_list_freq;
use __globals::bonded_chan_320mhz_list_freq;
use __globals::bw_bonded_array_pair_map;
use __globals::chan_80mhz_puncture_bitmap;
use __globals::chan_160mhz_puncture_bitmap;
use __globals::chan_320mhz_puncture_bitmap;
use __globals::bw_puncture_bitmap_pair_map;
use __globals::next_higher_bw;
pub use __globals::channel_map_us;
pub use __globals::channel_map_eu;
pub use __globals::channel_map_jp;
pub use __globals::channel_map_global;
pub use __globals::channel_map_china;
use __globals::bw_wireless_modes_pair_map;

// source line 60
unsafe extern "C" fn reg_is_chan_bit_punctured(mut input_punc_bitmap: u16, mut chan_idx: u8) -> bool {
    return (((((input_punc_bitmap) as u64)) & ((((1 as u64)) << ((((chan_idx) as i32)) as u32))))) != 0;
}

// source line 342
#[inline(always)]
unsafe extern "C" fn reg_get_band_cen_from_bandstart(mut bw: u16, mut bandstart: u32) -> u32 {
    return ((((bandstart).wrapping_sub((((10 as i32)) as u32)))).wrapping_add((({ let __a: i32 = ((bw) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)));
}

// source line 349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_fetch_punc_bitmap(mut ch_params: *mut ch_params) -> u16 {
    if (!(!(ch_params).is_null())) {
        return (0 as u16);
    }
    return (*(ch_params)).input_punc_bitmap;
}

// source line 367
unsafe extern "C" fn reg_is_freq_within_bonded_chan(mut freq: u32, mut bonded_chan_arr: *const bonded_channel_freq, mut chwidth: u32, mut cen320_freq: u32) -> bool {
    let mut band_center: u32 = 0 as u32;
    if (((((reg_is_ch_width_320(chwidth)) as i32)) != 0) && ((cen320_freq) != 0)) {
        if ((((freq) >= (((*(channel_map).wrapping_offset(((14 as i32)) as isize))).center_freq))) && (((freq) <= (((*(channel_map).wrapping_offset(((41 as i32)) as isize))).center_freq)))) {
            let mut start_freq: u32 = (((*(bonded_chan_arr)).start_freq) as u32);
            let mut bw: u16 = reg_get_bw_value(chwidth);
            band_center = reg_get_band_cen_from_bandstart(bw, start_freq);
        } else {
            band_center = (((((((((*(bonded_chan_arr)).start_freq) as i32)).wrapping_add((((*(bonded_chan_arr)).end_freq) as i32)))) >> (((1 as i32)) as u32))) as u32);
        }
        if ((band_center) != (cen320_freq)) {
            return ((0 as i32)) != 0;
        }
    }
    if ((((freq) >= ((((*(bonded_chan_arr)).start_freq) as u32)))) && (((freq) <= ((((*(bonded_chan_arr)).end_freq) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_bonded_chan_entry(mut freq: u32, mut chwidth: u32, mut cen320_freq: u32) -> *const bonded_channel_freq {
    let mut bonded_chan_arr: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut array_size: u16 = 0 as u16;
    let mut i: u16 = 0 as u16;
    let mut num_bws: u16 = 0 as u16;
    num_bws = (((5 as u64)) as u16);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_bws) as i32)))) { break '__kf_loop_1; }
            if ((chwidth) == (((*((((&raw const (bw_bonded_array_pair_map))) as *const bw_bonded_array_pair)).wrapping_offset((i) as isize))).chwidth)) {
                bonded_chan_arr = ((*((((&raw const (bw_bonded_array_pair_map))) as *const bw_bonded_array_pair)).wrapping_offset((i) as isize))).bonded_chan_arr;
                array_size = ((*((((&raw const (bw_bonded_array_pair_map))) as *const bw_bonded_array_pair)).wrapping_offset((i) as isize))).array_size;
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as i32)) == (((num_bws) as i32))) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"Could not find bonded_chan_array for chwidth %d\0".as_ptr()) as *const u8), chwidth);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    }
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((array_size) as i32)))) { break '__kf_loop_2; }
            if reg_is_freq_within_bonded_chan(freq, ((((bonded_chan_arr).wrapping_offset((i) as isize))) as *const bonded_channel_freq), chwidth, cen320_freq) {
                return ((((bonded_chan_arr).wrapping_offset((i) as isize))) as *const bonded_channel_freq);
            }
        }
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"Could not find a bonded pair for freq %d and width %d cen320_freq %u\0".as_ptr()) as *const u8), freq, chwidth, cen320_freq);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
}

// source line 453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_next_higher_bandwidth(mut ch_width: u32) -> u32 {
    if ((((ch_width) >= ((0 as u32)))) && (((ch_width) <= ((((7 as i32)) as u32))))) {
        return (*((((&raw const (next_higher_bw))) as *const u32)).wrapping_offset((ch_width) as isize));
    } else {
        return (((8 as i32)) as u32);
    }
    0 as u32
}

// source line 461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_next_lower_bandwidth(mut ch_width: u32) -> u32 {
    static get_next_lower_bw: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[7] = (((3 as i32)) as u32);
__init[4] = (((3 as i32)) as u32);
__init[3] = (((2 as i32)) as u32);
__init[2] = (((1 as i32)) as u32);
__init[1] = (0 as u32);
__init[0] = (((6 as i32)) as u32);
__init[6] = (((5 as i32)) as u32);
__init[5] = (((8 as i32)) as u32);
__init } };
    if ((((ch_width) >= ((0 as u32)))) && (((ch_width) <= ((((7 as i32)) as u32))))) {
        return (*((((&raw const (get_next_lower_bw))) as *const u32)).wrapping_offset((ch_width) as isize));
    } else {
        return (((8 as i32)) as u32);
    }
    0 as u32
}

// source line 1333
unsafe extern "C" fn reg_calculate_max_5gh_enum() -> u8 {
    let mut idx: i16 = 0 as i16;
    let mut max_valid_ieee_chan: u8 = (0 as u8);
    {
        idx = (((41 as i32)) as i16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_sub(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) >= ((0 as i32)))) { break '__kf_loop_1; }
            if ((((((*(channel_map).wrapping_offset((idx) as isize))).chan_num) as i32)) != ((0 as i32))) {
                max_valid_ieee_chan = ((*(channel_map).wrapping_offset((idx) as isize))).chan_num;
                break '__kf_loop_1;
            }
        }
    }
    return max_valid_ieee_chan;
}

// source line 1348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_init_channel_map(mut dfs_region: u32) {
    match ((dfs_region) as i128) {
        0 | 65535 => '__kf_sw_1: {
            channel_map = (((&raw const (channel_map_global))) as *const chan_map);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            channel_map = (((&raw const (channel_map_us))) as *const chan_map);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            channel_map = (((&raw const (channel_map_eu))) as *const chan_map);
            break '__kf_sw_1;
        },
        3 | 6 => '__kf_sw_1: {
            channel_map = (((&raw const (channel_map_jp))) as *const chan_map);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            channel_map = (((&raw const (channel_map_china))) as *const chan_map);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            channel_map = (((&raw const (channel_map_global))) as *const chan_map);
            break '__kf_sw_1;
        },
        _ => {}
    }
    g_reg_max_5g_chan_num = reg_calculate_max_5gh_enum();
}

// source line 1377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_bw_value(mut bw: u32) -> u16 {
    match ((bw) as i128) {
        0 => '__kf_sw_1: {
            return (((20 as i32)) as u16);
        },
        1 => '__kf_sw_1: {
            return (((40 as i32)) as u16);
        },
        2 => '__kf_sw_1: {
            return (((80 as i32)) as u16);
        },
        3 => '__kf_sw_1: {
            return (((160 as i32)) as u16);
        },
        4 => '__kf_sw_1: {
            return (((160 as i32)) as u16);
        },
        8 => '__kf_sw_1: {
            return (0 as u16);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u16);
        },
        6 => '__kf_sw_1: {
            return (((10 as i32)) as u16);
        },
        7 | 9 => '__kf_sw_1: {
            return (((320 as i32)) as u16);
        },
        _ => '__kf_sw_1: {
            return (0 as u16);
        },
    }
    0 as u16
}

// source line 1431
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_psoc_tx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_reg_tx_ops {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"reg_get_psoc_tx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).reg_ops)) as *mut wlan_lmac_if_reg_tx_ops);
}

// source line 1445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn afc_get_psoc_tx_ops(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_lmac_if_afc_tx_ops {
    let mut tx_ops: *mut wlan_lmac_if_tx_ops = wlan_psoc_get_lmac_if_txops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx_ops is NULL\0".as_ptr()) as *const u8), ((b"afc_get_psoc_tx_ops\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_afc_tx_ops);
    }
    return (((&raw mut (*(tx_ops)).afc_ops)) as *mut wlan_lmac_if_afc_tx_ops);
}

// source line 1466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_combine_channel_states(mut chan_state1: u32, mut chan_state2: u32) -> u32 {
    if ((((chan_state1) == ((((4 as i32)) as u32)))) || (((chan_state2) == ((((4 as i32)) as u32))))) {
        return (((4 as i32)) as u32);
    } else {
        return { let mut __UNIQUE_ID_x__1180: u32 = chan_state1;
let mut __UNIQUE_ID_y__1181: u32 = chan_state2;
{
    {
    }
}
(if ((__UNIQUE_ID_x__1180) < (__UNIQUE_ID_y__1181)) { __UNIQUE_ID_x__1180 } else { __UNIQUE_ID_y__1181 }) };
    }
    0 as u32
}

// source line 1476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_read_default_country(mut psoc: *mut wlan_objmgr_psoc, mut country_code: *mut u8) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    if (!(!(country_code).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: country_code is NULL\0".as_ptr()) as *const u8), ((b"reg_read_default_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_read_default_country\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy(((country_code) as *mut core::ffi::c_void), (((((&raw mut (*(psoc_priv_obj)).def_country)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    return (0 as u32);
}

// source line 1499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_max_5g_bw_from_country_code(mut pdev: *mut wlan_objmgr_pdev, mut cc: u16, mut max_bw_5g: *mut u16) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut num_countries: i32 = 0 as i32;
    (*(max_bw_5g)) = (0 as u16);
    reg_get_num_countries((((&raw mut (num_countries))) as *mut i32));
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_countries))) { break '__kf_loop_1; }
            if ((((((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((i) as isize))).country_code) as i32)) == (((cc) as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as i32)) == (num_countries)) {
        return (((16 as i32)) as u32);
    }
    (*(max_bw_5g)) = ((*((((&raw const (g_all_countries))) as *const country_code_to_reg_domain)).wrapping_offset((i) as isize))).max_bw_5g;
    return (0 as u32);
}

// source line 1522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_max_5g_bw_from_regdomain(mut pdev: *mut wlan_objmgr_pdev, mut regdmn: u16, mut max_bw_5g: *mut u16) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut num_reg_dmn: i32 = 0 as i32;
    (*(max_bw_5g)) = (0 as u16);
    reg_get_num_reg_dmn_pairs((((&raw mut (num_reg_dmn))) as *mut i32));
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (num_reg_dmn))) { break '__kf_loop_1; }
            if ((((((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((i) as isize))).reg_dmn_pair_id) as i32)) == (((regdmn) as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((i) as i32)) == (num_reg_dmn)) {
        return (((16 as i32)) as u32);
    }
    (*(max_bw_5g)) = ((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset((((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((i) as isize))).dmn_id_5g) as isize))).max_bw;
    return (0 as u32);
}

// source line 1565
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_max_bw_5G_for_fo(mut pdev: *mut wlan_objmgr_pdev) -> u16 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut soc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_id: u8 = 0 as u8;
    let mut phy_id: u8 = 0 as u8;
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    soc_reg = reg_get_psoc_obj(psoc);
    if (!(!(soc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc_reg is NULL\0".as_ptr()) as *const u8), ((b"reg_get_max_bw_5G_for_fo\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(reg_tx_ops)).get_phy_id_from_pdev_id).is_some() {
        (((*(reg_tx_ops)).get_phy_id_from_pdev_id).unwrap_unchecked())(psoc, pdev_id, (((&raw mut (phy_id))) as *mut u8));
    } else {
        phy_id = pdev_id;
    }
    return ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).max_bw_5g;
}

// source line 1589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_current_dfs_region(mut pdev: *mut wlan_objmgr_pdev, mut dfs_reg: *mut u32) {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg component pdev priv is NULL\0".as_ptr()) as *const u8), ((b"reg_get_current_dfs_region\0".as_ptr()) as *const u8));
        return;
    }
    (*(dfs_reg)) = (*(pdev_priv_obj)).dfs_region;
}

// source line 1603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_dfs_region(mut pdev: *mut wlan_objmgr_pdev, mut dfs_reg: u32) {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_dfs_region\0".as_ptr()) as *const u8));
        return;
    }
    (*(pdev_priv_obj)).dfs_region = dfs_reg;
    reg_init_channel_map(dfs_reg);
}

// source line 1619
unsafe extern "C" fn reg_freq_to_chan_direct(mut freq: u32) -> u8 {
    if ((((freq) >= ((((2412 as i32)) as u32)))) && (((freq) <= ((((2472 as i32)) as u32))))) {
        return (((((((1 as i32)) as u32)).wrapping_add({ let __a: u32 = ((freq).wrapping_sub((((2412 as i32)) as u32))); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u8);
    }
    if ((freq) == ((((2484 as i32)) as u32))) {
        return (((14 as i32)) as u8);
    }
    if ((((freq) >= ((((5180 as i32)) as u32)))) && (((freq) <= ((((5885 as i32)) as u32))))) {
        return (((((((36 as i32)) as u32)).wrapping_add({ let __a: u32 = ((freq).wrapping_sub((((5180 as i32)) as u32))); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u8);
    }
    if ((freq) == ((((5935 as i32)) as u32))) {
        return (((2 as i32)) as u8);
    }
    if ((((freq) >= ((((5955 as i32)) as u32)))) && (((freq) <= ((((7115 as i32)) as u32))))) {
        return (((((((1 as i32)) as u32)).wrapping_add({ let __a: u32 = ((freq).wrapping_sub((((5955 as i32)) as u32))); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u8);
    }
    return (0 as u8);
}

// source line 1643
unsafe extern "C" fn reg_freq_to_chan_for_chlist(mut chan_list: *mut regulatory_channel, mut freq: u32, mut num_chans: u32) -> u8 {
    let mut count: u32 = 0 as u32;
    let mut chan_ieee: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_end: {
        if ((num_chans) > ((((102 as i32)) as u32))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid num_chans\0".as_ptr()) as *const u8), ((b"reg_freq_to_chan_for_chlist\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (0 as u8);
        }
        chan_ieee = reg_freq_to_chan_direct(freq);
        if (chan_ieee) != 0 {
            return chan_ieee;
        }
        {
            count = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < (num_chans))) { break '__kf_loop_1; }
                if ((((*(chan_list).wrapping_offset((count) as isize))).center_freq) >= (freq)) {
                    break '__kf_loop_1;
                }
            }
        }
        if ((count) == (num_chans)) {
            break '__lbl_end;
        }
        if ((((*(chan_list).wrapping_offset((count) as isize))).center_freq) == (freq)) {
            return ((*(chan_list).wrapping_offset((count) as isize))).chan_num;
        }
        if ((count) == ((0 as u32))) {
            break '__lbl_end;
        }
        if ((((((((*(chan_list).wrapping_offset((((count).wrapping_sub((((1 as i32)) as u32)))) as isize))).chan_num) as i32)) == ((0 as i32)))) || (((((((*(chan_list).wrapping_offset((count) as isize))).chan_num) as i32)) == ((0 as i32))))) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Frequency %d invalid in current reg domain\0".as_ptr()) as *const u8), ((b"reg_freq_to_chan_for_chlist\0".as_ptr()) as *const u8), freq);
            return (0 as u8);
        }
        return ((((((((*(chan_list).wrapping_offset((((count).wrapping_sub((((1 as i32)) as u32)))) as isize))).chan_num) as u32)).wrapping_add({ let __a: u32 = ((freq).wrapping_sub(((*(chan_list).wrapping_offset((((count).wrapping_sub((((1 as i32)) as u32)))) as isize))).center_freq)); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u8);
    } // label: end
    { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid frequency %d\0".as_ptr()) as *const u8), ((b"reg_freq_to_chan_for_chlist\0".as_ptr()) as *const u8), freq);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
    return (0 as u8);
    0 as u8
}

// source line 1687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_freq_to_chan(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> u8 {
    let mut chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut chan: u8 = 0 as u8;
    let mut input_6g_pwr_mode: i32 = (1 as i32);
    if ((freq) == ((0 as u32))) {
        __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Invalid freq %d\0".as_ptr()) as *const u8), freq);
        return (0 as u8);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_freq_to_chan\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    chan_list = (((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel);
    chan = reg_freq_to_chan_for_chlist(chan_list, freq, (((102 as i32)) as u32));
    if (chan) != 0 {
        return chan;
    }
    if (!(REG_IS_6GHZ_FREQ(((freq) as u16)))) {
        return chan;
    }
    input_6g_pwr_mode = (1 as i32);
    '__kf_loop_1: while ((input_6g_pwr_mode) < ((13 as i32))) {
        chan_list = reg_get_reg_maschan_lst_frm_6g_pwr_mode(input_6g_pwr_mode, pdev_priv_obj, (0 as u16));
        if (!(!(chan_list).is_null())) {
            return (0 as u8);
        }
        chan = reg_freq_to_chan_for_chlist(chan_list, freq, (((60 as i32)) as u32));
        if (chan) != 0 {
            break '__kf_loop_1;
        }
        { let __old = input_6g_pwr_mode; let __nv = (__old).wrapping_add(1); input_6g_pwr_mode = __nv; __old };
    }
    return chan;
}

// source line 1736
unsafe extern "C" fn reg_compute_chan_to_freq_for_chlist(mut chan_list: *mut regulatory_channel, mut chan_num: u8, mut min_chan_range: u32, mut max_chan_range: u32) -> u16 {
    let mut count: u16 = 0 as u16;
    '__lbl_end: {
        if (((((reg_is_chan_enum_invalid(min_chan_range)) as i32)) != 0) || ((((reg_is_chan_enum_invalid(max_chan_range)) as i32)) != 0)) {
            __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Invalid channel range: min_chan_range: 0x%X max_chan_range: 0x%X\0".as_ptr()) as *const u8), min_chan_range, max_chan_range);
            return (0 as u16);
        }
        {
            count = ((min_chan_range) as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((((count) as u32)) <= (max_chan_range))) { break '__kf_loop_1; }
                if ((((((*(chan_list).wrapping_offset((count) as isize))).state) != ((0 as u32)))) && ((!((((((((*(chan_list).wrapping_offset((count) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0)))) {
                    if ((((((((*(chan_list).wrapping_offset((count) as isize))).chan_num) as i32)) >= (((chan_num) as i32)))) && (((((((*(chan_list).wrapping_offset((count) as isize))).chan_num) as i32)) != ((0 as i32))))) {
                        break '__kf_loop_1;
                    }
                }
            }
        }
        if ((((count) as u32)) == (((max_chan_range).wrapping_add((((1 as i32)) as u32))))) {
            break '__lbl_end;
        }
        if ((((((*(chan_list).wrapping_offset((count) as isize))).chan_num) as i32)) == (((chan_num) as i32))) {
            if (((((((*(chan_list).wrapping_offset((count) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0 {
                qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel %d disabled in current reg domain\0".as_ptr()) as *const u8), ((b"reg_compute_chan_to_freq_for_chlist\0".as_ptr()) as *const u8), ((chan_num) as i32));
            }
            return ((((*(chan_list).wrapping_offset((count) as isize))).center_freq) as u16);
        }
        if ((((count) as u32)) == (min_chan_range)) {
            break '__lbl_end;
        }
        if ((((((((((*(chan_list).wrapping_offset((((((count) as i32)).wrapping_sub((1 as i32)))) as isize))).chan_num) as i32)) == ((0 as i32)))) || (((0 as i32)) != 0))) || (((((((*(chan_list).wrapping_offset((count) as isize))).chan_num) as i32)) == ((0 as i32))))) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel %d invalid in current reg domain\0".as_ptr()) as *const u8), ((b"reg_compute_chan_to_freq_for_chlist\0".as_ptr()) as *const u8), ((chan_num) as i32));
            return (0 as u16);
        }
        return ((((((*(chan_list).wrapping_offset((((((count) as i32)).wrapping_sub((1 as i32)))) as isize))).center_freq).wrapping_add(((((((((chan_num) as i32)).wrapping_sub(((((*(chan_list).wrapping_offset((((((count) as i32)).wrapping_sub((1 as i32)))) as isize))).chan_num) as i32)))).wrapping_mul((5 as i32)))) as u32)))) as u16);
    } // label: end
    __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Invalid channel %d\0".as_ptr()) as *const u8), ((chan_num) as i32));
    return (0 as u16);
    0 as u16
}

// source line 1795
unsafe extern "C" fn reg_compute_chan_to_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan_num: u8, mut min_chan_range: u32, mut max_chan_range: u32) -> u16 {
    let mut chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut freq: u16 = 0 as u16;
    let mut input_6g_pwr_mode: i32 = 0 as i32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_compute_chan_to_freq\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    if ((((min_chan_range) < ((0 as u32)))) || (((max_chan_range) > ((((101 as i32)) as u32))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel range is invalid\0".as_ptr()) as *const u8), ((b"reg_compute_chan_to_freq\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (0 as u16);
    }
    chan_list = (((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel);
    freq = reg_compute_chan_to_freq_for_chlist(chan_list, chan_num, min_chan_range, max_chan_range);
    if (freq) != 0 {
        return freq;
    }
    min_chan_range = ((reg_convert_enum_to_6g_idx(min_chan_range)) as u32);
    max_chan_range = ((reg_convert_enum_to_6g_idx(max_chan_range)) as u32);
    if (((((reg_is_chan_enum_invalid(min_chan_range)) as i32)) != 0) || ((((reg_is_chan_enum_invalid(max_chan_range)) as i32)) != 0)) {
        return freq;
    }
    input_6g_pwr_mode = (1 as i32);
    '__kf_loop_1: while ((input_6g_pwr_mode) < ((13 as i32))) {
        chan_list = reg_get_reg_maschan_lst_frm_6g_pwr_mode(input_6g_pwr_mode, pdev_priv_obj, (0 as u16));
        if (!(!(chan_list).is_null())) {
            return (0 as u16);
        }
        freq = reg_compute_chan_to_freq_for_chlist(chan_list, chan_num, min_chan_range, max_chan_range);
        if (freq) != 0 {
            break '__kf_loop_1;
        }
        { let __old = input_6g_pwr_mode; let __nv = (__old).wrapping_add(1); input_6g_pwr_mode = __nv; __old };
    }
    return freq;
}

// source line 1859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_legacy_chan_to_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan_num: u8) -> u16 {
    let mut min_chan_range: u16 = (0 as u16);
    let mut max_chan_range: u16 = (((41 as i32)) as u16);
    if ((((chan_num) as i32)) == ((0 as i32))) {
        __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Invalid channel %d\0".as_ptr()) as *const u8), ((chan_num) as i32));
        return (0 as u16);
    }
    return reg_compute_chan_to_freq(pdev, chan_num, ((min_chan_range) as u32), ((max_chan_range) as u32));
}

// source line 1876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_program_default_cc(mut pdev: *mut wlan_objmgr_pdev, mut regdmn: u16) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut reg_info: *mut cur_regulatory_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_regulatory_info);
    let mut cc: u16 = ((((1 as i32)).wrapping_neg()) as u16);
    let mut country_index: u16 = ((((1 as i32)).wrapping_neg()) as u16);
    let mut regdmn_pair: u16 = ((((1 as i32)).wrapping_neg()) as u16);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut err: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg soc is NULL\0".as_ptr()) as *const u8), ((b"reg_program_default_cc\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    reg_info = ((__qdf_mem_malloc((376u64), ((b"reg_program_default_cc\0".as_ptr()) as *const u8), (((1893 as i32)) as u32))) as *mut cur_regulatory_info);
    if (!(!(reg_info).is_null())) {
        return (((2 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_program_default_cc\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(reg_info)).psoc = psoc;
    (*(reg_info)).phy_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    (*(reg_info)).num_phy = (((1 as i32)) as u8);
    if ((((regdmn) as i32)) == ((0 as i32))) {
        reg_get_default_country((((&raw mut (regdmn))) as *mut u16));
        { let __old = regdmn; let __nv = (__old | ((((32768 as i32)) as u16))); regdmn = __nv; __nv };
    }
    if (((((regdmn) as i32)) & ((32768 as i32)))) != 0 {
        cc = ((((((regdmn) as i32)) & ((!((32768 as i32)))))) as u16);
        reg_get_rdpair_from_country_code(cc, (((&raw mut (country_index))) as *mut u16), (((&raw mut (regdmn_pair))) as *mut u16));
        err = reg_get_cur_reginfo(reg_info, country_index, regdmn_pair);
        if ((err) == ((((16 as i32)) as u32))) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set country code\n\0".as_ptr()) as *const u8), ((b"reg_program_default_cc\0".as_ptr()) as *const u8));
            __qdf_mem_free((((*(reg_info)).reg_rules_2g_ptr) as *mut core::ffi::c_void));
            __qdf_mem_free((((*(reg_info)).reg_rules_5g_ptr) as *mut core::ffi::c_void));
            __qdf_mem_free(((reg_info) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
        (*(pdev_priv_obj)).ctry_code = cc;
    } else {
        err = reg_get_rdpair_from_regdmn_id(regdmn, (((&raw mut (regdmn_pair))) as *mut u16));
        if ((err) == ((((16 as i32)) as u32))) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get regdmn idx for regdmn pair: %x\0".as_ptr()) as *const u8), ((b"reg_program_default_cc\0".as_ptr()) as *const u8), ((regdmn) as i32));
            __qdf_mem_free((((*(reg_info)).reg_rules_2g_ptr) as *mut core::ffi::c_void));
            __qdf_mem_free((((*(reg_info)).reg_rules_5g_ptr) as *mut core::ffi::c_void));
            __qdf_mem_free(((reg_info) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
        err = reg_get_cur_reginfo(reg_info, country_index, regdmn_pair);
        if ((err) == ((((16 as i32)) as u32))) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set country code\n\0".as_ptr()) as *const u8), ((b"reg_program_default_cc\0".as_ptr()) as *const u8));
            __qdf_mem_free((((*(reg_info)).reg_rules_2g_ptr) as *mut core::ffi::c_void));
            __qdf_mem_free((((*(reg_info)).reg_rules_5g_ptr) as *mut core::ffi::c_void));
            __qdf_mem_free(((reg_info) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
        (*(pdev_priv_obj)).reg_dmn_pair = regdmn;
    }
    (*(reg_info)).offload_enabled = ((0 as i32)) != 0;
    reg_process_master_chan_list(reg_info);
    __qdf_mem_free((((*(reg_info)).reg_rules_2g_ptr) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(reg_info)).reg_rules_5g_ptr) as *mut core::ffi::c_void));
    __qdf_mem_free(((reg_info) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1971
unsafe extern "C" fn reg_program_chan_list_po(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut rd: *mut cc_regdmn_s) -> u32 {
    let mut reg_info: *mut cur_regulatory_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cur_regulatory_info);
    let mut country_index: u16 = ((((1 as i32)).wrapping_neg()) as u16);
    let mut regdmn_pair: u16 = ((((1 as i32)).wrapping_neg()) as u16);
    let mut err: u32 = 0 as u32;
    reg_info = ((__qdf_mem_malloc((376u64), ((b"reg_program_chan_list_po\0".as_ptr()) as *const u8), (((1980 as i32)) as u32))) as *mut cur_regulatory_info);
    if (!(!(reg_info).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(reg_info)).psoc = psoc;
    (*(reg_info)).phy_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    if (((((*(rd)).flags) as i32)) == ((1 as i32))) {
        reg_get_rdpair_from_country_code(((*(rd)).cc).country_code, (((&raw mut (country_index))) as *mut u16), (((&raw mut (regdmn_pair))) as *mut u16));
    } else {
        if (((((*(rd)).flags) as i32)) == ((3 as i32))) {
            reg_get_rdpair_from_country_iso((((&raw mut ((*(rd)).cc).alpha)) as *mut u8), (((&raw mut (country_index))) as *mut u16), (((&raw mut (regdmn_pair))) as *mut u16));
        } else {
            if (((((*(rd)).flags) as i32)) == ((2 as i32))) {
                err = reg_get_rdpair_from_regdmn_id((((*(rd)).cc).regdmn).reg_2g_5g_pair_id, (((&raw mut (regdmn_pair))) as *mut u16));
                if ((err) == ((((16 as i32)) as u32))) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get regdmn idx for regdmn pair: %x\0".as_ptr()) as *const u8), ((b"reg_program_chan_list_po\0".as_ptr()) as *const u8), (((((*(rd)).cc).regdmn).reg_2g_5g_pair_id) as i32));
                    __qdf_mem_free((((*(reg_info)).reg_rules_2g_ptr) as *mut core::ffi::c_void));
                    __qdf_mem_free((((*(reg_info)).reg_rules_5g_ptr) as *mut core::ffi::c_void));
                    __qdf_mem_free(((reg_info) as *mut core::ffi::c_void));
                    return (((16 as i32)) as u32);
                }
            }
        }
    }
    err = reg_get_cur_reginfo(reg_info, country_index, regdmn_pair);
    if ((err) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set country code\n\0".as_ptr()) as *const u8), ((b"reg_program_chan_list_po\0".as_ptr()) as *const u8));
        __qdf_mem_free((((*(reg_info)).reg_rules_2g_ptr) as *mut core::ffi::c_void));
        __qdf_mem_free((((*(reg_info)).reg_rules_5g_ptr) as *mut core::ffi::c_void));
        __qdf_mem_free(((reg_info) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    (*(reg_info)).offload_enabled = ((0 as i32)) != 0;
    reg_process_master_chan_list(reg_info);
    __qdf_mem_free((((*(reg_info)).reg_rules_2g_ptr) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(reg_info)).reg_rules_5g_ptr) as *mut core::ffi::c_void));
    __qdf_mem_free(((reg_info) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 2036
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_program_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut rd: *mut cc_regdmn_s) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_id: u8 = 0 as u8;
    let mut phy_id: u8 = 0 as u8;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_program_chan_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_program_chan_list\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_program_chan_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (*(psoc_priv_obj)).offload_enabled {
        if (((((((*(rd)).flags) as i32)) == ((3 as i32)))) && ((((((*((((&raw mut ((*(rd)).cc).alpha)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((79 as i32))))) {
            (*(pdev_priv_obj)).indoor_chan_enabled = ((0 as i32)) != 0;
        } else {
            (*(pdev_priv_obj)).indoor_chan_enabled = ((1 as i32)) != 0;
        }
        pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
        tx_ops = reg_get_psoc_tx_ops(psoc);
        if ((*(tx_ops)).get_phy_id_from_pdev_id).is_some() {
            (((*(tx_ops)).get_phy_id_from_pdev_id).unwrap_unchecked())(psoc, pdev_id, (((&raw mut (phy_id))) as *mut u8));
        } else {
            phy_id = pdev_id;
        }
        if ((*(tx_ops)).set_user_country_code).is_some() {
            (*((((&raw mut (*(psoc_priv_obj)).new_init_ctry_pending)) as *mut bool)).wrapping_offset((phy_id) as isize)) = ((1 as i32)) != 0;
            return (((*(tx_ops)).set_user_country_code).unwrap_unchecked())(psoc, pdev_id, rd);
        }
        return (((16 as i32)) as u32);
    }
    return reg_program_chan_list_po(psoc, pdev, rd);
}

// source line 2089
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_current_cc(mut pdev: *mut wlan_objmgr_pdev, mut rd: *mut cc_regdmn_s) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv is NULL\0".as_ptr()) as *const u8), ((b"reg_get_current_cc\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((*(rd)).flags) as i32)) == ((1 as i32))) {
        ((*(rd)).cc).country_code = (*(pdev_priv_obj)).ctry_code;
    } else {
        if (((((*(rd)).flags) as i32)) == ((3 as i32))) {
            qdf_mem_copy((((((&raw mut ((*(rd)).cc).alpha)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(pdev_priv_obj)).current_country)) as *mut u8)) as *const core::ffi::c_void), (((3u64)) as u32));
        } else {
            if (((((*(rd)).flags) as i32)) == ((2 as i32))) {
                (((*(rd)).cc).regdmn).reg_2g_5g_pair_id = (*(pdev_priv_obj)).reg_dmn_pair;
                (((*(rd)).cc).regdmn).sixg_superdmn_id = (*(pdev_priv_obj)).reg_6g_superid;
            }
        }
    }
    return (0 as u32);
}

// source line 2113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_regdb_offloaded(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_regdb_offloaded\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(psoc_priv_obj)).offload_enabled = val;
    return (0 as u32);
}

// source line 2129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_curr_regdomain(mut pdev: *mut wlan_objmgr_pdev, mut cur_regdmn: *mut cur_regdmn_info) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut index: u16 = 0 as u16;
    let mut num_reg_dmn: i32 = 0 as i32;
    let mut phy_id: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    psoc = wlan_pdev_get_psoc(pdev);
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_curr_regdomain\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(tx_ops)).get_phy_id_from_pdev_id).is_some() {
        (((*(tx_ops)).get_phy_id_from_pdev_id).unwrap_unchecked())(psoc, pdev_id, (((&raw mut (phy_id))) as *mut u8));
    } else {
        phy_id = pdev_id;
    }
    (*(cur_regdmn)).regdmn_pair_id = ((((*((((&raw mut (*(psoc_priv_obj)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).reg_dmn_pair) as u16);
    reg_get_num_reg_dmn_pairs((((&raw mut (num_reg_dmn))) as *mut i32));
    {
        index = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as i32)) < (num_reg_dmn))) { break '__kf_loop_1; }
            if ((((((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((index) as isize))).reg_dmn_pair_id) as i32)) == ((((*(cur_regdmn)).regdmn_pair_id) as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((index) as i32)) == (num_reg_dmn)) {
        __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"invalid regdomain\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(cur_regdmn)).dmn_id_2g = ((((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((index) as isize))).dmn_id_2g) as u16);
    (*(cur_regdmn)).dmn_id_5g = ((((*((((&raw const (g_reg_dmn_pairs))) as *const reg_domain_pair)).wrapping_offset((index) as isize))).dmn_id_5g) as u16);
    (*(cur_regdmn)).ctl_2g = ((*((((&raw const (regdomains_2g))) as *const regdomain)).wrapping_offset(((*(cur_regdmn)).dmn_id_2g) as isize))).ctl_val;
    (*(cur_regdmn)).ctl_5g = ((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset(((*(cur_regdmn)).dmn_id_5g) as isize))).ctl_val;
    (*(cur_regdmn)).dfs_region = ((((*((((&raw const (regdomains_5g))) as *const regdomain)).wrapping_offset(((*(cur_regdmn)).dmn_id_5g) as isize))).dfs_region) as u8);
    return (0 as u32);
}

// source line 2180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_modify_chan_144(mut pdev: *mut wlan_objmgr_pdev, mut enable_ch_144: bool) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut status: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_modify_chan_144\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((*(pdev_priv_obj)).en_chan_144) as i32)) == (((enable_ch_144) as i32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: chan 144 is already  %d\0".as_ptr()) as *const u8), ((b"reg_modify_chan_144\0".as_ptr()) as *const u8), ((enable_ch_144) as i32));
        return (0 as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_modify_chan_144\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_modify_chan_144\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"setting chan 144: %d\0".as_ptr()) as *const u8), ((enable_ch_144) as i32));
    (*(pdev_priv_obj)).en_chan_144 = enable_ch_144;
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(reg_tx_ops)).fill_umac_legacy_chanlist).is_some() {
        (((*(reg_tx_ops)).fill_umac_legacy_chanlist).unwrap_unchecked())(pdev, (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel));
    }
    status = reg_send_scheduler_msg_sb(psoc, pdev);
    return status;
}

// source line 2228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_en_chan_144(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_en_chan_144\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(pdev_priv_obj)).en_chan_144;
}

// source line 2241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_hal_reg_cap(mut psoc: *mut wlan_objmgr_psoc) -> *mut wlan_psoc_host_hal_reg_capabilities_ext {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_hal_reg_cap\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_hal_reg_capabilities_ext);
    }
    return (((&raw mut (*(psoc_priv_obj)).reg_cap)) as *mut wlan_psoc_host_hal_reg_capabilities_ext);
}

// source line 2256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_hal_reg_cap(mut psoc: *mut wlan_objmgr_psoc, mut reg_cap: *mut wlan_psoc_host_hal_reg_capabilities_ext, mut phy_cnt: u16) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_hal_reg_cap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((phy_cnt) as i32)) > ((3 as i32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: phy cnt:%d is more than %d\0".as_ptr()) as *const u8), ((b"reg_set_hal_reg_cap\0".as_ptr()) as *const u8), ((phy_cnt) as i32), (3 as i32));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(psoc_priv_obj)).reg_cap)) as *mut wlan_psoc_host_hal_reg_capabilities_ext)) as *mut core::ffi::c_void), ((reg_cap) as *const core::ffi::c_void), ((((((phy_cnt) as u64)).wrapping_mul((48u64)))) as u32));
    return (0 as u32);
}

// source line 2283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_update_hal_cap_wireless_modes(mut psoc: *mut wlan_objmgr_psoc, mut wireless_modes: u64, mut phy_id: u8) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"reg_update_hal_cap_wireless_modes\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_update_hal_cap_wireless_modes\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    { let __lp = ((&raw mut ((*((((&raw mut (*(psoc_priv_obj)).reg_cap)) as *mut wlan_psoc_host_hal_reg_capabilities_ext)).wrapping_offset((phy_id) as isize))).wireless_modes)) as *mut u64; let __old = *__lp; let __nv = (__old | (wireless_modes)); *__lp = __nv; __nv };
    return (0 as u32);
}

// source line 2305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_update_hal_reg_range_caps(mut psoc: *mut wlan_objmgr_psoc, mut low_2g_chan: u32, mut high_2g_chan: u32, mut low_5g_chan: u32, mut high_5g_chan: u32, mut phy_id: u8) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut reg_cap: *mut wlan_psoc_host_hal_reg_capabilities_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_hal_reg_capabilities_ext);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"reg_update_hal_reg_range_caps\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_update_hal_reg_range_caps\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    reg_cap = (((((((&raw mut (*(psoc_priv_obj)).reg_cap)) as *mut wlan_psoc_host_hal_reg_capabilities_ext)).wrapping_offset((phy_id) as isize))) as *mut wlan_psoc_host_hal_reg_capabilities_ext);
    (*(reg_cap)).low_2ghz_chan = low_2g_chan;
    (*(reg_cap)).high_2ghz_chan = high_2g_chan;
    (*(reg_cap)).low_5ghz_chan = low_5g_chan;
    (*(reg_cap)).high_5ghz_chan = high_5g_chan;
    return (0 as u32);
}

// source line 2453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_chan_in_range(mut chan_list: *mut regulatory_channel, mut low_freq_2g: u32, mut high_freq_2g: u32, mut low_freq_5g: u32, mut high_freq_5g: u32, mut ch_enum: u32) -> bool {
    let mut low_limit_2g: u32 = (((102 as i32)) as u32);
    let mut high_limit_2g: u32 = (((102 as i32)) as u32);
    let mut low_limit_5g: u32 = (((102 as i32)) as u32);
    let mut high_limit_5g: u32 = (((102 as i32)) as u32);
    let mut chan_in_range: bool = false;
    let mut chan_enum: u32 = 0 as u32;
    let mut min_bw: u16 = 0 as u16;
    let mut center_freq: u32 = 0 as u32;
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            min_bw = ((*(chan_list).wrapping_offset((chan_enum) as isize))).min_bw;
            center_freq = ((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq;
            if ((((center_freq).wrapping_sub((({ let __a: i32 = ((min_bw) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)))) >= (low_freq_2g)) {
                low_limit_2g = chan_enum;
                break '__kf_loop_1;
            }
        }
    }
    {
        chan_enum = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_2; }
            min_bw = ((*(chan_list).wrapping_offset((chan_enum) as isize))).min_bw;
            center_freq = ((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq;
            if ((((center_freq).wrapping_sub((({ let __a: i32 = ((min_bw) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)))) >= (low_freq_5g)) {
                low_limit_5g = chan_enum;
                break '__kf_loop_2;
            }
        }
    }
    {
        chan_enum = (((101 as i32)) as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_sub(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) >= ((0 as u32)))) { break '__kf_loop_3; }
            min_bw = ((*(chan_list).wrapping_offset((chan_enum) as isize))).min_bw;
            center_freq = ((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq;
            if ((((center_freq).wrapping_add((({ let __a: i32 = ((min_bw) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)))) <= (high_freq_2g)) {
                high_limit_2g = chan_enum;
                break '__kf_loop_3;
            }
            if ((chan_enum) == ((0 as u32))) {
                break '__kf_loop_3;
            }
        }
    }
    {
        chan_enum = (((101 as i32)) as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_sub(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) >= ((0 as u32)))) { break '__kf_loop_4; }
            min_bw = ((*(chan_list).wrapping_offset((chan_enum) as isize))).min_bw;
            center_freq = ((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq;
            if ((((center_freq).wrapping_add((({ let __a: i32 = ((min_bw) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)))) <= (high_freq_5g)) {
                high_limit_5g = chan_enum;
                break '__kf_loop_4;
            }
            if ((chan_enum) == ((0 as u32))) {
                break '__kf_loop_4;
            }
        }
    }
    chan_in_range = ((0 as i32)) != 0;
    if ((((((((low_limit_2g) <= (ch_enum))) && (((high_limit_2g) >= (ch_enum))))) && (((low_limit_2g) != ((((102 as i32)) as u32)))))) && (((high_limit_2g) != ((((102 as i32)) as u32))))) {
        chan_in_range = ((1 as i32)) != 0;
    }
    if ((((((((low_limit_5g) <= (ch_enum))) && (((high_limit_5g) >= (ch_enum))))) && (((low_limit_5g) != ((((102 as i32)) as u32)))))) && (((high_limit_5g) != ((((102 as i32)) as u32))))) {
        chan_in_range = ((1 as i32)) != 0;
    }
    if chan_in_range {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_24ghz_ch_freq(mut freq: u32) -> bool {
    return ((((freq) >= (((*(channel_map).wrapping_offset(((0 as i32)) as isize))).center_freq))) && (((freq) <= (((*(channel_map).wrapping_offset(((13 as i32)) as isize))).center_freq))));
}

// source line 2534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_5ghz_ch_freq(mut freq: u32) -> bool {
    return ((((freq) >= (((*(channel_map).wrapping_offset(((14 as i32)) as isize))).center_freq))) && (((freq) <= (((*(channel_map).wrapping_offset(((41 as i32)) as isize))).center_freq))));
}

// source line 2541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_5ghz_unii3_chan_freq(mut freq: u32) -> bool {
    if (!(((((freq) >= (((*(channel_map).wrapping_offset(((14 as i32)) as isize))).center_freq))) && (((freq) <= (((*(channel_map).wrapping_offset(((41 as i32)) as isize))).center_freq)))))) {
        return ((0 as i32)) != 0;
    }
    if ((((freq) >= ((((5725 as i32)) as u32)))) && (((freq) <= ((((5850 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2558
#[inline(always)]
unsafe extern "C" fn BAND_2G_PRESENT(mut band_mask: u8) -> bool {
    return (!((!((((((band_mask) as u64)) & ((1 as u64)))) != 0))));
}

// source line 2569
#[inline(always)]
unsafe extern "C" fn BAND_5G_PRESENT(mut band_mask: u8) -> bool {
    return (!((!((((((band_mask) as u64)) & ((2 as u64)))) != 0))));
}

// source line 2583
unsafe extern "C" fn reg_is_freq_in_between(mut low_freq: u32, mut high_freq: u32, mut freq: u32) -> bool {
    return ((((low_freq) <= (freq))) && (((freq) <= (high_freq))));
}

// source line 2589
unsafe extern "C" fn reg_is_ranges_overlap(mut low_freq: u32, mut high_freq: u32, mut start_edge_freq: u32, mut end_edge_freq: u32) -> bool {
    return (((((((((reg_is_freq_in_between(start_edge_freq, end_edge_freq, low_freq)) as i32)) != 0) || ((((reg_is_freq_in_between(start_edge_freq, end_edge_freq, high_freq)) as i32)) != 0))) || ((((reg_is_freq_in_between(low_freq, high_freq, start_edge_freq)) as i32)) != 0))) || ((((reg_is_freq_in_between(low_freq, high_freq, end_edge_freq)) as i32)) != 0));
}

// source line 2607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_range_overlap_2g(mut low_freq: u32, mut high_freq: u32) -> bool {
    return reg_is_ranges_overlap(low_freq, high_freq, ((((*((((&raw const (channel_map_global))) as *const chan_map)).wrapping_offset(((0 as i32)) as isize))).center_freq).wrapping_sub((((10 as i32)) as u32))), ((((*((((&raw const (channel_map_global))) as *const chan_map)).wrapping_offset(((13 as i32)) as isize))).center_freq).wrapping_add((((10 as i32)) as u32))));
}

// source line 2614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_range_overlap_5g(mut low_freq: u32, mut high_freq: u32) -> bool {
    return reg_is_ranges_overlap(low_freq, high_freq, ((((*((((&raw const (channel_map_global))) as *const chan_map)).wrapping_offset(((14 as i32)) as isize))).center_freq).wrapping_sub((((10 as i32)) as u32))), ((((*((((&raw const (channel_map_global))) as *const chan_map)).wrapping_offset(((41 as i32)) as isize))).center_freq).wrapping_add((((10 as i32)) as u32))));
}

// source line 2622
unsafe extern "C" fn reg_get_reg_chan(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> *mut regulatory_channel {
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut chan_enum: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_reg_chan\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    }
    chan_enum = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(chan_enum) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid chan enum %d\0".as_ptr()) as *const u8), ((b"reg_get_reg_chan\0".as_ptr()) as *const u8), chan_enum);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    }
    cur_chan_list = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    if ((((*(cur_chan_list).wrapping_offset((chan_enum) as isize))).state) == ((0 as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel %u is not enabled for this pdev\0".as_ptr()) as *const u8), ((b"reg_get_reg_chan\0".as_ptr()) as *const u8), freq);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    }
    return ((((cur_chan_list).wrapping_offset((chan_enum) as isize))) as *mut regulatory_channel);
}

// source line 2649
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_freq_indoor(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut reg_chan: *mut regulatory_channel = reg_get_reg_chan(pdev, freq);
    if (!(!(reg_chan).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg channel is NULL\0".as_ptr()) as *const u8), ((b"reg_is_freq_indoor\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((((((*(reg_chan)).chan_flags) as u64)) & ((512 as u64)))) != 0;
}

// source line 2664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_min_chwidth(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> u16 {
    let mut reg_chan: *mut regulatory_channel = reg_get_reg_chan(pdev, freq);
    if (!(!(reg_chan).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg channel is NULL\0".as_ptr()) as *const u8), ((b"reg_get_min_chwidth\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    return (*(reg_chan)).min_bw;
}

// source line 2678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_max_chwidth(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> u16 {
    let mut reg_chan: *mut regulatory_channel = reg_get_reg_chan(pdev, freq);
    if (!(!(reg_chan).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg channel is NULL\0".as_ptr()) as *const u8), ((b"reg_get_max_chwidth\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    return (*(reg_chan)).max_bw;
}

// source line 2693
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_freq_indoor_in_secondary_list(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut secondary_cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut chan_enum: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_is_freq_indoor_in_secondary_list\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    chan_enum = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(chan_enum) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid chan enum %d\0".as_ptr()) as *const u8), ((b"reg_is_freq_indoor_in_secondary_list\0".as_ptr()) as *const u8), chan_enum);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    secondary_cur_chan_list = (((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel);
    return (((((((*(secondary_cur_chan_list).wrapping_offset((chan_enum) as isize))).chan_flags) as u64)) & ((512 as u64)))) != 0;
}

// source line 2722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_6ghz_chan_freq(mut freq: u16) -> bool {
    return REG_IS_6GHZ_FREQ(freq);
}

// source line 2754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_min_6ghz_chan_freq() -> u16 {
    return ((((*(channel_map).wrapping_offset(((42 as i32)) as isize))).center_freq) as u16);
}

// source line 2759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_max_6ghz_chan_freq() -> u16 {
    return ((((*(channel_map).wrapping_offset(((101 as i32)) as isize))).center_freq) as u16);
}

// source line 2764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_6ghz_psc_chan_freq(mut freq: u16) -> bool {
    if (!(REG_IS_6GHZ_FREQ(freq))) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b" Channel frequency is not a 6GHz frequency\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(({ let __a: u32 = ((((((freq) as u32)).wrapping_sub(((((*((((&raw const (channel_map_global))) as *const chan_map)).wrapping_offset(((43 as i32)) as isize))).center_freq).wrapping_sub((((5 as i32)) as u32)))))).wrapping_add((((55 as i32)) as u32))); let __b: u32 = (((80 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
        return ((1 as i32)) != 0;
    }
    __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Channel freq %d MHz is not a 6GHz PSC frequency\0".as_ptr()) as *const u8), ((freq) as i32));
    return ((0 as i32)) != 0;
}

// source line 2781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_6g_freq_indoor(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    return (((((REG_IS_6GHZ_FREQ(((freq) as u16))) as i32)) != 0) && ((((reg_is_freq_indoor(pdev, freq)) as i32)) != 0));
}

// source line 2797
unsafe extern "C" fn reg_get_max_psd(mut freq: u32, mut bw: u16, mut reg_ap: u32, mut reg_client: u32, mut tx_power: *mut u8) -> u32 {
    if ((((((reg_ap) == ((0 as u32)))) || (((reg_ap) == ((((2 as i32)) as u32)))))) || ((((reg_is_ap_power_type_c2c(reg_ap)) as i32)) != 0)) {
        match ((reg_client) as i128) {
            0 => '__kf_sw_1: {
                (*(tx_power)) = ((((1 as i32)).wrapping_neg()) as u8);
                return (0 as u32);
            },
            1 => '__kf_sw_1: {
                (*(tx_power)) = (((5 as i32)) as u8);
                return (0 as u32);
            },
            _ => '__kf_sw_1: {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid client type\0".as_ptr()) as *const u8), ((b"reg_get_max_psd\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((16 as i32)) as u32);
            },
        }
    }
    return (((16 as i32)) as u32);
}

// source line 2834
unsafe extern "C" fn reg_get_max_eirp(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut bw: u16, mut reg_ap: u32, mut reg_client: u32, mut tx_power: *mut u8) -> u32 {
    if ((((((reg_ap) == ((0 as u32)))) || (((reg_ap) == ((((2 as i32)) as u32)))))) || ((((reg_is_ap_power_type_c2c(reg_ap)) as i32)) != 0)) {
        match ((reg_client) as i128) {
            0 => '__kf_sw_1: {
                (*(tx_power)) = reg_get_channel_reg_power_for_freq(pdev, freq);
                return (0 as u32);
            },
            1 => '__kf_sw_1: {
                (*(tx_power)) = (((24 as i32)) as u8);
                return (0 as u32);
            },
            _ => '__kf_sw_1: {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid client type\0".as_ptr()) as *const u8), ((b"reg_get_max_eirp\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return (((16 as i32)) as u32);
            },
        }
    }
    return (((16 as i32)) as u32);
}

// source line 2861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_max_txpower_for_6g_tpe(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut bw: u8, mut reg_ap: u32, mut reg_client: u32, mut is_psd: bool, mut tx_power: *mut u8) -> u32 {
    if (!(REG_IS_6GHZ_FREQ(((freq) as u16)))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %d is not a 6G channel frequency\0".as_ptr()) as *const u8), ((b"reg_get_max_txpower_for_6g_tpe\0".as_ptr()) as *const u8), freq);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if is_psd {
        return reg_get_max_psd(freq, ((bw) as u16), reg_ap, reg_client, tx_power);
    }
    return reg_get_max_eirp(pdev, freq, ((bw) as u16), reg_ap, reg_client, tx_power);
}

// source line 2885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_6ghz_unii5_chan_freq(mut freq: u32) -> bool {
    if (!(REG_IS_6GHZ_FREQ(((freq) as u16)))) {
        return ((0 as i32)) != 0;
    }
    if ((((freq) >= ((((5935 as i32)) as u32)))) && (((freq) <= ((((6415 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2902
#[inline(always)]
unsafe extern "C" fn BAND_6G_PRESENT(mut band_mask: u8) -> bool {
    return (!((!((((((band_mask) as u64)) & ((4 as u64)))) != 0))));
}

// source line 2923
#[inline(always)]
unsafe extern "C" fn IS_5GHZ_CHAN_ENABLED(mut chan: *mut regulatory_channel, mut treat_nol_as_enabled: bool) -> bool {
    if treat_nol_as_enabled {
        return (!(reg_is_chan_disabled_and_not_nol(chan)));
    }
    return (!(reg_is_chan_disabled((*(chan)).chan_flags, (*(chan)).state)));
}

// source line 2948
unsafe extern "C" fn reg_get_band_from_cur_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut band_mask: u8, mut channel_list: *mut regulatory_channel, mut cur_chan_list: *mut regulatory_channel, mut treat_nol_as_enabled: bool) -> u16 {
    let mut i: u16 = 0 as u16;
    let mut num_channels: u16 = (0 as u16);
    if BAND_2G_PRESENT(band_mask) {
        {
            i = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) <= ((13 as i32)))) { break '__kf_loop_1; }
                if (!(reg_is_chan_disabled(((*(cur_chan_list).wrapping_offset((i) as isize))).chan_flags, ((*(cur_chan_list).wrapping_offset((i) as isize))).state))) {
                    (*(channel_list).wrapping_offset((num_channels) as isize)) = (*(cur_chan_list).wrapping_offset((i) as isize));
                    { let __old = num_channels; let __nv = (__old).wrapping_add(1); num_channels = __nv; __old };
                }
            }
        }
    }
    if BAND_5G_PRESENT(band_mask) {
        {
            i = (((14 as i32)) as u16);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) <= ((41 as i32)))) { break '__kf_loop_2; }
                if IS_5GHZ_CHAN_ENABLED(((((cur_chan_list).wrapping_offset((i) as isize))) as *mut regulatory_channel), treat_nol_as_enabled) {
                    (*(channel_list).wrapping_offset((num_channels) as isize)) = (*(cur_chan_list).wrapping_offset((i) as isize));
                    { let __old = num_channels; let __nv = (__old).wrapping_add(1); num_channels = __nv; __old };
                }
            }
        }
    }
    if BAND_6G_PRESENT(band_mask) {
        {
            i = (((42 as i32)) as u16);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) <= ((101 as i32)))) { break '__kf_loop_3; }
                if (!(reg_is_chan_disabled(((*(cur_chan_list).wrapping_offset((i) as isize))).chan_flags, ((*(cur_chan_list).wrapping_offset((i) as isize))).state))) {
                    (*(channel_list).wrapping_offset((num_channels) as isize)) = (*(cur_chan_list).wrapping_offset((i) as isize));
                    { let __old = num_channels; let __nv = (__old).wrapping_add(1); num_channels = __nv; __old };
                }
            }
        }
    }
    if (!((num_channels) != 0)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to retrieve the channel list\0".as_ptr()) as *const u8), ((b"reg_get_band_from_cur_chan_list\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    return num_channels;
}

// source line 2993
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_band_channel_list(mut pdev: *mut wlan_objmgr_pdev, mut band_mask: u8, mut channel_list: *mut regulatory_channel) -> u16 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_band_channel_list\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    return reg_get_band_from_cur_chan_list(pdev, band_mask, channel_list, (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel), ((0 as i32)) != 0);
}

// source line 3012
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_band_channel_list_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut band_mask: u8, mut channel_list: *mut regulatory_channel, mut in_6g_pwr_mode: i32, mut treat_nol_as_enabled: bool) -> u16 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut reg_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut nchan: u16 = 0 as u16;
    '__lbl_err: {
        nchan = (0 as u16);
        reg_chan_list = ((__qdf_mem_malloc((3672 as u64), ((b"reg_get_band_channel_list_for_pwrmode\0".as_ptr()) as *const u8), (((3023 as i32)) as u32))) as *mut regulatory_channel);
        if (!(!(reg_chan_list).is_null())) {
            return (0 as u16);
        }
        pdev_priv_obj = reg_get_pdev_obj(pdev);
        if (!(!(pdev_priv_obj).is_null())) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_band_channel_list_for_pwrmode\0".as_ptr()) as *const u8));
            break '__lbl_err;
        }
        if (reg_get_pwrmode_chan_list(pdev, reg_chan_list, in_6g_pwr_mode)) != 0 {
            __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Unable to get powermode channel list\0".as_ptr()) as *const u8));
            break '__lbl_err;
        }
        nchan = reg_get_band_from_cur_chan_list(pdev, band_mask, channel_list, reg_chan_list, treat_nol_as_enabled);
    } // label: err
    __qdf_mem_free(((reg_chan_list) as *mut core::ffi::c_void));
    return nchan;
    0 as u16
}

// source line 3052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_secondary_band_channel_list(mut pdev: *mut wlan_objmgr_pdev, mut band_mask: u8, mut channel_list: *mut regulatory_channel) -> u16 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_secondary_band_channel_list\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    return reg_get_band_from_cur_chan_list(pdev, band_mask, channel_list, (((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel), ((0 as i32)) != 0);
}

// source line 3070
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_chan_band_to_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan_num: u8, mut band_mask: u8) -> u32 {
    let mut min_chan: u32 = 0 as u32;
    let mut max_chan: u32 = 0 as u32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut freq: u16 = 0 as u16;
    if ((((chan_num) as i32)) == ((0 as i32))) {
        __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Invalid channel %d\0".as_ptr()) as *const u8), ((chan_num) as i32));
        return (0 as u32);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_chan_band_to_freq\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if BAND_6G_PRESENT(band_mask) {
        if (((((BAND_2G_PRESENT(band_mask)) as i32)) != 0) || ((((BAND_5G_PRESENT(band_mask)) as i32)) != 0)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Incorrect band_mask %x\0".as_ptr()) as *const u8), ((b"reg_chan_band_to_freq\0".as_ptr()) as *const u8), ((band_mask) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (0 as u32);
        }
        if ((((chan_num) as i32)) == ((2 as i32))) {
            let mut mas_chan_list: *mut regulatory_channel = (((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel);
            if ((((((*(mas_chan_list).wrapping_offset(((42 as i32)) as isize))).state) != ((0 as u32)))) && ((!((((((((*(mas_chan_list).wrapping_offset(((42 as i32)) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0)))) {
                return ((*(mas_chan_list).wrapping_offset(((42 as i32)) as isize))).center_freq;
            } else {
                return (0 as u32);
            }
        }
        min_chan = (((43 as i32)) as u32);
        max_chan = (((101 as i32)) as u32);
        return ((reg_compute_chan_to_freq(pdev, chan_num, min_chan, max_chan)) as u32);
    } else {
        if BAND_2G_PRESENT(band_mask) {
            min_chan = (0 as u32);
            max_chan = (((13 as i32)) as u32);
            freq = reg_compute_chan_to_freq(pdev, chan_num, min_chan, max_chan);
            if ((((freq) as i32)) != ((0 as i32))) {
                return ((freq) as u32);
            }
        }
        if BAND_5G_PRESENT(band_mask) {
            min_chan = (((14 as i32)) as u32);
            max_chan = (((41 as i32)) as u32);
            return ((reg_compute_chan_to_freq(pdev, chan_num, min_chan, max_chan)) as u32);
        }
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Incorrect band_mask %x\0".as_ptr()) as *const u8), ((b"reg_chan_band_to_freq\0".as_ptr()) as *const u8), ((band_mask) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (0 as u32);
    }
    0 as u32
}

// source line 3154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_ch_num(mut ch_enum: u32) -> u32 {
    return ((((*(channel_map).wrapping_offset((ch_enum) as isize))).chan_num) as u32);
}

// source line 3159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_ch_to_freq(mut ch_enum: u32) -> u32 {
    return ((*(channel_map).wrapping_offset((ch_enum) as isize))).center_freq;
}

// source line 3164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_max_5ghz_ch_num() -> u8 {
    return g_reg_max_5g_chan_num;
}

// source line 3170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_min_24ghz_chan_freq() -> u32 {
    return ((*(channel_map).wrapping_offset(((0 as i32)) as isize))).center_freq;
}

// source line 3175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_max_24ghz_chan_freq() -> u32 {
    return ((*(channel_map).wrapping_offset(((13 as i32)) as isize))).center_freq;
}

// source line 3180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_min_5ghz_chan_freq() -> u32 {
    return ((*(channel_map).wrapping_offset(((14 as i32)) as isize))).center_freq;
}

// source line 3185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_max_5ghz_chan_freq() -> u32 {
    return ((*(channel_map).wrapping_offset(((41 as i32)) as isize))).center_freq;
}

// source line 3191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_enable_dfs_channels(mut pdev: *mut wlan_objmgr_pdev, mut enable: bool) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_enable_dfs_channels\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((*(pdev_priv_obj)).dfs_enabled) as i32)) == (((enable) as i32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: dfs_enabled is already set to %d\0".as_ptr()) as *const u8), ((b"reg_enable_dfs_channels\0".as_ptr()) as *const u8), ((enable) as i32));
        return (0 as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_enable_dfs_channels\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_enable_dfs_channels\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_trace_msg((((81 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: set dfs_enabled: %d\0".as_ptr()) as *const u8), ((b"reg_enable_dfs_channels\0".as_ptr()) as *const u8), ((enable) as i32));
    (*(pdev_priv_obj)).dfs_enabled = enable;
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(reg_tx_ops)).fill_umac_legacy_chanlist).is_some() {
        (((*(reg_tx_ops)).fill_umac_legacy_chanlist).unwrap_unchecked())(pdev, (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel));
    }
    status = reg_send_scheduler_msg_sb(psoc, pdev);
    return status;
}

// source line 3244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_regdmn_en302502_applicable(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut cur_reg_dmn: cur_regdmn_info = core::mem::zeroed::<cur_regdmn_info>();
    let mut status: u32 = reg_get_curr_regdomain(pdev, (((&raw mut (cur_reg_dmn))) as *mut cur_regdmn_info));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get reg domain\0".as_ptr()) as *const u8), ((b"reg_is_regdmn_en302502_applicable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return reg_en302_502_regdmn((cur_reg_dmn).regdmn_pair_id);
}

// source line 3259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_phybitmap(mut pdev: *mut wlan_objmgr_pdev, mut phybitmap: *mut u16) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_phybitmap\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(phybitmap)) = (((*(pdev_priv_obj)).phybitmap) as u16);
    return (0 as u32);
}

// source line 3276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_update_channel_ranges(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut reg_cap_ptr: *mut wlan_psoc_host_hal_reg_capabilities_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_hal_reg_capabilities_ext);
    let mut cnt: u32 = 0 as u32;
    let mut phy_id: u8 = 0 as u8;
    let mut pdev_id: u8 = 0 as u8;
    let mut status: u32 = (0 as u32);
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_update_channel_ranges\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_update_channel_ranges\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(reg_tx_ops)).get_phy_id_from_pdev_id).is_some() {
        (((*(reg_tx_ops)).get_phy_id_from_pdev_id).unwrap_unchecked())(psoc, pdev_id, (((&raw mut (phy_id))) as *mut u8));
    } else {
        phy_id = pdev_id;
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_update_channel_ranges\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    reg_cap_ptr = (((&raw mut (*(psoc_priv_obj)).reg_cap)) as *mut wlan_psoc_host_hal_reg_capabilities_ext);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((*(reg_cap_ptr)).phy_id) == (((phy_id) as u32))) {
                break '__kf_loop_1;
            }
            { let __old = reg_cap_ptr; let __nv = (__old).wrapping_offset(1); reg_cap_ptr = __nv; __old };
        }
    }
    if ((cnt) == ((((3 as i32)) as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: extended capabilities not found for pdev\0".as_ptr()) as *const u8), ((b"reg_update_channel_ranges\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    (*(pdev_priv_obj)).range_2g_low = (*(reg_cap_ptr)).low_2ghz_chan;
    (*(pdev_priv_obj)).range_2g_high = (*(reg_cap_ptr)).high_2ghz_chan;
    (*(pdev_priv_obj)).range_5g_low = (*(reg_cap_ptr)).low_5ghz_chan;
    (*(pdev_priv_obj)).range_5g_high = (*(reg_cap_ptr)).high_5ghz_chan;
    (*(pdev_priv_obj)).wireless_modes = (*(reg_cap_ptr)).wireless_modes;
    return status;
}

// source line 3334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_modify_pdev_chan_range(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut dir: u32 = 0 as u32;
    let mut status: u32 = reg_update_channel_ranges(pdev);
    if ((status) != ((0 as u32))) {
        return status;
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_modify_pdev_chan_range\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"reg_modify_pdev_chan_range\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_modify_pdev_chan_range\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (*(psoc_priv_obj)).offload_enabled {
        dir = (0 as u32);
    } else {
        dir = (((1 as i32)) as u32);
    }
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(reg_tx_ops)).fill_umac_legacy_chanlist).is_some() {
        (((*(reg_tx_ops)).fill_umac_legacy_chanlist).unwrap_unchecked())(pdev, (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel));
    } else {
        if ((dir) == ((0 as u32))) {
            status = reg_send_scheduler_msg_nb(psoc, pdev);
        } else {
            status = reg_send_scheduler_msg_sb(psoc, pdev);
        }
    }
    return status;
}

// source line 3392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_update_pdev_wireless_modes(mut pdev: *mut wlan_objmgr_pdev, mut wireless_modes: u64) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((13 as i32)) as u32))) as *mut wlan_regulatory_pdev_priv_obj);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_update_pdev_wireless_modes\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(pdev_priv_obj)).wireless_modes = wireless_modes;
    return (0 as u32);
}

// source line 3479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_chan_disabled(mut chan_flags: u32, mut chan_state: u32) -> bool {
    return ((((((1 as u64)) & (((chan_flags) as u64)))) != 0) || (((chan_state) == ((0 as u32)))));
}

// source line 3487
unsafe extern "C" fn reg_append_6g_channel_list_with_power(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut ch_list: *mut channel_power, mut count: *mut u8, mut in_6g_pwr_type: i32) {
    let mut sc_entry: *mut super_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut super_chan_info);
    let mut pwr_type: i32 = 0 as i32;
    let mut i: u8 = 0 as u8;
    let mut count_6g: u8 = (*(count));
    pwr_type = in_6g_pwr_type;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((60 as i32)))) { break '__kf_loop_1; }
            sc_entry = (((((((&raw mut (*(pdev_priv_obj)).super_chan_list)) as *mut super_chan_info)).wrapping_offset((i) as isize))) as *mut super_chan_info);
            if ((in_6g_pwr_type) == (((-1i128) as i32))) {
                pwr_type = (*(sc_entry)).best_power_mode;
            }
            if reg_is_supp_pwr_mode_invalid(pwr_type) {
                continue '__kf_loop_1;
            }
            if (!(reg_is_chan_disabled((*((((&raw mut (*(sc_entry)).chan_flags_arr)) as *mut u32)).wrapping_offset((pwr_type) as isize)), (*((((&raw mut (*(sc_entry)).state_arr)) as *mut u32)).wrapping_offset((pwr_type) as isize))))) {
                ((*(ch_list).wrapping_offset((count_6g) as isize))).center_freq = reg_ch_to_freq(((((((i) as i32)).wrapping_add((42 as i32)))) as u32));
                ((*(ch_list).wrapping_offset((count_6g) as isize))).chan_num = ((reg_ch_num(((((((i) as i32)).wrapping_add((42 as i32)))) as u32))) as u8);
                ((*(ch_list).wrapping_offset(({ let __old = count_6g; let __nv = (__old).wrapping_add(1); count_6g = __nv; __old }) as isize))).tx_power = ((*((((&raw mut (*(sc_entry)).reg_chan_pwr)) as *mut psd_val)).wrapping_offset((pwr_type) as isize))).tx_power;
            }
        }
    }
    (*(count)) = count_6g;
}

// source line 3529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_channel_list_with_power(mut pdev: *mut wlan_objmgr_pdev, mut ch_list: *mut channel_power, mut num_chan: *mut u8, mut in_6g_pwr_type: i32) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut count: u8 = 0 as u8;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut max_curr_num_chan: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"reg_get_channel_list_with_power\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_channel_list_with_power\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    if (((!(!(num_chan).is_null()))) || ((!(!(ch_list).is_null())))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan_list or num_ch is NULL\0".as_ptr()) as *const u8), ((b"reg_get_channel_list_with_power\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(num_chan)) = (0 as u8);
    if ((in_6g_pwr_type) == ((0 as i32))) {
        max_curr_num_chan = (((102 as i32)) as u8);
    } else {
        max_curr_num_chan = (((41 as i32)) as u8);
    }
    {
        { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); count = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((max_curr_num_chan) as i32)))) { break '__kf_loop_1; }
            if (!(reg_is_chan_disabled(((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).chan_flags, ((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).state))) {
                ((*(ch_list).wrapping_offset((count) as isize))).center_freq = ((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).center_freq;
                ((*(ch_list).wrapping_offset((count) as isize))).chan_num = ((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).chan_num;
                ((*(ch_list).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize))).tx_power = ((((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).tx_power) as u32);
            }
        }
    }
    if ((in_6g_pwr_type) == ((0 as i32))) {
        (*(num_chan)) = count;
        return (0 as u32);
    }
    reg_append_6g_channel_list_with_power(pdev_priv_obj, ch_list, (((&raw mut (count))) as *mut u8), in_6g_pwr_type);
    (*(num_chan)) = count;
    return (0 as u32);
}

// source line 3590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_channel_list_with_power_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut ch_list: *mut channel_power, mut num_chan: *mut u8) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut reg_channels: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    if (((!(!(num_chan).is_null()))) || ((!(!(ch_list).is_null())))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan_list or num_ch is NULL\0".as_ptr()) as *const u8), ((b"reg_get_channel_list_with_power_for_freq\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_channel_list_with_power_for_freq\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    reg_channels = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); count = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((102 as i32)))) { break '__kf_loop_1; }
            if (((((*(reg_channels).wrapping_offset((i) as isize))).state) != 0) && ((!((((((((*(reg_channels).wrapping_offset((i) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0)))) {
                ((*(ch_list).wrapping_offset((count) as isize))).center_freq = ((*(reg_channels).wrapping_offset((i) as isize))).center_freq;
                ((*(ch_list).wrapping_offset((count) as isize))).chan_num = ((*(reg_channels).wrapping_offset((i) as isize))).chan_num;
                ((*(ch_list).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize))).tx_power = ((((*(reg_channels).wrapping_offset((i) as isize))).tx_power) as u32);
            }
        }
    }
    (*(num_chan)) = ((count) as u8);
    return (0 as u32);
}

// source line 3631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_chan_enum_for_freq(mut freq: u32) -> u32 {
    let mut start: i16 = (0 as i16);
    let mut end: i16 = (((101 as i32)) as i16);
    '__kf_loop_1: while ((((start) as i32)) <= (((end) as i32))) {
        let mut middle: i16 = (({ let __a: i32 = ((((start) as i32)).wrapping_add(((end) as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as i16);
        let mut mid_freq_elem: u32 = ((*(channel_map).wrapping_offset((middle) as isize))).center_freq;
        if ((freq) == (mid_freq_elem)) {
            return ((middle) as u32);
        }
        if ((freq) > (mid_freq_elem)) {
            start = ((((((middle) as i32)).wrapping_add((1 as i32)))) as i16);
        } else {
            end = ((((((middle) as i32)).wrapping_sub((1 as i32)))) as i16);
        }
    }
    __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"invalid channel center frequency %d\0".as_ptr()) as *const u8), freq);
    return (((102 as i32)) as u32);
}

// source line 3654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_freq_present_in_cur_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut chan_enum: u32 = 0 as u32;
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg obj is NULL\0".as_ptr()) as *const u8), ((b"reg_is_freq_present_in_cur_chan_list\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    cur_chan_list = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((*(cur_chan_list).wrapping_offset((chan_enum) as isize))).center_freq) == (freq)) {
                if ((((((*(cur_chan_list).wrapping_offset((chan_enum) as isize))).state) != ((0 as u32)))) && ((!((((((((*(cur_chan_list).wrapping_offset((chan_enum) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0)))) {
                    return ((1 as i32)) != 0;
                }
            }
        }
    }
    __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Channel center frequency %d not found\0".as_ptr()) as *const u8), freq);
    return ((0 as i32)) != 0;
}

// source line 3694
unsafe extern "C" fn is_freq_present_in_resp_list(mut pcl_ch: u32, mut res_msg: *mut get_usable_chan_res_params, mut count: i32) -> bool {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            if ((((*(res_msg).wrapping_offset((i) as isize))).freq) == (pcl_ch)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 3721
unsafe extern "C" fn reg_update_usable_chan_resp(mut pdev: *mut wlan_objmgr_pdev, mut res_msg: *mut get_usable_chan_res_params, mut pcl_ch: *mut u32, mut len: u32, mut iface_mode_mask: u32, mut band_mask: u32, mut count: *mut i32, mut in_6g_pwr_mode: i32) {
    let mut i: i32 = 0 as i32;
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut index: i32 = (*(count));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < (len))) && (((index) < ((102 as i32)))))) { break '__kf_loop_1; }
            if is_freq_present_in_resp_list((*(pcl_ch).wrapping_offset((i) as isize)), res_msg, (*(count))) {
                continue '__kf_loop_1;
            }
            if (!((((band_mask) & ((((((1 as i32)) << ((wlan_reg_freq_to_band((*(pcl_ch).wrapping_offset((i) as isize)))) as u32))) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            (ch_params).ch_width = (((9 as i32)) as u32);
            reg_set_channel_params_for_pwrmode(pdev, (*(pcl_ch).wrapping_offset((i) as isize)), (0 as u32), (((&raw mut (ch_params))) as *mut ch_params), in_6g_pwr_mode, ((1 as i32)) != 0);
            ((*(res_msg).wrapping_offset((index) as isize))).freq = (*(pcl_ch).wrapping_offset((i) as isize));
            { let __lp = ((&raw mut ((*(res_msg).wrapping_offset((index) as isize))).iface_mode_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((iface_mode_mask) as u32))) as u32))); *__lp = __nv; __nv };
            ((*(res_msg).wrapping_offset((index) as isize))).bw = (ch_params).ch_width;
            if ((ch_params).center_freq_seg0) != 0 {
                ((*(res_msg).wrapping_offset((index) as isize))).seg0_freq = (((ch_params).center_freq_seg0) as u32);
            }
            if ((ch_params).center_freq_seg1) != 0 {
                ((*(res_msg).wrapping_offset((index) as isize))).seg1_freq = (((ch_params).center_freq_seg1) as u32);
            }
            { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
        }
    }
    (*(count)) = index;
}

// source line 3778
unsafe extern "C" fn reg_update_conn_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut res_msg: *mut get_usable_chan_res_params, mut mode: u32, mut iftype: u32, mut band_mask: u32, mut count: *mut u32, mut in_6g_pwr_mode: i32) -> u32 {
    let mut pcl_ch: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut weight_list: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut weight_len: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    '__lbl_err: {
        status = (0 as u32);
        pcl_ch = ((__qdf_mem_malloc((408 as u64), ((b"reg_update_conn_chan_list\0".as_ptr()) as *const u8), (((3794 as i32)) as u32))) as *mut u32);
        if (!(!(pcl_ch).is_null())) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pcl_ch invalid\0".as_ptr()) as *const u8), ((b"reg_update_conn_chan_list\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        weight_list = ((__qdf_mem_malloc((102 as u64), ((b"reg_update_conn_chan_list\0".as_ptr()) as *const u8), (((3802 as i32)) as u32))) as *mut u8);
        if (!(!(weight_list).is_null())) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: weight_list invalid\0".as_ptr()) as *const u8), ((b"reg_update_conn_chan_list\0".as_ptr()) as *const u8));
            __qdf_mem_free(((pcl_ch) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"reg_update_conn_chan_list\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_err;
        }
        len = (((102 as i32)) as u32);
        weight_len = (((102 as i32)) as u32);
        status = policy_mgr_get_pcl(psoc, mode, pcl_ch, (((&raw mut (len))) as *mut u32), weight_list, weight_len, (((255 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get pcl failed for mode: %d\0".as_ptr()) as *const u8), ((b"reg_update_conn_chan_list\0".as_ptr()) as *const u8), mode);
            break '__lbl_err;
        }
        reg_update_usable_chan_resp(pdev, res_msg, pcl_ch, len, iftype, band_mask, ((count) as *mut i32), in_6g_pwr_mode);
    } // label: err
    __qdf_mem_free(((pcl_ch) as *mut core::ffi::c_void));
    __qdf_mem_free(((weight_list) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 3847
unsafe extern "C" fn reg_get_usable_channel_con_filter(mut pdev: *mut wlan_objmgr_pdev, mut req_msg: get_usable_chan_req_params, mut res_msg: *mut get_usable_chan_res_params, mut count: *mut i32, mut in_6g_pwr_mode: i32) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut iface_mode_mask: u32 = (req_msg).iface_mode_mask;
    '__kf_loop_1: while (iface_mode_mask) != 0 {
        if (((iface_mode_mask) & ((((8 as i32)) as u32)))) != 0 {
            status = reg_update_conn_chan_list(pdev, res_msg, (((1 as i32)) as u32), (((3 as i32)) as u32), (req_msg).band_mask, ((count) as *mut u32), in_6g_pwr_mode);
            { let __old = iface_mode_mask; let __nv = (__old & ((((!((8 as i32)))) as u32))); iface_mode_mask = __nv; __nv };
        } else {
            if (((iface_mode_mask) & ((((4 as i32)) as u32)))) != 0 {
                status = reg_update_conn_chan_list(pdev, res_msg, (0 as u32), (((2 as i32)) as u32), (req_msg).band_mask, ((count) as *mut u32), in_6g_pwr_mode);
                { let __old = iface_mode_mask; let __nv = (__old & ((((!((4 as i32)))) as u32))); iface_mode_mask = __nv; __nv };
            } else {
                if (((iface_mode_mask) & ((((512 as i32)) as u32)))) != 0 {
                    status = reg_update_conn_chan_list(pdev, res_msg, (((3 as i32)) as u32), (((9 as i32)) as u32), (req_msg).band_mask, ((count) as *mut u32), in_6g_pwr_mode);
                    { let __old = iface_mode_mask; let __nv = (__old & ((((!((512 as i32)))) as u32))); iface_mode_mask = __nv; __nv };
                } else {
                    if (((iface_mode_mask) & ((((256 as i32)) as u32)))) != 0 {
                        status = reg_update_conn_chan_list(pdev, res_msg, (((2 as i32)) as u32), (((8 as i32)) as u32), (req_msg).band_mask, ((count) as *mut u32), in_6g_pwr_mode);
                        { let __old = iface_mode_mask; let __nv = (__old & ((((!((256 as i32)))) as u32))); iface_mode_mask = __nv; __nv };
                    } else {
                        if (((iface_mode_mask) & ((((4096 as i32)) as u32)))) != 0 {
                            status = reg_update_conn_chan_list(pdev, res_msg, (((5 as i32)) as u32), (((12 as i32)) as u32), (req_msg).band_mask, ((count) as *mut u32), in_6g_pwr_mode);
                            { let __old = iface_mode_mask; let __nv = (__old & ((((!((4096 as i32)))) as u32))); iface_mode_mask = __nv; __nv };
                        } else {
                            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mode\0".as_ptr()) as *const u8), ((b"reg_get_usable_channel_con_filter\0".as_ptr()) as *const u8));
                            break '__kf_loop_1;
                        }
                    }
                }
            }
        }
    }
    return status;
}

// source line 3908
unsafe extern "C" fn reg_remove_freq(mut res_msg: *mut get_usable_chan_res_params, mut index: i32) {
    __qdf_trace_noop((((81 as i32)) as u32), ((b"removing freq %d\0".as_ptr()) as *const u8), ((*(res_msg).wrapping_offset((index) as isize))).freq);
    qdf_mem_zero(((((((res_msg).wrapping_offset((index) as isize))) as *mut get_usable_chan_res_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
}

// source line 3917
unsafe extern "C" fn reg_update_list_for_dfs_channel(mut pdev: *mut wlan_objmgr_pdev, mut res_msg: *mut get_usable_chan_res_params, mut chan_enum: u32, mut iface_mode: u32) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = (0 as u32);
    let mut dfs_master_capable: bool = false;
    let mut dfs_discard_for_mode: u8 = 0 as u8;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"reg_update_list_for_dfs_channel\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_mlme_get_dfs_master_capability(psoc, (((&raw mut (dfs_master_capable))) as *mut bool));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get dfs master capable\0".as_ptr()) as *const u8), ((b"reg_update_list_for_dfs_channel\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_mlme_get_dfs_discard_mode(psoc, (((&raw mut (dfs_discard_for_mode))) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get dfs discard mode\0".as_ptr()) as *const u8), ((b"reg_update_list_for_dfs_channel\0".as_ptr()) as *const u8));
        return;
    }
    if (!(wlan_reg_is_dfs_for_freq(pdev, ((*(res_msg).wrapping_offset((chan_enum) as isize))).freq))) {
        return;
    }
    if (((!(dfs_master_capable))) || (((((dfs_discard_for_mode) as i32)) == ((3 as i32))))) {
        { let __lp = ((&raw mut ((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(iface_mode)))); *__lp = __nv; __nv };
        if (!((((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask) != 0)) {
            reg_remove_freq(res_msg, ((chan_enum) as i32));
        }
    } else {
        if ((((((dfs_discard_for_mode) as i32)) == ((2 as i32)))) && ((((iface_mode) & ((((512 as i32)) as u32)))) != 0)) {
            { let __lp = ((&raw mut ((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(iface_mode)))); *__lp = __nv; __nv };
            if (!((((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask) != 0)) {
                reg_remove_freq(res_msg, ((chan_enum) as i32));
            }
        } else {
            if ((((((dfs_discard_for_mode) as i32)) == ((1 as i32)))) && ((((iface_mode) & ((((8 as i32)) as u32)))) != 0)) {
                { let __lp = ((&raw mut ((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(iface_mode)))); *__lp = __nv; __nv };
                if (!((((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask) != 0)) {
                    reg_remove_freq(res_msg, ((chan_enum) as i32));
                }
            }
        }
    }
}

// source line 3973
unsafe extern "C" fn reg_check_p2p_go_indoor_allowed(mut psoc: *mut wlan_objmgr_psoc, mut res_msg: *mut get_usable_chan_res_params, mut chan_state: u32, mut chan_enum: u32, mut iface_mode: u32) -> bool {
    if (((!(ucfg_p2p_get_indoor_ch_support(psoc)))) || ((!(reg_is_state_allowed(chan_state))))) {
        { let __lp = ((&raw mut ((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(iface_mode)))); *__lp = __nv; __nv };
        if (!((((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask) != 0)) {
            reg_remove_freq(res_msg, ((chan_enum) as i32));
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 4007
unsafe extern "C" fn reg_skip_invalid_chan_freq(mut pdev: *mut wlan_objmgr_pdev, mut res_msg: *mut get_usable_chan_res_params, mut no_usable_channels: *mut u32, mut iface_mode_mask: u32) -> u32 {
    let mut chan_enum: u32 = 0 as u32;
    let mut iface_mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut include_indoor_channel: bool = false;
    let mut dfs_master_capable: bool = false;
    let mut enable_srd_chan: u8 = 0 as u8;
    let mut srd_mask: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut ap_pwr_type: u32 = 0 as u32;
    let mut ap_pwr_mode: i32 = 0 as i32;
    let mut chan_state: u32 = 0 as u32;
    let mut is_allowed: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                iface_mode = (0 as u32);
                status = (0 as u32);
                srd_mask = (0 as u8);
                psoc = wlan_pdev_get_psoc(pdev);
                if (!(!(psoc).is_null())) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"reg_skip_invalid_chan_freq\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
                status = ucfg_mlme_get_indoor_channel_support(psoc, (((&raw mut (include_indoor_channel))) as *mut bool));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get indoor channel skip info\0".as_ptr()) as *const u8), ((b"reg_skip_invalid_chan_freq\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
                ucfg_mlme_get_etsi_srd_chan_in_master_mode(psoc, (((&raw mut (enable_srd_chan))) as *mut u8));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get srd chan info\0".as_ptr()) as *const u8), ((b"reg_skip_invalid_chan_freq\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
                status = ucfg_mlme_get_dfs_master_capability(psoc, (((&raw mut (dfs_master_capable))) as *mut bool));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get dfs master capable\0".as_ptr()) as *const u8), ((b"reg_skip_invalid_chan_freq\0".as_ptr()) as *const u8));
                    return status;
                }
                wlan_reg_get_cur_6g_ap_pwr_type(pdev, (((&raw mut (ap_pwr_type))) as *mut u32));
                if ((ap_pwr_type) == ((0 as u32))) {
                    ap_pwr_mode = (1 as i32);
                } else {
                    if ((ap_pwr_type) == ((((1 as i32)) as u32))) {
                        ap_pwr_mode = (2 as i32);
                    } else {
                        if ((ap_pwr_type) == ((((2 as i32)) as u32))) {
                            ap_pwr_mode = (3 as i32);
                        } else {
                            ap_pwr_mode = (13 as i32);
                        }
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!((iface_mode_mask) != 0)) {
                    __kforge_lbl = 8; continue '__kforge_sm;
                }
                if (((iface_mode_mask) & ((((8 as i32)) as u32)))) != 0 {
                    srd_mask = (((1 as i32)) as u8);
                    iface_mode = (((8 as i32)) as u32);
                } else {
                    if (((iface_mode_mask) & ((((512 as i32)) as u32)))) != 0 {
                        srd_mask = (((2 as i32)) as u8);
                        iface_mode = (((512 as i32)) as u32);
                    } else {
                        if (((iface_mode_mask) & ((((4096 as i32)) as u32)))) != 0 {
                            iface_mode = (((4096 as i32)) as u32);
                        } else {
                            __kforge_lbl = 8; continue '__kforge_sm;
                        }
                    }
                }
                chan_enum = (0 as u32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_1
            2 => {
                if (!(((chan_enum) < ((*(no_usable_channels)))))) {
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                if (!((((iface_mode_mask) & ((((4096 as i32)) as u32)))) != 0)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                {
                    if (!(wlan_is_nan_allowed_on_freq(pdev, ((*(res_msg).wrapping_offset((chan_enum) as isize))).freq))) {
                        { let __lp = ((&raw mut ((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(iface_mode)))); *__lp = __nv; __nv };
                    }
                    if (!((((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask) != 0)) {
                        reg_remove_freq(res_msg, ((chan_enum) as i32));
                    }
                }
                __kforge_lbl = 5; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_2
            3 => {
                chan_state = reg_get_channel_state_for_pwrmode(pdev, ((*(res_msg).wrapping_offset((chan_enum) as isize))).freq, ap_pwr_mode);
                if wlan_reg_is_freq_indoor(pdev, ((*(res_msg).wrapping_offset((chan_enum) as isize))).freq) {
                    if (((iface_mode_mask) & ((((512 as i32)) as u32)))) != 0 {
                        is_allowed = reg_check_p2p_go_indoor_allowed(psoc, res_msg, chan_state, chan_enum, iface_mode);
                        if is_allowed {
                            __kforge_lbl = 4; continue '__kforge_sm;
                        }
                    } else {
                        if (((!(reg_is_state_allowed(chan_state)))) || ((!(include_indoor_channel)))) {
                            { let __lp = ((&raw mut ((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(iface_mode)))); *__lp = __nv; __nv };
                            if (!((((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask) != 0)) {
                                reg_remove_freq(res_msg, ((chan_enum) as i32));
                            }
                        }
                    }
                }
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: srd_check
            4 => {
                if (((!((((((enable_srd_chan) as i32)) & (((srd_mask) as i32)))) != 0))) && ((((reg_is_etsi_srd_chan_for_freq(pdev, ((((*(res_msg).wrapping_offset((chan_enum) as isize))).freq) as u16))) as i32)) != 0)) {
                    { let __lp = ((&raw mut ((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(iface_mode)))); *__lp = __nv; __nv };
                    if (!((((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask) != 0)) {
                        reg_remove_freq(res_msg, ((chan_enum) as i32));
                    }
                }
                reg_update_list_for_dfs_channel(pdev, res_msg, chan_enum, iface_mode);
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_2
            5 => {
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_1
            6 => {
                { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old };
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_fend_1
            7 => {
                { let __old = iface_mode_mask; let __nv = (__old & ((!(iface_mode)))); iface_mode_mask = __nv; __nv };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 8;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            8 => {
                return status;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 4148
unsafe extern "C" fn reg_get_usable_channel_no_filter(mut pdev: *mut wlan_objmgr_pdev, mut req_msg: get_usable_chan_req_params, mut res_msg: *mut get_usable_chan_res_params, mut chan_list: *mut regulatory_channel, mut count: *mut i32) -> u32 {
    let mut status: u32 = (0 as u32);
    status = reg_skip_invalid_chan_freq(pdev, res_msg, ((count) as *mut u32), (req_msg).iface_mode_mask);
    return status;
}

// source line 4173
unsafe extern "C" fn reg_get_usable_channel_coex_filter(mut pdev: *mut wlan_objmgr_pdev, mut req_msg: get_usable_chan_req_params, mut res_msg: *mut get_usable_chan_res_params, mut chan_list: *mut regulatory_channel, mut count: *mut i32) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut chan_enum: u32 = 0 as u32;
    let mut i: u32 = (0 as u32);
    let mut freq_range: ch_avoid_freq_type = core::mem::zeroed::<ch_avoid_freq_type>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = (0 as u32);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc\0".as_ptr()) as *const u8), ((b"reg_get_usable_channel_coex_filter\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_usable_channel_coex_filter\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((*(count))) as u32)))) { break '__kf_loop_1; }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((*(psoc_priv_obj)).avoid_freq_list).ch_avoid_range_cnt))) { break '__kf_loop_2; }
                    freq_range = (*((((&raw mut ((*(psoc_priv_obj)).avoid_freq_list).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize));
                    if (((((freq_range).start_freq) <= (((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq))) && ((((freq_range).end_freq) >= (((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq)))) {
                        __qdf_trace_noop((((81 as i32)) as u32), ((b"avoid freq %d\0".as_ptr()) as *const u8), ((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq);
                        reg_remove_freq(res_msg, ((chan_enum) as i32));
                    }
                }
            }
        }
    }
    if ((((((((req_msg).iface_mode_mask) & ((((8 as i32)) as u32)))) != 0) || (((((req_msg).iface_mode_mask) & ((((512 as i32)) as u32)))) != 0))) || (((((req_msg).iface_mode_mask) & ((((4096 as i32)) as u32)))) != 0)) {
        status = reg_skip_invalid_chan_freq(pdev, res_msg, ((count) as *mut u32), (req_msg).iface_mode_mask);
    }
    return status;
}

// source line 4229
unsafe extern "C" fn reg_calculate_mode_mask(mut iface_mode_mask: u32) -> u32 {
    let mut mode_mask: i32 = (0 as i32);
    mode_mask = ((((((((((((((iface_mode_mask) & ((((4 as i32)) as u32)))) | (((iface_mode_mask) & ((((8 as i32)) as u32)))))) | (((iface_mode_mask) & ((((512 as i32)) as u32)))))) | (((iface_mode_mask) & ((((256 as i32)) as u32)))))) | (((iface_mode_mask) & ((((1024 as i32)) as u32)))))) | (((iface_mode_mask) & ((((4096 as i32)) as u32)))))) as i32);
    return ((mode_mask) as u32);
}

// source line 4255
unsafe extern "C" fn reg_add_usable_channel_to_resp(mut pdev: *mut wlan_objmgr_pdev, mut res_msg: *mut get_usable_chan_res_params, mut iface_mode_mask: u32, mut chan_list: *mut regulatory_channel, mut count: *mut i32, mut in_6g_pwr_mode: i32) -> u32 {
    let mut chan_enum: u32 = 0 as u32;
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut status: u32 = (0 as u32);
    let mut mode_mask: u32 = (0 as u32);
    mode_mask = reg_calculate_mode_mask(iface_mode_mask);
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((((chan_enum) < ((((*(count))) as u32)))) && (((chan_enum) < ((((102 as i32)) as u32)))))) { break '__kf_loop_1; }
            (ch_params).ch_width = (((9 as i32)) as u32);
            reg_set_channel_params_for_pwrmode(pdev, ((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq, ((((*(chan_list).wrapping_offset((chan_enum) as isize))).max_bw) as u32), (((&raw mut (ch_params))) as *mut ch_params), in_6g_pwr_mode, ((1 as i32)) != 0);
            ((*(res_msg).wrapping_offset((chan_enum) as isize))).freq = ((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq;
            ((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask = mode_mask;
            if (!((((*(res_msg).wrapping_offset((chan_enum) as isize))).iface_mode_mask) != 0)) {
                qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid iface mask\0".as_ptr()) as *const u8), ((b"reg_add_usable_channel_to_resp\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            ((*(res_msg).wrapping_offset((chan_enum) as isize))).bw = (ch_params).ch_width;
            ((*(res_msg).wrapping_offset((chan_enum) as isize))).state = ((*(chan_list).wrapping_offset((chan_enum) as isize))).state;
            if ((ch_params).center_freq_seg0) != 0 {
                ((*(res_msg).wrapping_offset((chan_enum) as isize))).seg0_freq = (((ch_params).center_freq_seg0) as u32);
            }
            if ((ch_params).center_freq_seg1) != 0 {
                ((*(res_msg).wrapping_offset((chan_enum) as isize))).seg1_freq = (((ch_params).center_freq_seg1) as u32);
            }
        }
    }
    return status;
}

// source line 4298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_reg_get_usable_channel(mut pdev: *mut wlan_objmgr_pdev, mut req_msg: get_usable_chan_req_params, mut res_msg: *mut get_usable_chan_res_params, mut usable_channels: *mut u32, mut in_6g_pwr_mode: i32) -> u32 {
    let mut chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut status: u32 = (0 as u32);
    chan_list = ((__qdf_mem_malloc((3672 as u64), ((b"wlan_reg_get_usable_channel\0".as_ptr()) as *const u8), (((4308 as i32)) as u32))) as *mut regulatory_channel);
    if (!(!(chan_list).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan_list invalid\0".as_ptr()) as *const u8), ((b"wlan_reg_get_usable_channel\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((((req_msg).filter_mask) & ((((1 as i32)) as u32)))) != 0) || ((((!(((((req_msg).filter_mask) & ((((1 as i32)) as u32)))) != 0))) && ((!(((((req_msg).filter_mask) & ((((2 as i32)) as u32)))) != 0)))))) {
        (*(usable_channels)) = ((reg_get_band_channel_list(pdev, (((req_msg).band_mask) as u8), chan_list)) as u32);
        status = reg_add_usable_channel_to_resp(pdev, res_msg, (req_msg).iface_mode_mask, chan_list, ((usable_channels) as *mut i32), in_6g_pwr_mode);
        if (((0 as u32)) != (status)) {
            __qdf_mem_free(((chan_list) as *mut core::ffi::c_void));
            return status;
        }
    }
    if ((((req_msg).filter_mask) & ((((2 as i32)) as u32)))) != 0 {
        status = reg_get_usable_channel_con_filter(pdev, req_msg, res_msg, ((usable_channels) as *mut i32), in_6g_pwr_mode);
    }
    if ((((req_msg).filter_mask) & ((((1 as i32)) as u32)))) != 0 {
        status = reg_get_usable_channel_coex_filter(pdev, req_msg, res_msg, chan_list, ((usable_channels) as *mut i32));
    }
    if (((!(((((req_msg).filter_mask) & ((((1 as i32)) as u32)))) != 0))) && ((!(((((req_msg).filter_mask) & ((((2 as i32)) as u32)))) != 0)))) {
        status = reg_get_usable_channel_no_filter(pdev, req_msg, res_msg, chan_list, ((usable_channels) as *mut i32));
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"usable chan count is %d\0".as_ptr()) as *const u8), (*(usable_channels)));
    __qdf_mem_free(((chan_list) as *mut core::ffi::c_void));
    return status;
}

// source line 4364
unsafe extern "C" fn reg_get_nol_channel_state(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut in_6g_pwr_mode: i32) -> u32 {
    let mut ch_idx: u32 = 0 as u32;
    let mut chan_state: u32 = 0 as u32;
    ch_idx = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(ch_idx) {
        return (((4 as i32)) as u32);
    }
    chan_state = reg_get_chan_state(pdev, ch_idx, in_6g_pwr_mode, ((0 as i32)) != 0);
    return chan_state;
}

// source line 4393
unsafe extern "C" fn reg_get_5g_bonded_chan_state(mut pdev: *mut wlan_objmgr_pdev, mut freq: u16, mut bonded_chan_ptr: *const bonded_channel_freq, mut in_6g_pwr_mode: i32, mut input_punc_bitmap: u16) -> u32 {
    let mut chan_cfreq: u16 = 0 as u16;
    let mut chan_state: u32 = (((4 as i32)) as u32);
    let mut temp_chan_state: u32 = 0 as u32;
    let mut i: u8 = (0 as u8);
    chan_cfreq = (*(bonded_chan_ptr)).start_freq;
    '__kf_loop_1: while ((((chan_cfreq) as i32)) <= ((((*(bonded_chan_ptr)).end_freq) as i32))) {
        if (!(reg_is_chan_bit_punctured(input_punc_bitmap, i))) {
            temp_chan_state = reg_get_nol_channel_state(pdev, ((chan_cfreq) as u32), in_6g_pwr_mode);
            if ((temp_chan_state) < (chan_state)) {
                chan_state = temp_chan_state;
            }
        }
        chan_cfreq = ((((((chan_cfreq) as i32)).wrapping_add((20 as i32)))) as u16);
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    return chan_state;
}

// source line 4421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_5g_chan_state(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut bw: u32, mut in_6g_pwr_mode: i32, mut input_punc_bitmap: u16) -> u32 {
    let mut ch_indx: u32 = 0 as u32;
    let mut chan_state: u32 = 0 as u32;
    let mut bw_enabled: bool = ((0 as i32)) != 0;
    let mut bonded_chan_ptr: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut min_bw: u16 = 0 as u16;
    let mut max_bw: u16 = 0 as u16;
    if ((bw) > ((((4 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bw passed is not good\0".as_ptr()) as *const u8), ((b"reg_get_5g_chan_state\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    if ((bw) == ((0 as u32))) {
        return reg_get_nol_channel_state(pdev, freq, in_6g_pwr_mode);
    }
    bonded_chan_ptr = reg_get_bonded_chan_entry(freq, bw, (0 as u32));
    if (!(!(bonded_chan_ptr).is_null())) {
        return (((4 as i32)) as u32);
    }
    chan_state = reg_get_5g_bonded_chan_state(pdev, ((freq) as u16), bonded_chan_ptr, in_6g_pwr_mode, input_punc_bitmap);
    if ((((chan_state) == ((((4 as i32)) as u32)))) || (((chan_state) == ((0 as u32))))) {
        return chan_state;
    }
    ch_indx = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(ch_indx) {
        return (((4 as i32)) as u32);
    }
    if (reg_get_min_max_bw_reg_chan_list(pdev, ch_indx, in_6g_pwr_mode, (((&raw mut (min_bw))) as *mut u16), (((&raw mut (max_bw))) as *mut u16))) != 0 {
        return (((4 as i32)) as u32);
    }
    if ((bw) == ((((5 as i32)) as u32))) {
        bw_enabled = ((1 as i32)) != 0;
    } else {
        if ((bw) == ((((6 as i32)) as u32))) {
            bw_enabled = ((((((min_bw) as i32)) <= ((10 as i32)))) && (((((max_bw) as i32)) >= ((10 as i32)))));
        } else {
            if ((bw) == ((0 as u32))) {
                bw_enabled = ((((((min_bw) as i32)) <= ((20 as i32)))) && (((((max_bw) as i32)) >= ((20 as i32)))));
            } else {
                if ((bw) == ((((1 as i32)) as u32))) {
                    bw_enabled = ((((((min_bw) as i32)) <= ((40 as i32)))) && (((((max_bw) as i32)) >= ((40 as i32)))));
                } else {
                    if ((bw) == ((((2 as i32)) as u32))) {
                        bw_enabled = ((((((min_bw) as i32)) <= ((80 as i32)))) && (((((max_bw) as i32)) >= ((80 as i32)))));
                    } else {
                        if ((bw) == ((((3 as i32)) as u32))) {
                            bw_enabled = ((((((min_bw) as i32)) <= ((160 as i32)))) && (((((max_bw) as i32)) >= ((160 as i32)))));
                        } else {
                            if ((bw) == ((((4 as i32)) as u32))) {
                                bw_enabled = ((((((min_bw) as i32)) <= ((80 as i32)))) && (((((max_bw) as i32)) >= ((80 as i32)))));
                            }
                        }
                    }
                }
            }
        }
    }
    if bw_enabled {
        return chan_state;
    } else {
        return (0 as u32);
    }
    0 as u32
}

// source line 4491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_ch_state_based_on_nol_flag(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut ch_params: *mut ch_params, mut in_6g_pwr_mode: i32, mut treat_nol_chan_as_disabled: bool) -> u32 {
    let mut input_punc_bitmap: u16 = reg_fetch_punc_bitmap(ch_params);
    if treat_nol_chan_as_disabled {
        return wlan_reg_get_5g_bonded_channel_state_for_pwrmode(pdev, freq, ch_params, in_6g_pwr_mode);
    }
    return reg_get_5g_chan_state(pdev, freq, (*(ch_params)).ch_width, in_6g_pwr_mode, input_punc_bitmap);
}

// source line 4512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_ch_width_320(mut ch_width: u32) -> bool {
    if ((ch_width) == ((((7 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_channel_state_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut in_6g_pwr_type: i32) -> u32 {
    let mut ch_idx: u32 = 0 as u32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut state: u32 = 0 as u32;
    ch_idx = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(ch_idx) {
        return (((4 as i32)) as u32);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_channel_state_for_pwrmode\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    state = reg_get_chan_state(pdev, ch_idx, in_6g_pwr_type, ((1 as i32)) != 0);
    return state;
}

// source line 4552
unsafe extern "C" fn reg_get_channel_flags_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> u32 {
    let mut chan_enum: u32 = 0 as u32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    chan_enum = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(chan_enum) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"chan freq is not valid %d\0".as_ptr()) as *const u8), freq);
        return (((16384 as u64)) as u32);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"pdev reg obj is NULL\0".as_ptr()) as *const u8));
        return (((16384 as u64)) as u32);
    }
    return ((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((chan_enum) as isize))).chan_flags;
}

// source line 4576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_channel_state_from_secondary_list_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> u32 {
    let mut ch_idx: u32 = 0 as u32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    ch_idx = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(ch_idx) {
        return (((4 as i32)) as u32);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_channel_state_from_secondary_list_for_freq\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return ((*((((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((ch_idx) as isize))).state;
}

// source line 4598
unsafe extern "C" fn reg_get_channel_flags_from_secondary_list_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> u32 {
    let mut chan_enum: u32 = 0 as u32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    chan_enum = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(chan_enum) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan freq %u is not valid\0".as_ptr()) as *const u8), ((b"reg_get_channel_flags_from_secondary_list_for_freq\0".as_ptr()) as *const u8), freq);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16384 as u64)) as u32);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_channel_flags_from_secondary_list_for_freq\0".as_ptr()) as *const u8));
        return (((16384 as u64)) as u32);
    }
    return ((*((((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((chan_enum) as isize))).chan_flags;
}

// source line 4630
unsafe extern "C" fn reg_get_psd_power(mut chan: *mut regulatory_channel, mut is_psd: *mut bool) -> u16 {
    if !(is_psd).is_null() {
        (*(is_psd)) = (*(chan)).psd_flag;
    }
    return (*(chan)).psd_eirp;
}

// source line 4646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_channel_power_attr_from_secondary_list_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut is_psd: *mut bool, mut tx_power: *mut u16, mut psd_eirp: *mut u16, mut flags: *mut u32) -> u32 {
    let mut chan_enum: u32 = 0 as u32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut chan: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    if (((((((!(!(is_psd).is_null()))) && ((!(!(tx_power).is_null()))))) && ((!(!(psd_eirp).is_null()))))) && ((!(!(flags).is_null())))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: all pointers null\0".as_ptr()) as *const u8), ((b"reg_get_channel_power_attr_from_secondary_list_for_freq\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_channel_power_attr_from_secondary_list_for_freq\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    chan_enum = reg_get_chan_enum_for_freq(freq);
    if ((chan_enum) == ((((102 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan freq %u is not valid\0".as_ptr()) as *const u8), ((b"reg_get_channel_power_attr_from_secondary_list_for_freq\0".as_ptr()) as *const u8), freq);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    chan = (((((((&raw mut (*(pdev_priv_obj)).secondary_cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((chan_enum) as isize))) as *mut regulatory_channel);
    if (((((*(chan)).state) == ((0 as u32)))) || ((((*(chan)).state) == ((((4 as i32)) as u32))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid channel state %d\0".as_ptr()) as *const u8), ((b"reg_get_channel_power_attr_from_secondary_list_for_freq\0".as_ptr()) as *const u8), (*(chan)).state);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if !(tx_power).is_null() {
        (*(tx_power)) = (((*(chan)).tx_power) as u16);
    }
    if !(psd_eirp).is_null() {
        (*(psd_eirp)) = reg_get_psd_power(chan, is_psd);
    }
    if !(flags).is_null() {
        (*(flags)) = (*(chan)).chan_flags;
    }
    return (0 as u32);
}

// source line 4692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_decide_6ghz_power_within_bw_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut bw: u32, mut is_psd: *mut bool, mut min_tx_power: *mut u16, mut min_psd_eirp: *mut i16, mut power_type: *mut u32, mut pwr_mode: i32, mut input_punc_bitmap: u16) -> u32 {
    let mut bonded_chan_ptr: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut state: u32 = 0 as u32;
    let mut start_freq: u32 = 0 as u32;
    let mut tx_power: u16 = 0 as u16;
    let mut psd_eirp: u16 = 0 as u16;
    let mut chan_flags: u32 = 0 as u32;
    let mut min_chan_flags: u32 = 0 as u32;
    let mut first_time: bool = false;
    '__lbl_decide_power_type: {
        bonded_chan_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
        min_chan_flags = (0 as u32);
        first_time = ((1 as i32)) != 0;
        if (!(reg_is_6ghz_chan_freq(((freq) as u16)))) {
            return (((4 as i32)) as u32);
        }
        if (!(!(is_psd).is_null())) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: is_psd pointer null\0".as_ptr()) as *const u8), ((b"reg_decide_6ghz_power_within_bw_for_freq\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(!(min_tx_power).is_null())) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: min_tx_power pointer null\0".as_ptr()) as *const u8), ((b"reg_decide_6ghz_power_within_bw_for_freq\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(!(min_psd_eirp).is_null())) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: min_psd_eirp pointer null\0".as_ptr()) as *const u8), ((b"reg_decide_6ghz_power_within_bw_for_freq\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(!(power_type).is_null())) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: power_type pointer null\0".as_ptr()) as *const u8), ((b"reg_decide_6ghz_power_within_bw_for_freq\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        state = reg_get_5g_bonded_channel_for_pwrmode(pdev, ((freq) as u16), bw, (((&raw mut (bonded_chan_ptr))) as *mut *const bonded_channel_freq), pwr_mode, input_punc_bitmap);
        if ((((state) != ((((3 as i32)) as u32)))) && (((state) != ((((2 as i32)) as u32))))) {
            qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid channel state %d\0".as_ptr()) as *const u8), ((b"reg_decide_6ghz_power_within_bw_for_freq\0".as_ptr()) as *const u8), state);
            return (((4 as i32)) as u32);
        }
        if ((bw) <= ((0 as u32))) {
            if ((reg_get_channel_power_attr_from_secondary_list_for_freq(pdev, freq, is_psd, (((&raw mut (tx_power))) as *mut u16), (((&raw mut (psd_eirp))) as *mut u16), (((&raw mut (chan_flags))) as *mut u32))) != ((0 as u32))) {
                return (((4 as i32)) as u32);
            }
            (*(min_psd_eirp)) = ((psd_eirp) as i16);
            (*(min_tx_power)) = tx_power;
            min_chan_flags = chan_flags;
            break '__lbl_decide_power_type;
        }
        start_freq = (((*(bonded_chan_ptr)).start_freq) as u32);
        '__kf_loop_1: while ((start_freq) <= ((((*(bonded_chan_ptr)).end_freq) as u32))) {
            if ((reg_get_channel_power_attr_from_secondary_list_for_freq(pdev, start_freq, is_psd, (((&raw mut (tx_power))) as *mut u16), (((&raw mut (psd_eirp))) as *mut u16), (((&raw mut (chan_flags))) as *mut u32))) != ((0 as u32))) {
                return (((4 as i32)) as u32);
            }
            if first_time {
                (*(min_psd_eirp)) = ((psd_eirp) as i16);
                (*(min_tx_power)) = tx_power;
                min_chan_flags = chan_flags;
                first_time = ((0 as i32)) != 0;
            }
            if ((((((psd_eirp) as i16)) as i32)) < ((((*(min_psd_eirp))) as i32))) {
                (*(min_psd_eirp)) = ((psd_eirp) as i16);
            }
            if ((((tx_power) as i32)) < ((((*(min_tx_power))) as i32))) {
                (*(min_tx_power)) = tx_power;
            }
            { let __old = min_chan_flags; let __nv = (__old | (((((((chan_flags) as u64)) & ((8192 as u64)))) as u32))); min_chan_flags = __nv; __nv };
            { let __old = min_chan_flags; let __nv = (__old | (((((((chan_flags) as u64)) & ((512 as u64)))) as u32))); min_chan_flags = __nv; __nv };
            { let __old = start_freq; let __nv = __old.wrapping_add((((20 as i32)) as u32)); start_freq = __nv; __nv };
        }
    } // label: decide_power_type
    if (((((((min_chan_flags) as u64)) & ((8192 as u64)))) != 0) && ((((((min_chan_flags) as u64)) & ((512 as u64)))) != 0)) {
        (*(power_type)) = (0 as u32);
    } else {
        if (((((min_chan_flags) as u64)) & ((8192 as u64)))) != 0 {
            (*(power_type)) = (((1 as i32)) as u32);
        } else {
            if (((((min_chan_flags) as u64)) & ((512 as u64)))) != 0 {
                (*(power_type)) = (0 as u32);
            } else {
                (*(power_type)) = (((2 as i32)) as u32);
            }
        }
    }
    return (0 as u32);
    0 as u32
}

// source line 4801
unsafe extern "C" fn reg_get_5g_bonded_chan_array_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u16, mut bonded_chan_ptr: *const bonded_channel_freq, mut in_6g_pwr_type: i32, mut input_punc_bitmap: u16) -> u32 {
    let mut chan_cfreq: u16 = 0 as u16;
    let mut chan_state: u32 = (((4 as i32)) as u32);
    let mut temp_chan_state: u32 = 0 as u32;
    let mut i: u8 = (0 as u8);
    if (!(!(bonded_chan_ptr).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"bonded chan ptr is NULL\0".as_ptr()) as *const u8));
        return chan_state;
    }
    chan_cfreq = (*(bonded_chan_ptr)).start_freq;
    '__kf_loop_1: while ((((chan_cfreq) as i32)) <= ((((*(bonded_chan_ptr)).end_freq) as i32))) {
        if (!(reg_is_chan_bit_punctured(input_punc_bitmap, i))) {
            temp_chan_state = reg_get_channel_state_for_pwrmode(pdev, ((chan_cfreq) as u32), in_6g_pwr_type);
            if ((temp_chan_state) < (chan_state)) {
                chan_state = temp_chan_state;
            }
        }
        chan_cfreq = ((((((chan_cfreq) as i32)).wrapping_add((20 as i32)))) as u16);
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    return chan_state;
}

// source line 4838
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_extract_puncture_by_bw(mut ori_bw: u32, mut ori_puncture_bitmap: u16, mut freq: u32, mut cen320_freq: u32, mut new_bw: u32, mut new_puncture_bitmap: *mut u16) -> u32 {
    let mut ori_bonded_chan: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut new_bonded_chan: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut chan_cfreq: u16 = 0 as u16;
    let mut new_bit: u16 = 0 as u16;
    if ((ori_bw) < (new_bw)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: freq %d, ori bw %d can't be smaller than new bw %d\0".as_ptr()) as *const u8), ((b"reg_extract_puncture_by_bw\0".as_ptr()) as *const u8), freq, ori_bw, new_bw);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    if ((ori_bw) == (new_bw)) {
        (*(new_puncture_bitmap)) = ori_puncture_bitmap;
        return (0 as u32);
    }
    ori_bonded_chan = reg_get_bonded_chan_entry(freq, ori_bw, cen320_freq);
    new_bonded_chan = reg_get_bonded_chan_entry(freq, new_bw, (0 as u32));
    if (!(!(ori_bonded_chan).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bonded chan fails, freq %d, ori bw %d, new bw %d\0".as_ptr()) as *const u8), ((b"reg_extract_puncture_by_bw\0".as_ptr()) as *const u8), freq, ori_bw, new_bw);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    new_bit = (0 as u16);
    (*(new_puncture_bitmap)) = (0 as u16);
    chan_cfreq = (*(ori_bonded_chan)).start_freq;
    '__kf_loop_1: while ((((chan_cfreq) as i32)) <= ((((*(ori_bonded_chan)).end_freq) as i32))) {
        if ((((freq) == (((chan_cfreq) as u32)))) || (((((!(new_bonded_chan).is_null()) && (((((chan_cfreq) as i32)) >= ((((*(new_bonded_chan)).start_freq) as i32)))))) && (((((chan_cfreq) as i32)) <= ((((*(new_bonded_chan)).end_freq) as i32))))))) {
            { let __lp = (new_puncture_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((((ori_puncture_bitmap) as i32)) & ((1 as i32)))) << ((((new_bit) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
            { let __old = new_bit; let __nv = (__old).wrapping_add(1); new_bit = __nv; __old };
        }
        { let __old = ori_puncture_bitmap; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u16); ori_puncture_bitmap = __nv; __nv };
        chan_cfreq = ((((((chan_cfreq) as i32)).wrapping_add((20 as i32)))) as u16);
    }
    return (0 as u32);
}

// source line 4899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_create_punc_bitmap(mut ch_params: *mut ch_params, mut is_create_punc_bitmap: bool) {
    (*(ch_params)).is_create_punc_bitmap = is_create_punc_bitmap;
}

// source line 4905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_punc_bitmap_valid(mut bw: u32, mut puncture_bitmap: u16) -> bool {
    let mut i: i32 = 0 as i32;
    let mut num_bws: i32 = 0 as i32;
    let mut bonded_puncture_bitmap: *const u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u16);
    let mut array_size: u16 = (0 as u16);
    let mut is_punc_bitmap_valid: bool = ((0 as i32)) != 0;
    num_bws = (((3 as u64)) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_bws))) { break '__kf_loop_1; }
            if ((bw) == (((*((((&raw const (bw_puncture_bitmap_pair_map))) as *const bw_puncture_bitmap_pair)).wrapping_offset((i) as isize))).chwidth)) {
                bonded_puncture_bitmap = ((*((((&raw const (bw_puncture_bitmap_pair_map))) as *const bw_puncture_bitmap_pair)).wrapping_offset((i) as isize))).puncture_bitmap_arr;
                array_size = ((*((((&raw const (bw_puncture_bitmap_pair_map))) as *const bw_puncture_bitmap_pair)).wrapping_offset((i) as isize))).array_size;
                break '__kf_loop_1;
            }
        }
    }
    if (((((array_size) as i32)) != 0) && (!(bonded_puncture_bitmap).is_null())) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((array_size) as i32)))) { break '__kf_loop_2; }
                if ((((puncture_bitmap) as i32)) == ((((*(bonded_puncture_bitmap).wrapping_offset((i) as isize))) as i32))) {
                    is_punc_bitmap_valid = ((1 as i32)) != 0;
                    break '__kf_loop_2;
                }
            }
        }
    }
    return is_punc_bitmap_valid;
}

// source line 4934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_find_nearest_puncture_pattern(mut bw: u32, mut proposed_bitmap: u16) -> u16 {
    let mut i: i32 = 0 as i32;
    let mut num_bws: i32 = 0 as i32;
    let mut bonded_puncture_bitmap: *const u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u16);
    let mut array_size: u16 = 0 as u16;
    let mut final_bitmap: u16 = 0 as u16;
    if (!((proposed_bitmap) != 0)) {
        return (0 as u16);
    }
    array_size = (0 as u16);
    final_bitmap = (0 as u16);
    num_bws = (((3 as u64)) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_bws))) { break '__kf_loop_1; }
            if ((bw) == (((*((((&raw const (bw_puncture_bitmap_pair_map))) as *const bw_puncture_bitmap_pair)).wrapping_offset((i) as isize))).chwidth)) {
                bonded_puncture_bitmap = ((*((((&raw const (bw_puncture_bitmap_pair_map))) as *const bw_puncture_bitmap_pair)).wrapping_offset((i) as isize))).puncture_bitmap_arr;
                array_size = ((*((((&raw const (bw_puncture_bitmap_pair_map))) as *const bw_puncture_bitmap_pair)).wrapping_offset((i) as isize))).array_size;
                break '__kf_loop_1;
            }
        }
    }
    if (((((array_size) as i32)) != 0) && (!(bonded_puncture_bitmap).is_null())) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((array_size) as i32)))) { break '__kf_loop_2; }
                let mut valid_bitmap: u16 = (*(bonded_puncture_bitmap).wrapping_offset((i) as isize));
                if ((((((proposed_bitmap) as i32)) | (((valid_bitmap) as i32)))) == (((valid_bitmap) as i32))) {
                    final_bitmap = valid_bitmap;
                    break '__kf_loop_2;
                }
            }
        }
    }
    return final_bitmap;
}

// source line 4986
unsafe extern "C" fn reg_update_5g_bonded_channel_state_punc_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut bonded_chan_ptr: *const bonded_channel_freq, mut ch_params: *mut ch_params, mut chan_state: *mut u32, mut in_6g_pwr_mode: i32) {
    let mut chan_cfreq: u32 = 0 as u32;
    let mut temp_chan_state: u32 = 0 as u32;
    let mut puncture_bitmap: u16 = (0 as u16);
    let mut final_bitmap: u16 = 0 as u16;
    let mut i: i32 = (0 as i32);
    let mut update_state: u32 = (((3 as i32)) as u32);
    if (((((((((!(!(pdev).is_null()))) || ((!(!(bonded_chan_ptr).is_null()))))) || ((!(!(ch_params).is_null()))))) || ((!(!(chan_state).is_null()))))) || ((!((*(ch_params)).is_create_punc_bitmap)))) {
        return;
    }
    chan_cfreq = (((*(bonded_chan_ptr)).start_freq) as u32);
    '__kf_loop_1: while ((chan_cfreq) <= ((((*(bonded_chan_ptr)).end_freq) as u32))) {
        temp_chan_state = reg_get_channel_state_for_pwrmode(pdev, chan_cfreq, in_6g_pwr_mode);
        if (!(reg_is_state_allowed(temp_chan_state))) {
            { let __old = puncture_bitmap; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as u16))); puncture_bitmap = __nv; __nv };
        }
        if ((temp_chan_state) == ((((2 as i32)) as u32))) {
            update_state = (((2 as i32)) as u32);
        }
        chan_cfreq = ((chan_cfreq).wrapping_add((((20 as i32)) as u32)));
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    final_bitmap = reg_find_nearest_puncture_pattern((*(ch_params)).ch_width, puncture_bitmap);
    if (((!((puncture_bitmap) != 0))) || ((((final_bitmap) as i32)) != 0)) {
        (*(chan_state)) = update_state;
        (*(ch_params)).reg_punc_bitmap = final_bitmap;
    }
}

// source line 5027
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_apply_puncture(mut pdev: *mut wlan_objmgr_pdev, mut puncture_bitmap: u16, mut freq: u32, mut bw: u32, mut cen320_freq: u32) -> u32 {
    let mut bonded_chan: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut chan_cfreq: u32 = 0 as u32;
    let mut chan_enum: u32 = 0 as u32;
    let mut mas_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut is_puncture: bool = false;
    let mut i: u16 = (0 as u16);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg obj is NULL\0".as_ptr()) as *const u8), ((b"reg_apply_puncture\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    mas_chan_list = (((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel);
    if (!(!(mas_chan_list).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mas chan_list is NULL\0".as_ptr()) as *const u8), ((b"reg_apply_puncture\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    bonded_chan = reg_get_bonded_chan_entry(freq, bw, cen320_freq);
    if (!(!(bonded_chan).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bonded chan fails, freq %d, bw %d, cen320_freq %d\0".as_ptr()) as *const u8), ((b"reg_apply_puncture\0".as_ptr()) as *const u8), freq, bw, cen320_freq);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    chan_cfreq = (((*(bonded_chan)).start_freq) as u32);
    '__kf_loop_1: while ((chan_cfreq) <= ((((*(bonded_chan)).end_freq) as u32))) {
        is_puncture = ((((((1 as u64)) << ((((i) as i32)) as u32))) & (((puncture_bitmap) as u64)))) != 0;
        if is_puncture {
            chan_enum = reg_get_chan_enum_for_freq(chan_cfreq);
            if reg_is_chan_enum_invalid(chan_enum) {
                __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Invalid chan enum %d\0".as_ptr()) as *const u8), chan_enum);
                return (((16 as i32)) as u32);
            }
            ((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).is_static_punctured = (((1 as i32)) as u8);
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        chan_cfreq = ((chan_cfreq).wrapping_add((((20 as i32)) as u32)));
    }
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    return (0 as u32);
}

// source line 5080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_remove_puncture(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut chan_enum: u32 = 0 as u32;
    let mut mas_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg obj is NULL\0".as_ptr()) as *const u8), ((b"reg_remove_puncture\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    mas_chan_list = (((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel);
    if (!(!(mas_chan_list).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mas chan_list is NULL\0".as_ptr()) as *const u8), ((b"reg_remove_puncture\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).is_static_punctured) != 0 {
                ((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).is_static_punctured = (0 as u8);
            }
        }
    }
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    return (0 as u32);
}

// source line 5122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_5g_bonded_channel_state_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut ch_params: *mut ch_params, mut in_6g_pwr_mode: i32) -> u32 {
    let mut bw: u32 = 0 as u32;
    let mut ch_indx: u32 = 0 as u32;
    let mut chan_state: u32 = 0 as u32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut bw_enabled: bool = ((0 as i32)) != 0;
    let mut bonded_chan_ptr: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut min_bw: u16 = 0 as u16;
    let mut max_bw: u16 = 0 as u16;
    let mut in_punc_bitmap: u16 = reg_fetch_punc_bitmap(ch_params);
    if (!(!(ch_params).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ch_params\0".as_ptr()) as *const u8), ((b"reg_get_5g_bonded_channel_state_for_pwrmode\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    bw = (*(ch_params)).ch_width;
    if ((bw) > ((((4 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bw (%d) passed is not good\0".as_ptr()) as *const u8), ((b"reg_get_5g_bonded_channel_state_for_pwrmode\0".as_ptr()) as *const u8), bw);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    chan_state = reg_get_5g_bonded_channel_for_pwrmode(pdev, ((freq) as u16), bw, (((&raw mut (bonded_chan_ptr))) as *mut *const bonded_channel_freq), in_6g_pwr_mode, in_punc_bitmap);
    reg_update_5g_bonded_channel_state_punc_for_pwrmode(pdev, bonded_chan_ptr, ch_params, (((&raw mut (chan_state))) as *mut u32), in_6g_pwr_mode);
    if ((((chan_state) == ((((4 as i32)) as u32)))) || (((chan_state) == ((0 as u32))))) {
        return chan_state;
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_5g_bonded_channel_state_for_pwrmode\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ch_indx = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(ch_indx) {
        return (((4 as i32)) as u32);
    }
    if (reg_get_min_max_bw_reg_chan_list(pdev, ch_indx, in_6g_pwr_mode, (((&raw mut (min_bw))) as *mut u16), (((&raw mut (max_bw))) as *mut u16))) != 0 {
        return (((4 as i32)) as u32);
    }
    if ((bw) == ((((5 as i32)) as u32))) {
        bw_enabled = ((1 as i32)) != 0;
    } else {
        if ((bw) == ((((6 as i32)) as u32))) {
            bw_enabled = ((((((min_bw) as i32)) <= ((10 as i32)))) && (((((max_bw) as i32)) >= ((10 as i32)))));
        } else {
            if ((bw) == ((0 as u32))) {
                bw_enabled = ((((((min_bw) as i32)) <= ((20 as i32)))) && (((((max_bw) as i32)) >= ((20 as i32)))));
            } else {
                if ((bw) == ((((1 as i32)) as u32))) {
                    bw_enabled = ((((((min_bw) as i32)) <= ((40 as i32)))) && (((((max_bw) as i32)) >= ((40 as i32)))));
                } else {
                    if ((bw) == ((((2 as i32)) as u32))) {
                        bw_enabled = ((((((min_bw) as i32)) <= ((80 as i32)))) && (((((max_bw) as i32)) >= ((80 as i32)))));
                    } else {
                        if ((bw) == ((((3 as i32)) as u32))) {
                            bw_enabled = ((((((min_bw) as i32)) <= ((160 as i32)))) && (((((max_bw) as i32)) >= ((160 as i32)))));
                        } else {
                            if ((bw) == ((((4 as i32)) as u32))) {
                                bw_enabled = ((((((min_bw) as i32)) <= ((80 as i32)))) && (((((max_bw) as i32)) >= ((80 as i32)))));
                            }
                        }
                    }
                }
            }
        }
    }
    if bw_enabled {
        return chan_state;
    }
    return (0 as u32);
}

// source line 5204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_2g_bonded_channel_state_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut oper_ch_freq: u32, mut sec_ch_freq: u32, mut bw: u32) -> u32 {
    let mut chan_idx: u32 = 0 as u32;
    let mut chan_state: u32 = 0 as u32;
    let mut reg_channels: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut bw_enabled: bool = ((0 as i32)) != 0;
    let mut chan_state2: u32 = (((4 as i32)) as u32);
    if ((bw) > ((((1 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    if ((bw) == ((((1 as i32)) as u32))) {
        if ((((((sec_ch_freq).wrapping_add((((20 as i32)) as u32)))) != (oper_ch_freq))) && (((((oper_ch_freq).wrapping_add((((20 as i32)) as u32)))) != (sec_ch_freq)))) {
            return (((4 as i32)) as u32);
        }
        chan_state2 = reg_get_channel_state_for_pwrmode(pdev, sec_ch_freq, (0 as i32));
        if ((chan_state2) == ((((4 as i32)) as u32))) {
            return chan_state2;
        }
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_2g_bonded_channel_state_for_freq\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    reg_channels = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    chan_state = reg_get_channel_state_for_pwrmode(pdev, oper_ch_freq, (0 as i32));
    if ((chan_state2) < (chan_state)) {
        chan_state = chan_state2;
    }
    if ((((chan_state) == ((((4 as i32)) as u32)))) || (((chan_state) == ((0 as u32))))) {
        return chan_state;
    }
    chan_idx = reg_get_chan_enum_for_freq(oper_ch_freq);
    if reg_is_chan_enum_invalid(chan_idx) {
        return (((4 as i32)) as u32);
    }
    if ((bw) == ((((5 as i32)) as u32))) {
        bw_enabled = ((1 as i32)) != 0;
    } else {
        if ((bw) == ((((6 as i32)) as u32))) {
            bw_enabled = ((((((((*(reg_channels).wrapping_offset((chan_idx) as isize))).min_bw) as i32)) <= ((10 as i32)))) && (((((((*(reg_channels).wrapping_offset((chan_idx) as isize))).max_bw) as i32)) >= ((10 as i32)))));
        } else {
            if ((bw) == ((0 as u32))) {
                bw_enabled = ((((((((*(reg_channels).wrapping_offset((chan_idx) as isize))).min_bw) as i32)) <= ((20 as i32)))) && (((((((*(reg_channels).wrapping_offset((chan_idx) as isize))).max_bw) as i32)) >= ((20 as i32)))));
            } else {
                if ((bw) == ((((1 as i32)) as u32))) {
                    bw_enabled = ((((((((*(reg_channels).wrapping_offset((chan_idx) as isize))).min_bw) as i32)) <= ((40 as i32)))) && (((((((*(reg_channels).wrapping_offset((chan_idx) as isize))).max_bw) as i32)) >= ((40 as i32)))));
                }
            }
        }
    }
    if bw_enabled {
        return chan_state;
    } else {
        return (0 as u32);
    }
    return (((3 as i32)) as u32);
}

// source line 5287
unsafe extern "C" fn reg_get_20mhz_channel_state_based_on_nol(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut treat_nol_chan_as_disabled: bool, mut in_6g_pwr_type: i32) -> u32 {
    if treat_nol_chan_as_disabled {
        return reg_get_channel_state_for_pwrmode(pdev, freq, in_6g_pwr_type);
    }
    return reg_get_nol_channel_state(pdev, freq, in_6g_pwr_type);
}

// source line 5317
unsafe extern "C" fn reg_get_320_bonded_chan_array(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut band_center_320: u32, mut bonded_chan_ar: *mut bonded_channel_freq, mut array_size: u16, mut bonded_chan_ptr: *mut *const bonded_channel_freq) -> u8 {
    let mut i: i32 = 0 as i32;
    let mut num_bonded_pairs: u8 = (0 as u8);
    if (!((band_center_320) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < (((array_size) as i32)))) && (((((num_bonded_pairs) as i32)) < ((2 as i32)))))) { break '__kf_loop_1; }
                if ((((freq) >= (((((*(bonded_chan_ar).wrapping_offset((i) as isize))).start_freq) as u32)))) && (((freq) <= (((((*(bonded_chan_ar).wrapping_offset((i) as isize))).end_freq) as u32))))) {
                    (*(bonded_chan_ptr).wrapping_offset((num_bonded_pairs) as isize)) = ((((bonded_chan_ar).wrapping_offset((i) as isize))) as *const bonded_channel_freq);
                    { let __old = num_bonded_pairs; let __nv = (__old).wrapping_add(1); num_bonded_pairs = __nv; __old };
                }
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((array_size) as i32)))) { break '__kf_loop_2; }
                let mut bandstart: u32 = ((((*(bonded_chan_ar).wrapping_offset((i) as isize))).start_freq) as u32);
                if ((band_center_320) == (reg_get_band_cen_from_bandstart((((320 as i32)) as u16), bandstart))) {
                    (*(bonded_chan_ptr).wrapping_offset((num_bonded_pairs) as isize)) = ((((bonded_chan_ar).wrapping_offset((i) as isize))) as *const bonded_channel_freq);
                    { let __old = num_bonded_pairs; let __nv = (__old).wrapping_add(1); num_bonded_pairs = __nv; __old };
                    break '__kf_loop_2;
                }
            }
        }
    }
    return num_bonded_pairs;
}

// source line 5365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_bonded_chan_arr_for_320(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut band_center_320: u32, mut bonded_chan_ptr: *mut *const bonded_channel_freq) -> u8 {
    let mut array_size: u16 = (((7 as u64)) as u16);
    return reg_get_320_bonded_chan_array(pdev, freq, band_center_320, (((((&raw const (bonded_chan_320mhz_list_freq))) as *const bonded_channel_freq)) as *mut bonded_channel_freq), array_size, bonded_chan_ptr);
}

// source line 5380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_endchan_cen_from_bandstart(mut band_start: u32, mut bw: u16) -> u32 {
    let mut left_edge_freq: u16 = ((((band_start).wrapping_sub((((10 as i32)) as u32)))) as u16);
    return ((((((((left_edge_freq) as i32)).wrapping_add(((bw) as i32)))).wrapping_sub((10 as i32)))) as u32);
}

// source line 5390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_chan_state_for_320(mut pdev: *mut wlan_objmgr_pdev, mut freq: u16, mut band_center_320: u32, mut ch_width: u32, mut bonded_chan_ptr_ptr: *mut *const bonded_channel_freq, mut in_6g_pwr_type: i32, mut treat_nol_chan_as_disabled: bool, mut input_punc_bitmap: u16) -> u32 {
    let mut num_bonded_pairs: u8 = 0 as u8;
    let mut array_size: u16 = (((7 as u64)) as u16);
    let mut bonded_ch_ptr: [*const bonded_channel_freq; 2] = { let mut __init: [*const bonded_channel_freq; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
__init };
    let mut punct_pattern: u16 = 0 as u16;
    num_bonded_pairs = reg_get_320_bonded_chan_array(pdev, ((freq) as u32), band_center_320, (((((&raw const (bonded_chan_320mhz_list_freq))) as *const bonded_channel_freq)) as *mut bonded_channel_freq), array_size, (((&raw mut (bonded_ch_ptr))) as *mut *const bonded_channel_freq));
    if (!((num_bonded_pairs) != 0)) {
        qdf_trace_msg((((81 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: No 320MHz bonded pair for freq %d\0".as_ptr()) as *const u8), ((b"reg_get_chan_state_for_320\0".as_ptr()) as *const u8), ((freq) as i32));
        return (((4 as i32)) as u32);
    }
    (*(bonded_chan_ptr_ptr)) = (*((((&raw mut (bonded_ch_ptr))) as *mut *const bonded_channel_freq)).wrapping_offset(((0 as i32)) as isize));
    return reg_get_320_bonded_channel_state_for_pwrmode(pdev, ((freq) as u32), (*((((&raw mut (bonded_ch_ptr))) as *mut *const bonded_channel_freq)).wrapping_offset(((0 as i32)) as isize)), ch_width, (((&raw mut (punct_pattern))) as *mut u16), in_6g_pwr_type, treat_nol_chan_as_disabled, input_punc_bitmap);
}

// source line 5432
unsafe extern "C" fn reg_verify_punc_for_320_and_set_channel_state(mut punc_bitmap: u16, mut chan_state: *mut u32, mut update_state: u32) {
    if reg_is_punc_bitmap_valid((((7 as i32)) as u32), punc_bitmap) {
        (*(chan_state)) = update_state;
    }
}

// source line 5450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_320_bonded_channel_state_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut bonded_chan_ptr: *const bonded_channel_freq, mut bw: u32, mut out_punc_bitmap: *mut u16, mut in_6g_pwr_type: i32, mut treat_nol_chan_as_disabled: bool, mut input_punc_bitmap: u16) -> u32 {
    let mut chan_state: u32 = (((4 as i32)) as u32);
    let mut temp_chan_state: u32 = 0 as u32;
    let mut prim_chan_state: u32 = 0 as u32;
    let mut startchan_cfreq: u16 = 0 as u16;
    let mut endchan_cfreq: u16 = 0 as u16;
    let mut max_cont_bw: u16 = 0 as u16;
    let mut i: u16 = 0 as u16;
    let mut update_state: u32 = (((3 as i32)) as u32);
    (*(out_punc_bitmap)) = (((65535 as i32)) as u16);
    if (!(!(bonded_chan_ptr).is_null())) {
        return chan_state;
    }
    startchan_cfreq = (*(bonded_chan_ptr)).start_freq;
    endchan_cfreq = ((reg_get_endchan_cen_from_bandstart(((startchan_cfreq) as u32), (((320 as i32)) as u16))) as u16);
    max_cont_bw = (0 as u16);
    i = (0 as u16);
    '__kf_loop_1: while ((((startchan_cfreq) as i32)) <= (((endchan_cfreq) as i32))) {
        if (!(reg_is_chan_bit_punctured(input_punc_bitmap, ((i) as u8)))) {
            temp_chan_state = reg_get_20mhz_channel_state_based_on_nol(pdev, ((startchan_cfreq) as u32), treat_nol_chan_as_disabled, in_6g_pwr_type);
            if reg_is_state_allowed(temp_chan_state) {
                { let __old = max_cont_bw; let __nv = __old.wrapping_add((((20 as i32)) as u16)); max_cont_bw = __nv; __nv };
                { let __lp = (out_punc_bitmap) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((((i) as i32)) as u32))))) as u16))); *__lp = __nv; __nv };
                if ((temp_chan_state) == ((((2 as i32)) as u32))) {
                    update_state = (((2 as i32)) as u32);
                }
            }
            if ((temp_chan_state) < (chan_state)) {
                chan_state = temp_chan_state;
            }
        }
        startchan_cfreq = ((((((startchan_cfreq) as i32)).wrapping_add((20 as i32)))) as u16);
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    reg_verify_punc_for_320_and_set_channel_state((*(out_punc_bitmap)), (((&raw mut (chan_state))) as *mut u32), update_state);
    prim_chan_state = reg_get_20mhz_channel_state_based_on_nol(pdev, freq, treat_nol_chan_as_disabled, in_6g_pwr_type);
    if (((((((reg_is_state_allowed(chan_state)) as i32)) != 0) && (((((max_cont_bw) as i32)) < ((160 as i32)))))) || ((!(reg_is_state_allowed(prim_chan_state))))) {
        return (((4 as i32)) as u32);
    }
    return chan_state;
}

// source line 5530
#[inline(always)]
unsafe extern "C" fn reg_is_pri_within_240mhz_chan(mut freq: u32) -> bool {
    return ((((freq) >= ((((5660 as i32)) as u32)))) && (((freq) <= ((((5720 as i32)) as u32)))));
}

// source line 5546
unsafe extern "C" fn reg_fill_chan320mhz_seg0_center(mut pdev: *mut wlan_objmgr_pdev, mut ch_param: *mut ch_params, mut freq: u32) {
    let mut t_bonded_ch_ptr: *const bonded_channel_freq = reg_get_bonded_chan_entry(freq, (((3 as i32)) as u32), (0 as u32));
    if !(t_bonded_ch_ptr).is_null() {
        (*(ch_param)).mhz_freq_seg0 = (({ let __a: i32 = (((((*(t_bonded_ch_ptr)).start_freq) as i32)).wrapping_add((((*(t_bonded_ch_ptr)).end_freq) as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        (*(ch_param)).center_freq_seg0 = reg_freq_to_chan(pdev, (*(ch_param)).mhz_freq_seg0);
    } else {
        if reg_is_pri_within_240mhz_chan(freq) {
            (*(ch_param)).mhz_freq_seg0 = (((5730 as i32)) as u32);
            (*(ch_param)).center_freq_seg0 = (((146 as i32)) as u8);
        } else {
            (*(ch_param)).ch_width = (((8 as i32)) as u32);
            __qdf_trace_noop((((81 as i32)) as u32), ((b"Cannot find 160 MHz centers for freq %d\0".as_ptr()) as *const u8), freq);
        }
    }
}

// source line 5607
unsafe extern "C" fn reg_fill_channel_list_for_320_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut in_ch_width: *mut u32, mut band_center_320: u32, mut chan_list: *mut reg_channel_list, mut update_bw: *mut bool, mut in_6g_pwr_mode: i32, mut treat_nol_chan_as_disabled: bool) {
    let mut num_bonded_pairs: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut num_ch_params: u8 = 0 as u8;
    let mut chan_state: u32 = 0 as u32;
    let mut array_size: u16 = (((7 as u64)) as u16);
    let mut out_punc_bitmap: u16 = 0 as u16;
    let mut max_reg_bw: u16 = 0 as u16;
    let mut chan_enum: u32 = 0 as u32;
    let mut bonded_ch_ptr: [*const bonded_channel_freq; 2] = { let mut __init: [*const bonded_channel_freq; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
__init };
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    (*(update_bw)) = ((0 as i32)) != 0;
    chan_enum = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(chan_enum) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan freq is not valid\0".as_ptr()) as *const u8), ((b"reg_fill_channel_list_for_320_for_pwrmode\0".as_ptr()) as *const u8));
        return;
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_fill_channel_list_for_320_for_pwrmode\0".as_ptr()) as *const u8));
        return;
    }
    if (reg_get_min_max_bw_reg_chan_list(pdev, chan_enum, in_6g_pwr_mode, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16), (((&raw mut (max_reg_bw))) as *mut u16))) != 0 {
        return;
    }
    if ((((max_reg_bw) as i32)) <= ((160 as i32))) {
        (*(in_ch_width)) = get_next_lower_bandwidth((*(in_ch_width)));
        (*(update_bw)) = ((1 as i32)) != 0;
        return;
    }
    num_bonded_pairs = reg_get_320_bonded_chan_array(pdev, freq, band_center_320, (((((&raw const (bonded_chan_320mhz_list_freq))) as *const bonded_channel_freq)) as *mut bonded_channel_freq), array_size, (((&raw mut (bonded_ch_ptr))) as *mut *const bonded_channel_freq));
    if (!((num_bonded_pairs) != 0)) {
        if (band_center_320) != 0 {
            __qdf_trace_noop((((81 as i32)) as u32), ((b"No bonded pair for the given band_center\n\0".as_ptr()) as *const u8));
            (*(chan_list)).num_ch_params = (0 as u8);
        } else {
            (*(in_ch_width)) = get_next_lower_bandwidth((*(in_ch_width)));
            (*(update_bw)) = ((1 as i32)) != 0;
        }
        return;
    }
    {
        { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); num_ch_params = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_bonded_pairs) as i32)))) { break '__kf_loop_1; }
            let mut in_punc_bitmap: u16 = ((*((((&raw mut (*(chan_list)).chan_param)) as *mut ch_params)).wrapping_offset((i) as isize))).input_punc_bitmap;
            chan_state = reg_get_320_bonded_channel_state_for_pwrmode(pdev, freq, (*((((&raw mut (bonded_ch_ptr))) as *mut *const bonded_channel_freq)).wrapping_offset((i) as isize)), (*(in_ch_width)), (((&raw mut (out_punc_bitmap))) as *mut u16), in_6g_pwr_mode, treat_nol_chan_as_disabled, in_punc_bitmap);
            if reg_is_state_allowed(chan_state) {
                let mut t_chan_param: *mut ch_params = (((((((&raw mut (*(chan_list)).chan_param)) as *mut ch_params)).wrapping_offset((num_ch_params) as isize))) as *mut ch_params);
                let mut start_freq: u32 = (((*((*((((&raw mut (bonded_ch_ptr))) as *mut *const bonded_channel_freq)).wrapping_offset((i) as isize)))).start_freq) as u32);
                (*(t_chan_param)).mhz_freq_seg1 = reg_get_band_cen_from_bandstart((((320 as i32)) as u16), start_freq);
                (*(t_chan_param)).center_freq_seg1 = reg_freq_to_chan(pdev, (*(t_chan_param)).mhz_freq_seg1);
                (*(t_chan_param)).ch_width = (*(in_ch_width));
                (*(t_chan_param)).reg_punc_bitmap = out_punc_bitmap;
                reg_fill_chan320mhz_seg0_center(pdev, t_chan_param, freq);
                { let __old = num_ch_params; let __nv = (__old).wrapping_add(1); num_ch_params = __nv; __old };
                (*(chan_list)).num_ch_params = num_ch_params;
            }
        }
    }
    if (!(((*(chan_list)).num_ch_params) != 0)) {
        (*(in_ch_width)) = get_next_lower_bandwidth((*(in_ch_width)));
        (*(update_bw)) = ((1 as i32)) != 0;
    }
}

// source line 5736
unsafe extern "C" fn reg_fill_pre320mhz_channel_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut reg_channel_list, mut ch_width: u32, mut freq: u32, mut sec_ch_2g_freq: u32, mut in_6g_pwr_mode: i32, mut treat_nol_chan_as_disabled: bool) {
    (*(chan_list)).num_ch_params = (((1 as i32)) as u8);
    ((*((((&raw mut (*(chan_list)).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize))).ch_width = ch_width;
    ((*((((&raw mut (*(chan_list)).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize))).reg_punc_bitmap = (0 as u16);
    reg_set_channel_params_for_pwrmode(pdev, freq, sec_ch_2g_freq, (((((((&raw mut (*(chan_list)).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize))) as *mut ch_params), in_6g_pwr_mode, treat_nol_chan_as_disabled);
}

// source line 5755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_fill_channel_list_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut sec_ch_2g_freq: u32, mut in_ch_width: u32, mut band_center_320: u32, mut chan_list: *mut reg_channel_list, mut in_6g_pwr_mode: i32, mut treat_nol_chan_as_disabled: bool) {
    let mut update_bw: bool = false;
    if (!(!(chan_list).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel params is NULL\0".as_ptr()) as *const u8), ((b"reg_fill_channel_list_for_pwrmode\0".as_ptr()) as *const u8));
        return;
    }
    if ((in_ch_width) >= ((((9 as i32)) as u32))) {
        in_ch_width = (((7 as i32)) as u32);
    }
    if ((in_ch_width) == ((((7 as i32)) as u32))) {
        update_bw = ((0 as i32)) != 0;
        reg_fill_channel_list_for_320_for_pwrmode(pdev, freq, (((&raw mut (in_ch_width))) as *mut u32), band_center_320, chan_list, (((&raw mut (update_bw))) as *mut bool), in_6g_pwr_mode, treat_nol_chan_as_disabled);
        if (!(update_bw)) {
            return;
        }
    }
    reg_fill_pre320mhz_channel_for_pwrmode(pdev, chan_list, in_ch_width, freq, sec_ch_2g_freq, in_6g_pwr_mode, treat_nol_chan_as_disabled);
}

// source line 5798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_5g_bonded_channel_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u16, mut ch_width: u32, mut bonded_chan_ptr_ptr: *mut *const bonded_channel_freq, mut in_6g_pwr_mode: i32, mut input_punc_bitmap: u16) -> u32 {
    if ((ch_width) == ((0 as u32))) {
        return reg_get_channel_state_for_pwrmode(pdev, ((freq) as u32), in_6g_pwr_mode);
    }
    if reg_is_ch_width_320(ch_width) {
        return reg_get_chan_state_for_320(pdev, freq, (0 as u32), ch_width, bonded_chan_ptr_ptr, in_6g_pwr_mode, ((1 as i32)) != 0, input_punc_bitmap);
    }
    (*(bonded_chan_ptr_ptr)) = reg_get_bonded_chan_entry(((freq) as u32), ch_width, (0 as u32));
    if (!(!((*(bonded_chan_ptr_ptr))).is_null())) {
        __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"bonded_chan_ptr_ptr is NULL\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return reg_get_5g_bonded_chan_array_for_pwrmode(pdev, freq, (*(bonded_chan_ptr_ptr)), in_6g_pwr_mode, input_punc_bitmap);
}

// source line 5845
unsafe extern "C" fn reg_set_5g_channel_params_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u16, mut ch_params: *mut ch_params, mut in_6g_pwr_type: i32, mut treat_nol_chan_as_disabled: bool) {
    let mut chan_state: u32 = 0 as u32;
    let mut chan_state2: u32 = 0 as u32;
    let mut bonded_chan_ptr: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut chan_enum: u32 = 0 as u32;
    let mut sec_5g_chan_enum: u32 = 0 as u32;
    let mut bw_80: u16 = 0 as u16;
    let mut max_bw: u16 = 0 as u16;
    let mut sec_5g_freq_max_bw: u16 = 0 as u16;
    let mut in_punc_bitmap: u16 = 0 as u16;
    let mut temp_ch_params: ch_params = core::mem::zeroed::<ch_params>();
    let mut bonded_chan_ptr2: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                chan_state = (((3 as i32)) as u32);
                chan_state2 = (((3 as i32)) as u32);
                bonded_chan_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
                bw_80 = (0 as u16);
                sec_5g_freq_max_bw = (0 as u16);
                in_punc_bitmap = reg_fetch_punc_bitmap(ch_params);
                if (!(!(ch_params).is_null())) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ch_params is NULL\0".as_ptr()) as *const u8), ((b"reg_set_5g_channel_params_for_pwrmode\0".as_ptr()) as *const u8));
                    return;
                }
                chan_enum = reg_get_chan_enum_for_freq(((freq) as u32));
                if reg_is_chan_enum_invalid(chan_enum) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan freq is not valid\0".as_ptr()) as *const u8), ((b"reg_set_5g_channel_params_for_pwrmode\0".as_ptr()) as *const u8));
                    return;
                }
                pdev_priv_obj = reg_get_pdev_obj(pdev);
                if (!(!(pdev_priv_obj).is_null())) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_set_5g_channel_params_for_pwrmode\0".as_ptr()) as *const u8));
                    return;
                }
                if (((*(ch_params)).ch_width) >= ((((9 as i32)) as u32))) {
                    if (((*(ch_params)).mhz_freq_seg1) != ((0 as u32))) {
                        (*(ch_params)).ch_width = (((4 as i32)) as u32);
                    } else {
                        (*(ch_params)).ch_width = (((3 as i32)) as u32);
                    }
                }
                if (reg_get_min_max_bw_reg_chan_list(pdev, chan_enum, in_6g_pwr_type, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16), (((&raw mut (max_bw))) as *mut u16))) != 0 {
                    return;
                }
                bw_80 = reg_get_bw_value((((2 as i32)) as u32));
                if (((*(ch_params)).ch_width) == ((((4 as i32)) as u32))) {
                    sec_5g_chan_enum = reg_get_chan_enum_for_freq((((*(ch_params)).mhz_freq_seg1).wrapping_sub((((10 as i32)) as u32))));
                    if reg_is_chan_enum_invalid(sec_5g_chan_enum) {
                        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: secondary channel freq is not valid\0".as_ptr()) as *const u8), ((b"reg_set_5g_channel_params_for_pwrmode\0".as_ptr()) as *const u8));
                        return;
                    }
                    if (reg_get_min_max_bw_reg_chan_list(pdev, sec_5g_chan_enum, in_6g_pwr_type, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16), (((&raw mut (sec_5g_freq_max_bw))) as *mut u16))) != 0 {
                        return;
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!((((*(ch_params)).ch_width) != ((((8 as i32)) as u32))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (((*(ch_params)).ch_width) == ((((4 as i32)) as u32))) {
                    if ((((((max_bw) as i32)) < (((bw_80) as i32)))) || (((((sec_5g_freq_max_bw) as i32)) < (((bw_80) as i32))))) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                } else {
                    if ((((max_bw) as i32)) < (((reg_get_bw_value((*(ch_params)).ch_width)) as i32))) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                bonded_chan_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
                chan_state = reg_get_5g_bonded_channel_for_pwrmode(pdev, freq, (*(ch_params)).ch_width, (((&raw mut (bonded_chan_ptr))) as *mut *const bonded_channel_freq), in_6g_pwr_type, in_punc_bitmap);
                chan_state = reg_get_ch_state_based_on_nol_flag(pdev, ((freq) as u32), ch_params, in_6g_pwr_type, treat_nol_chan_as_disabled);
                if (((*(ch_params)).ch_width) == ((((4 as i32)) as u32))) {
                    temp_ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
                    (temp_ch_params).ch_width = (((2 as i32)) as u32);
                    reg_set_create_punc_bitmap((((&raw mut (temp_ch_params))) as *mut ch_params), ((0 as i32)) != 0);
                    chan_state2 = reg_get_ch_state_based_on_nol_flag(pdev, (((*(ch_params)).mhz_freq_seg1).wrapping_sub((((10 as i32)) as u32))), (((&raw mut (temp_ch_params))) as *mut ch_params), in_6g_pwr_type, treat_nol_chan_as_disabled);
                    chan_state = reg_combine_channel_states(chan_state, chan_state2);
                }
                if ((((chan_state) != ((((3 as i32)) as u32)))) && (((chan_state) != ((((2 as i32)) as u32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((*(ch_params)).ch_width) <= ((0 as u32))) {
                    (*(ch_params)).sec_ch_offset = (0 as u8);
                    (*(ch_params)).mhz_freq_seg0 = ((freq) as u32);
                    (*(ch_params)).center_freq_seg0 = reg_freq_to_chan(pdev, (*(ch_params)).mhz_freq_seg0);
                    __kforge_lbl = 3; continue '__kforge_sm;
                } else {
                    if (((*(ch_params)).ch_width) >= ((((1 as i32)) as u32))) {
                        bonded_chan_ptr2 = reg_get_bonded_chan_entry(((freq) as u32), (((1 as i32)) as u32), (0 as u32));
                        if (((!(!(bonded_chan_ptr).is_null()))) || ((!(!(bonded_chan_ptr2).is_null())))) {
                            __kforge_lbl = 2; continue '__kforge_sm;
                        }
                        if ((((freq) as i32)) == ((((*(bonded_chan_ptr2)).start_freq) as i32))) {
                            (*(ch_params)).sec_ch_offset = (((1 as i32)) as u8);
                        } else {
                            (*(ch_params)).sec_ch_offset = (((3 as i32)) as u8);
                        }
                        (*(ch_params)).mhz_freq_seg0 = (({ let __a: i32 = (((((*(bonded_chan_ptr)).start_freq) as i32)).wrapping_add((((*(bonded_chan_ptr)).end_freq) as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                        (*(ch_params)).center_freq_seg0 = reg_freq_to_chan(pdev, (*(ch_params)).mhz_freq_seg0);
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: update_bw
            2 => {
                (*(ch_params)).ch_width = get_next_lower_bandwidth((*(ch_params)).ch_width);
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                if (((*(ch_params)).ch_width) == ((((3 as i32)) as u32))) {
                    (*(ch_params)).mhz_freq_seg1 = (*(ch_params)).mhz_freq_seg0;
                    (*(ch_params)).center_freq_seg1 = reg_freq_to_chan(pdev, (*(ch_params)).mhz_freq_seg1);
                    chan_state = reg_get_5g_bonded_channel_for_pwrmode(pdev, freq, (((2 as i32)) as u32), (((&raw mut (bonded_chan_ptr))) as *mut *const bonded_channel_freq), in_6g_pwr_type, in_punc_bitmap);
                    if !(bonded_chan_ptr).is_null() {
                        (*(ch_params)).mhz_freq_seg0 = (({ let __a: i32 = (((((*(bonded_chan_ptr)).start_freq) as i32)).wrapping_add((((*(bonded_chan_ptr)).end_freq) as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                        (*(ch_params)).center_freq_seg0 = reg_freq_to_chan(pdev, (*(ch_params)).mhz_freq_seg0);
                    }
                }
                if (!((((((*(ch_params)).ch_width) == ((((3 as i32)) as u32)))) || ((((*(ch_params)).ch_width) == ((((4 as i32)) as u32))))))) {
                    (*(ch_params)).mhz_freq_seg1 = (0 as u32);
                    (*(ch_params)).center_freq_seg1 = (0 as u8);
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 6016
unsafe extern "C" fn reg_get_sec_ch_2g_freq(mut pdev: *mut wlan_objmgr_pdev, mut primary_freq: u32) -> u32 {
    let mut sec_ch_2g_freq: u32 = (0 as u32);
    if ((((primary_freq) >= ((((2412 as i32)) as u32)))) && (((primary_freq) <= ((((2432 as i32)) as u32))))) {
        sec_ch_2g_freq = ((primary_freq).wrapping_add((((20 as i32)) as u32)));
    } else {
        if ((((primary_freq) >= ((((2437 as i32)) as u32)))) && (((primary_freq) <= ((((2472 as i32)) as u32))))) {
            sec_ch_2g_freq = ((primary_freq).wrapping_sub((((20 as i32)) as u32)));
        }
    }
    return sec_ch_2g_freq;
}

// source line 6057
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_2g_channel_params_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut oper_freq: u16, mut ch_params: *mut ch_params, mut sec_ch_2g_freq: u16) {
    let mut chan_state: u32 = 0 as u32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut chan_enum: u32 = 0 as u32;
    let mut max_bw: u16 = 0 as u16;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                chan_state = (((3 as i32)) as u32);
                chan_enum = reg_get_chan_enum_for_freq(((oper_freq) as u32));
                if reg_is_chan_enum_invalid(chan_enum) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan freq is not valid\0".as_ptr()) as *const u8), ((b"reg_set_2g_channel_params_for_freq\0".as_ptr()) as *const u8));
                    return;
                }
                pdev_priv_obj = reg_get_pdev_obj(pdev);
                if (!(!(pdev_priv_obj).is_null())) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_set_2g_channel_params_for_freq\0".as_ptr()) as *const u8));
                    return;
                }
                if (((*(ch_params)).ch_width) >= ((((9 as i32)) as u32))) {
                    (*(ch_params)).ch_width = (((1 as i32)) as u32);
                }
                if ((((((reg_get_bw_value((*(ch_params)).ch_width)) as i32)) > ((20 as i32)))) && ((!((sec_ch_2g_freq) != 0)))) {
                    sec_ch_2g_freq = ((reg_get_sec_ch_2g_freq(pdev, ((oper_freq) as u32))) as u16);
                }
                max_bw = ((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((chan_enum) as isize))).max_bw;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!((((*(ch_params)).ch_width) != ((((8 as i32)) as u32))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((((max_bw) as i32)) < (((reg_get_bw_value((*(ch_params)).ch_width)) as i32))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                chan_state = reg_get_2g_bonded_channel_state_for_freq(pdev, ((oper_freq) as u32), ((sec_ch_2g_freq) as u32), (*(ch_params)).ch_width);
                if ((((chan_state) == ((((3 as i32)) as u32)))) || (((chan_state) == ((((2 as i32)) as u32))))) {
                    if (((*(ch_params)).ch_width) == ((((1 as i32)) as u32))) {
                        if ((((oper_freq) as i32)) < (((sec_ch_2g_freq) as i32))) {
                            (*(ch_params)).sec_ch_offset = (((1 as i32)) as u8);
                        } else {
                            (*(ch_params)).sec_ch_offset = (((3 as i32)) as u8);
                        }
                        (*(ch_params)).mhz_freq_seg0 = (({ let __a: i32 = ((((oper_freq) as i32)).wrapping_add(((sec_ch_2g_freq) as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                        if (((*(ch_params)).mhz_freq_seg0) == ((((2484 as i32)) as u32))) {
                            (*(ch_params)).center_freq_seg0 = (((14 as i32)) as u8);
                        } else {
                            (*(ch_params)).center_freq_seg0 = (({ let __a: u32 = (((*(ch_params)).mhz_freq_seg0).wrapping_sub((((2407 as i32)) as u32))); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
                        }
                    } else {
                        (*(ch_params)).sec_ch_offset = (0 as u8);
                        (*(ch_params)).mhz_freq_seg0 = ((oper_freq) as u32);
                        if (((*(ch_params)).mhz_freq_seg0) == ((((2484 as i32)) as u32))) {
                            (*(ch_params)).center_freq_seg0 = (((14 as i32)) as u8);
                        } else {
                            (*(ch_params)).center_freq_seg0 = (({ let __a: u32 = (((*(ch_params)).mhz_freq_seg0).wrapping_sub((((2407 as i32)) as u32))); let __b: u32 = (((5 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
                        }
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: update_bw
            2 => {
                (*(ch_params)).ch_width = get_next_lower_bandwidth((*(ch_params)).ch_width);
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                (*(ch_params)).mhz_freq_seg1 = (0 as u32);
                (*(ch_params)).center_freq_seg1 = (0 as u8);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 6137
unsafe extern "C" fn reg_copy_ch_params(mut ch_params: *mut ch_params, mut chan_list: reg_channel_list) {
    (*(ch_params)).center_freq_seg0 = ((*((((&raw mut (chan_list).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize))).center_freq_seg0;
    (*(ch_params)).center_freq_seg1 = ((*((((&raw mut (chan_list).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize))).center_freq_seg1;
    (*(ch_params)).mhz_freq_seg0 = ((*((((&raw mut (chan_list).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize))).mhz_freq_seg0;
    (*(ch_params)).mhz_freq_seg1 = ((*((((&raw mut (chan_list).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize))).mhz_freq_seg1;
    (*(ch_params)).ch_width = ((*((((&raw mut (chan_list).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize))).ch_width;
    (*(ch_params)).sec_ch_offset = ((*((((&raw mut (chan_list).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize))).sec_ch_offset;
    (*(ch_params)).reg_punc_bitmap = ((*((((&raw mut (chan_list).chan_param)) as *mut ch_params)).wrapping_offset(((0 as i32)) as isize))).reg_punc_bitmap;
}

// source line 6154
unsafe extern "C" fn reg_apply_punct_and_update_chan_width(mut primary_freq: u32, mut ch_params: *mut ch_params) -> bool {
    let mut ch_width: u32 = 0 as u32;
    let mut center_freq_320: u32 = 0 as u32;
    let mut center_freq_160: u32 = 0 as u32;
    let mut center_freq_80: u32 = 0 as u32;
    if (((((!((primary_freq) != 0))) || ((!((*(ch_params)).get_max_non_eht_params))))) || (((((reg_get_bw_value((*(ch_params)).ch_width)) as i32)) < ((80 as i32))))) {
        return ((0 as i32)) != 0;
    }
    if reg_is_ch_width_320((*(ch_params)).ch_width) {
        center_freq_320 = (*(ch_params)).mhz_freq_seg1;
        center_freq_160 = (*(ch_params)).mhz_freq_seg0;
        center_freq_80 = (if ((primary_freq) > (center_freq_160)) { ((center_freq_160).wrapping_add((((40 as i32)) as u32))) } else { ((center_freq_160).wrapping_sub((((40 as i32)) as u32))) });
    } else {
        center_freq_160 = (*(ch_params)).mhz_freq_seg1;
        center_freq_80 = (*(ch_params)).mhz_freq_seg0;
    }
    ch_width = (*(ch_params)).ch_width;
    let __kf_sw_s_1: usize = match (((*(ch_params)).ch_width) as i128) {
        7 => 0,
        3 => 1,
        2 => 2,
        _ => 3,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            ch_width = (((3 as i32)) as u32);
            { let __lp = ((&raw mut (*(ch_params)).input_punc_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((65535 as i32)) as u16))); *__lp = __nv; __nv };
            if (!(((*(ch_params)).input_punc_bitmap) != 0)) {
                break '__kf_sw_1;
            }
            if ((center_freq_160) > (center_freq_320)) {
                { let __lp = ((&raw mut (*(ch_params)).input_punc_bitmap)) as *mut u16; let __old = *__lp; let __nv = ((((__old) as i32) >> (((8 as i32)) as u32)) as u16); *__lp = __nv; __nv };
            }
        }
        if __kf_sw_s_1 <= 1 {
            { let __lp = ((&raw mut (*(ch_params)).input_punc_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((255 as i32)) as u16))); *__lp = __nv; __nv };
            if (!(((*(ch_params)).input_punc_bitmap) != 0)) {
                break '__kf_sw_1;
            }
            ch_width = (((2 as i32)) as u32);
            if ((center_freq_80) > (center_freq_160)) {
                { let __lp = ((&raw mut (*(ch_params)).input_punc_bitmap)) as *mut u16; let __old = *__lp; let __nv = ((((__old) as i32) >> (((4 as i32)) as u32)) as u16); *__lp = __nv; __nv };
            }
        }
        if __kf_sw_s_1 <= 2 {
            { let __lp = ((&raw mut (*(ch_params)).input_punc_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((15 as i32)) as u16))); *__lp = __nv; __nv };
            if (!(((*(ch_params)).input_punc_bitmap) != 0)) {
                break '__kf_sw_1;
            }
            ch_width = (((1 as i32)) as u32);
            if ((primary_freq) > (center_freq_80)) {
                { let __lp = ((&raw mut (*(ch_params)).input_punc_bitmap)) as *mut u16; let __old = *__lp; let __nv = ((((__old) as i32) >> (((2 as i32)) as u32)) as u16); *__lp = __nv; __nv };
            }
            { let __lp = ((&raw mut (*(ch_params)).input_punc_bitmap)) as *mut u16; let __old = *__lp; let __nv = (__old & ((((3 as i32)) as u16))); *__lp = __nv; __nv };
            if (!(((*(ch_params)).input_punc_bitmap) != 0)) {
                break '__kf_sw_1;
            }
            ch_width = (0 as u32);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            break '__kf_sw_1;
        }
    }
    (*(ch_params)).input_punc_bitmap = (0 as u16);
    if ((ch_width) == ((*(ch_params)).ch_width)) {
        (*(ch_params)).get_max_non_eht_params = ((0 as i32)) != 0;
    } else {
        (*(ch_params)).ch_width = ch_width;
    }
    return (*(ch_params)).get_max_non_eht_params;
}

// source line 6237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_channel_params_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut sec_ch_2g_freq: u32, mut ch_params: *mut ch_params, mut in_6g_pwr_mode: i32, mut is_treat_nol_dis: bool) {
    if reg_is_24ghz_ch_freq(freq) {
        reg_set_2g_channel_params_for_freq(pdev, ((freq) as u16), ch_params, ((sec_ch_2g_freq) as u16));
        return;
    }
    if (!((((((reg_is_5ghz_ch_freq(freq)) as i32)) != 0) || ((((reg_is_6ghz_chan_freq(((freq) as u16))) as i32)) != 0)))) {
        return;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if reg_is_ch_width_320((*(ch_params)).ch_width) {
                let mut chan_list: reg_channel_list = core::mem::zeroed::<reg_channel_list>();
                let mut i: u8 = 0 as u8;
                qdf_mem_zero((((((&raw mut (chan_list))) as *mut reg_channel_list)) as *mut core::ffi::c_void), (((52u64)) as u32));
                {
                    i = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                        ((*((((&raw mut (chan_list).chan_param)) as *mut ch_params)).wrapping_offset((i) as isize))).input_punc_bitmap = (*(ch_params)).input_punc_bitmap;
                    }
                }
                reg_fill_channel_list_for_pwrmode(pdev, freq, sec_ch_2g_freq, (*(ch_params)).ch_width, (*(ch_params)).mhz_freq_seg1, (((&raw mut (chan_list))) as *mut reg_channel_list), in_6g_pwr_mode, is_treat_nol_dis);
                reg_copy_ch_params(ch_params, chan_list);
            } else {
                reg_set_5g_channel_params_for_pwrmode(pdev, ((freq) as u16), ch_params, in_6g_pwr_mode, is_treat_nol_dis);
            }
        }
        if !(reg_apply_punct_and_update_chan_width(freq, ch_params)) { break '__kf_loop_1; }
    }
}

// source line 6300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_channel_reg_power_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> u8 {
    let mut chan_enum: u32 = 0 as u32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut reg_channels: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    chan_enum = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(chan_enum) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel is invalid\0".as_ptr()) as *const u8), ((b"reg_get_channel_reg_power_for_freq\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_channel_reg_power_for_freq\0".as_ptr()) as *const u8));
        return (((255 as i32)) as u8);
    }
    reg_channels = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    return ((((*(reg_channels).wrapping_offset((chan_enum) as isize))).tx_power) as u8);
}

// source line 6326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_dfs_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut chan_flags: u32 = reg_get_channel_flags_for_freq(pdev, freq);
    return (((((chan_flags) as u64)) & ((8 as u64)))) != 0;
}

// source line 6336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_dfs_in_secondary_list_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut chan_flags: u32 = reg_get_channel_flags_from_secondary_list_for_freq(pdev, freq);
    return (((((chan_flags) as u64)) & ((8 as u64)))) != 0;
}

// source line 6354
unsafe extern "C" fn reg_get_psoc_mas_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut psoc: *mut wlan_objmgr_psoc) -> *mut regulatory_channel {
    let mut soc_reg: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_id: u8 = 0 as u8;
    let mut phy_id: u8 = 0 as u8;
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    soc_reg = reg_get_psoc_obj(psoc);
    if (!(!(soc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_psoc_mas_chan_list\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(reg_tx_ops)).get_phy_id_from_pdev_id).is_some() {
        (((*(reg_tx_ops)).get_phy_id_from_pdev_id).unwrap_unchecked())(psoc, pdev_id, (((&raw mut (phy_id))) as *mut u8));
    } else {
        phy_id = pdev_id;
    }
    return (((&raw mut ((*((((&raw mut (*(soc_reg)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).mas_chan_list)) as *mut regulatory_channel);
}

// source line 6387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_update_nol_ch_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq_list: *mut u16, mut num_chan: u8, mut nol_chan: bool) {
    let mut chan_enum: u32 = 0 as u32;
    let mut mas_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut psoc_mas_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut i: u16 = 0 as u16;
    if (((!((num_chan) != 0))) || ((!(!(chan_freq_list).is_null())))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan_freq_list or num_ch is NULL\0".as_ptr()) as *const u8), ((b"reg_update_nol_ch_for_freq\0".as_ptr()) as *const u8));
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    psoc_mas_chan_list = reg_get_psoc_mas_chan_list(pdev, psoc);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if !(pdev_priv_obj).is_null() {
        mas_chan_list = (((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel);
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_chan) as i32)))) { break '__kf_loop_1; }
            chan_enum = reg_get_chan_enum_for_freq((((*(chan_freq_list).wrapping_offset((i) as isize))) as u32));
            if reg_is_chan_enum_invalid(chan_enum) {
                qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid freq in nol list, freq %d\0".as_ptr()) as *const u8), ((b"reg_update_nol_ch_for_freq\0".as_ptr()) as *const u8), (((*(chan_freq_list).wrapping_offset((i) as isize))) as i32));
                continue '__kf_loop_1;
            }
            if !(mas_chan_list).is_null() {
                ((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).nol_chan = nol_chan;
            }
            if !(psoc_mas_chan_list).is_null() {
                ((*(psoc_mas_chan_list).wrapping_offset((chan_enum) as isize))).nol_chan = nol_chan;
            }
        }
    }
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_update_nol_ch_for_freq\0".as_ptr()) as *const u8));
        return;
    }
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    reg_send_scheduler_msg_sb(psoc, pdev);
}

// source line 6435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_update_nol_history_ch_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut u16, mut num_chan: u8, mut nol_history_chan: bool) {
    let mut chan_enum: u32 = 0 as u32;
    let mut mas_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut i: u16 = 0 as u16;
    if (((!((num_chan) != 0))) || ((!(!(chan_list).is_null())))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan_list or num_ch is NULL\0".as_ptr()) as *const u8), ((b"reg_update_nol_history_ch_for_freq\0".as_ptr()) as *const u8));
        return;
    }
    pdev_priv_obj = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((13 as i32)) as u32))) as *mut wlan_regulatory_pdev_priv_obj);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_update_nol_history_ch_for_freq\0".as_ptr()) as *const u8));
        return;
    }
    mas_chan_list = (((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel);
    cur_chan_list = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_chan) as i32)))) { break '__kf_loop_1; }
            chan_enum = reg_get_chan_enum_for_freq((((*(chan_list).wrapping_offset((i) as isize))) as u32));
            if reg_is_chan_enum_invalid(chan_enum) {
                qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ch in nol list, chan %d\0".as_ptr()) as *const u8), ((b"reg_update_nol_history_ch_for_freq\0".as_ptr()) as *const u8), (((*(chan_list).wrapping_offset((i) as isize))) as i32));
                continue '__kf_loop_1;
            }
            ((*(mas_chan_list).wrapping_offset((chan_enum) as isize))).nol_history = nol_history_chan;
            ((*(cur_chan_list).wrapping_offset((chan_enum) as isize))).nol_history = nol_history_chan;
        }
    }
}

// source line 6474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_min_chan_freq() -> u32 {
    return ((*(channel_map).wrapping_offset(((0 as i32)) as isize))).center_freq;
}

// source line 6479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_max_chan_freq() -> u32 {
    return ((*(channel_map).wrapping_offset(((101 as i32)) as isize))).center_freq;
}

// source line 6484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_same_band_freqs(mut freq1: u32, mut freq2: u32) -> bool {
    return (((((freq1) != 0) && ((freq2) != 0))) && ((((((((((REG_IS_6GHZ_FREQ(((freq1) as u16))) as i32)) != 0) && ((((REG_IS_6GHZ_FREQ(((freq2) as u16))) as i32)) != 0))) || (((((((freq1) >= (((*(channel_map).wrapping_offset(((14 as i32)) as isize))).center_freq))) && (((freq1) <= (((*(channel_map).wrapping_offset(((41 as i32)) as isize))).center_freq))))) && (((((freq2) >= (((*(channel_map).wrapping_offset(((14 as i32)) as isize))).center_freq))) && (((freq2) <= (((*(channel_map).wrapping_offset(((41 as i32)) as isize))).center_freq))))))))) || (((((((freq1) >= (((*(channel_map).wrapping_offset(((0 as i32)) as isize))).center_freq))) && (((freq1) <= (((*(channel_map).wrapping_offset(((13 as i32)) as isize))).center_freq))))) && (((((freq2) >= (((*(channel_map).wrapping_offset(((0 as i32)) as isize))).center_freq))) && (((freq2) <= (((*(channel_map).wrapping_offset(((13 as i32)) as isize))).center_freq))))))))));
}

// source line 6494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_freq_to_band(mut freq: u32) -> u32 {
    if (!((freq) != 0)) {
        return (((3 as i32)) as u32);
    }
    if ((((freq) >= (((*(channel_map).wrapping_offset(((0 as i32)) as isize))).center_freq))) && (((freq) <= (((*(channel_map).wrapping_offset(((13 as i32)) as isize))).center_freq)))) {
        return (0 as u32);
    } else {
        if ((((((freq) >= (((*(channel_map).wrapping_offset(((14 as i32)) as isize))).center_freq))) && (((freq) <= (((*(channel_map).wrapping_offset(((41 as i32)) as isize))).center_freq))))) || (((0 as i32)) != 0)) {
            return (((1 as i32)) as u32);
        } else {
            if REG_IS_6GHZ_FREQ(((freq) as u16)) {
                return (((2 as i32)) as u32);
            }
        }
    }
    return (((3 as i32)) as u32);
}

// source line 6509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_disable_for_pwrmode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut in_6g_pwr_mode: i32) -> bool {
    let mut ch_state: u32 = reg_get_channel_state_for_pwrmode(pdev, freq, in_6g_pwr_mode);
    return ((((ch_state) == ((0 as u32)))) || (((ch_state) == ((((4 as i32)) as u32)))));
}

// source line 6524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_disable_in_secondary_list_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut ch_state: u32 = reg_get_channel_state_from_secondary_list_for_freq(pdev, freq);
    return ((ch_state) == ((0 as u32)));
}

// source line 6535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_enable_in_secondary_list_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut ch_state: u32 = reg_get_channel_state_from_secondary_list_for_freq(pdev, freq);
    return ((ch_state) == ((((3 as i32)) as u32)));
}

// source line 6547
unsafe extern "C" fn reg_get_max_tx_power_from_super_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut in_6g_pwr_type: i32) -> u8 {
    let mut sc_entry: *mut super_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut super_chan_info);
    let mut pwr_type: i32 = 0 as i32;
    let mut i: u8 = 0 as u8;
    let mut max_tx_power: u8 = (0 as u8);
    pwr_type = in_6g_pwr_type;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((60 as i32)))) { break '__kf_loop_1; }
            sc_entry = (((((((&raw mut (*(pdev_priv_obj)).super_chan_list)) as *mut super_chan_info)).wrapping_offset((i) as isize))) as *mut super_chan_info);
            if ((in_6g_pwr_type) == (((-1i128) as i32))) {
                pwr_type = (*(sc_entry)).best_power_mode;
            }
            if reg_is_supp_pwr_mode_invalid(pwr_type) {
                continue '__kf_loop_1;
            }
            if (((!(reg_is_chan_disabled((*((((&raw mut (*(sc_entry)).chan_flags_arr)) as *mut u32)).wrapping_offset((pwr_type) as isize)), (*((((&raw mut (*(sc_entry)).state_arr)) as *mut u32)).wrapping_offset((pwr_type) as isize)))))) && (((((*((((&raw mut (*(sc_entry)).reg_chan_pwr)) as *mut psd_val)).wrapping_offset((pwr_type) as isize))).tx_power) > (((max_tx_power) as u32))))) {
                max_tx_power = ((((*((((&raw mut (*(sc_entry)).reg_chan_pwr)) as *mut psd_val)).wrapping_offset((pwr_type) as isize))).tx_power) as u8);
            }
        }
    }
    return max_tx_power;
}

// source line 6582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_max_tx_power_for_pwr_mode(mut pdev: *mut wlan_objmgr_pdev, mut in_6g_pwr_type: i32) -> u8 {
    let mut i: u8 = 0 as u8;
    let mut max_tx_power: u8 = 0 as u8;
    let mut max_super_chan_power: u8 = 0 as u8;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut max_curr_num_chan: u16 = 0 as u16;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    '__lbl_return_max_tx_power: {
        max_tx_power = (0 as u8);
        max_super_chan_power = (0 as u8);
        if (!(!(pdev).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"reg_get_max_tx_power_for_pwr_mode\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((4 as i32)) as u8);
        }
        pdev_priv_obj = reg_get_pdev_obj(pdev);
        if (!(!(pdev_priv_obj).is_null())) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_max_tx_power_for_pwr_mode\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            return (((4 as i32)) as u8);
        }
        if ((in_6g_pwr_type) == ((0 as i32))) {
            max_curr_num_chan = (((102 as i32)) as u16);
        } else {
            max_curr_num_chan = (((41 as i32)) as u16);
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((max_curr_num_chan) as i32)))) { break '__kf_loop_1; }
                if (((!(reg_is_chan_disabled(((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).chan_flags, ((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).state)))) && (((((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).tx_power) > (((max_tx_power) as i32))))) {
                    max_tx_power = ((((*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset((i) as isize))).tx_power) as u8);
                }
            }
        }
        if ((in_6g_pwr_type) == ((0 as i32))) {
            break '__lbl_return_max_tx_power;
        }
        max_super_chan_power = reg_get_max_tx_power_from_super_chan_list(pdev_priv_obj, in_6g_pwr_type);
        if ((((max_super_chan_power) as i32)) > (((max_tx_power) as i32))) {
            max_tx_power = max_super_chan_power;
        }
    } // label: return_max_tx_power
    if (!((max_tx_power) != 0)) {
        { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: max_tx_power is zero\0".as_ptr()) as *const u8), ((b"reg_get_max_tx_power_for_pwr_mode\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
    }
    return max_tx_power;
    0 as u8
}

// source line 6635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_passive_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut chan_flags: u32 = reg_get_channel_flags_for_freq(pdev, freq);
    return (((((chan_flags) as u64)) & ((2 as u64)))) != 0;
}

// source line 6645
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_max_tx_power(mut pdev: *mut wlan_objmgr_pdev) -> u8 {
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut i: u8 = 0 as u8;
    let mut max_tx_power: u8 = (0 as u8);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_max_tx_power\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u8);
    }
    cur_chan_list = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((102 as i32)))) { break '__kf_loop_1; }
            if ((((((*(cur_chan_list).wrapping_offset((i) as isize))).state) != ((0 as u32)))) && (((((((*(cur_chan_list).wrapping_offset((i) as isize))).chan_flags) as u64)) != ((1 as u64))))) {
                if ((((*(cur_chan_list).wrapping_offset((i) as isize))).tx_power) > (((max_tx_power) as i32))) {
                    max_tx_power = ((((*(cur_chan_list).wrapping_offset((i) as isize))).tx_power) as u8);
                }
            }
        }
    }
    if (!((max_tx_power) != 0)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: max_tx_power is zero\0".as_ptr()) as *const u8), ((b"reg_get_max_tx_power\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    }
    return max_tx_power;
}

// source line 6674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_ignore_fw_reg_offload_ind(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_reg: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_reg).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_ignore_fw_reg_offload_ind\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(psoc_reg)).ignore_fw_reg_offload_ind = ((1 as i32)) != 0;
    return (0 as u32);
}

// source line 6688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_ignore_fw_reg_offload_ind(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_reg: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_reg).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (*(psoc_reg)).ignore_fw_reg_offload_ind;
}

// source line 6699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_6ghz_supported(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_6ghz_supported\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(psoc_priv_obj)).six_ghz_supported = val;
    return (0 as u32);
}

// source line 6716
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_5dot9_ghz_supported(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_5dot9_ghz_supported\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(psoc_priv_obj)).five_dot_nine_ghz_supported = val;
    return (0 as u32);
}

// source line 6733
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_6ghz_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_is_6ghz_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_priv_obj)).six_ghz_supported;
}

// source line 6748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_5dot9_ghz_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_is_5dot9_ghz_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_priv_obj)).five_dot_nine_ghz_supported;
}

// source line 6762
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_fcc_regdmn(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut cur_reg_dmn: cur_regdmn_info = core::mem::zeroed::<cur_regdmn_info>();
    let mut status: u32 = reg_get_curr_regdomain(pdev, (((&raw mut (cur_reg_dmn))) as *mut cur_regdmn_info));
    if ((status) != ((0 as u32))) {
        __qdf_trace_noop_ret((((81 as i32)) as u32), ((b"Failed to get reg domain\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return reg_fcc_regdmn((((cur_reg_dmn).dmn_id_5g) as u8));
}

// source line 6776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_5dot9_ghz_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> bool {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_is_5dot9_ghz_freq\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((((freq) >= (((*((((&raw const (channel_map_us))) as *const chan_map)).wrapping_offset(((39 as i32)) as isize))).center_freq))) && (((freq) <= (((*((((&raw const (channel_map_us))) as *const chan_map)).wrapping_offset(((41 as i32)) as isize))).center_freq))));
}

// source line 6791
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_5dot9_ghz_chan_allowed_master_mode(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"reg_is_5dot9_ghz_chan_allowed_master_mode\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_is_5dot9_ghz_chan_allowed_master_mode\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return (*(psoc_priv_obj)).enable_5dot9_ghz_chan_in_master_mode;
}

// source line 6829
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_phymode_unallowed(mut phy_in: u32, mut phymode_bitmap: u32) -> bool {
    if (!((phymode_bitmap) != 0)) {
        return ((0 as i32)) != 0;
    }
    if ((phy_in) == ((((7 as i32)) as u32))) {
        return (((((phymode_bitmap) as u64)) & ((64 as u64)))) != 0;
    } else {
        if ((phy_in) == ((((6 as i32)) as u32))) {
            return (((((phymode_bitmap) as u64)) & ((32 as u64)))) != 0;
        } else {
            if ((phy_in) == ((((5 as i32)) as u32))) {
                return (((((phymode_bitmap) as u64)) & ((16 as u64)))) != 0;
            } else {
                if ((phy_in) == ((((4 as i32)) as u32))) {
                    return (((((phymode_bitmap) as u64)) & ((8 as u64)))) != 0;
                } else {
                    if ((phy_in) == ((((2 as i32)) as u32))) {
                        return (((((phymode_bitmap) as u64)) & ((4 as u64)))) != 0;
                    } else {
                        if ((phy_in) == ((((3 as i32)) as u32))) {
                            return (((((phymode_bitmap) as u64)) & ((1 as u64)))) != 0;
                        } else {
                            if ((phy_in) == ((((1 as i32)) as u32))) {
                                return (((((phymode_bitmap) as u64)) & ((2 as u64)))) != 0;
                            } else {
                                return ((1 as i32)) != 0;
                            }
                        }
                    }
                }
            }
        }
    }
    false
}

// source line 6875
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_max_phymode(mut pdev: *mut wlan_objmgr_pdev, mut phy_in: u32, mut freq: u32) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut phymode_bitmap: u32 = 0 as u32;
    let mut current_phymode: u32 = phy_in;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_max_phymode\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    phymode_bitmap = (*(pdev_priv_obj)).phybitmap;
    '__kf_loop_1: while ((1 as i32)) != 0 {
        if reg_is_phymode_unallowed(current_phymode, phymode_bitmap) {
            if ((current_phymode) == ((((4 as i32)) as u32))) {
                if ((((freq) >= (((*(channel_map).wrapping_offset(((0 as i32)) as isize))).center_freq))) && (((freq) <= (((*(channel_map).wrapping_offset(((13 as i32)) as isize))).center_freq)))) {
                    current_phymode = (((2 as i32)) as u32);
                } else {
                    current_phymode = (((3 as i32)) as u32);
                }
            } else {
                if ((((current_phymode) == ((((3 as i32)) as u32)))) || (((current_phymode) == ((((1 as i32)) as u32))))) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't find a suitable phymode\0".as_ptr()) as *const u8), ((b"reg_get_max_phymode\0".as_ptr()) as *const u8));
                    return (0 as u32);
                } else {
                    if ((current_phymode) > ((((8 as i32)) as u32))) {
                        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unknown phymode\0".as_ptr()) as *const u8), ((b"reg_get_max_phymode\0".as_ptr()) as *const u8));
                        return (0 as u32);
                    } else {
                        { let __old = current_phymode; let __nv = (__old).wrapping_sub(1); current_phymode = __nv; __old };
                    }
                }
            }
        } else {
            return current_phymode;
        }
    }
    0 as u32
}

// source line 6916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_band_bitmap_to_band_info(mut band_bitmap: u32) -> u32 {
    if (((((((((band_bitmap) as u64)) & ((1 as u64)))) != 0) && ((((((band_bitmap) as u64)) & ((2 as u64)))) != 0))) && ((((((band_bitmap) as u64)) & ((4 as u64)))) != 0)) {
        return (0 as u32);
    } else {
        if (((((((band_bitmap) as u64)) & ((2 as u64)))) != 0) && ((((((band_bitmap) as u64)) & ((4 as u64)))) != 0)) {
            return (((2 as i32)) as u32);
        } else {
            if (((((((band_bitmap) as u64)) & ((1 as u64)))) != 0) && ((((((band_bitmap) as u64)) & ((4 as u64)))) != 0)) {
                return (((1 as i32)) as u32);
            } else {
                if (((((((band_bitmap) as u64)) & ((1 as u64)))) != 0) && ((((((band_bitmap) as u64)) & ((2 as u64)))) != 0)) {
                    return (0 as u32);
                } else {
                    if (((((band_bitmap) as u64)) & ((1 as u64)))) != 0 {
                        return (((1 as i32)) as u32);
                    } else {
                        if (((((band_bitmap) as u64)) & ((2 as u64)))) != 0 {
                            return (((2 as i32)) as u32);
                        } else {
                            if (((((band_bitmap) as u64)) & ((4 as u64)))) != 0 {
                                return (((1 as i32)) as u32);
                            } else {
                                return (((3 as i32)) as u32);
                            }
                        }
                    }
                }
            }
        }
    }
    0 as u32
}

// source line 6942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_update_tx_power_on_ctry_change(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut callback: Option<unsafe extern "C" fn(u8)> = (Option::<unsafe extern "C" fn(u8)>::None);
    psoc = wlan_pdev_get_psoc(pdev);
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_update_tx_power_on_ctry_change\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock), ((b"reg_update_tx_power_on_ctry_change\0".as_ptr()) as *const u8));
    if (((*(psoc_priv_obj)).cc_cbk).cbk).is_some() {
        callback = ((*(psoc_priv_obj)).cc_cbk).cbk;
    }
    qdf_spin_unlock_bh((((&raw mut (*(psoc_priv_obj)).cbk_list_lock)) as *mut qdf_spinlock));
    if (callback).is_some() {
        ((callback).unwrap_unchecked())(vdev_id);
    }
    return (0 as u32);
}

// source line 6967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_add_indoor_concurrency(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut freq: u32, mut width: u32) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut list: *mut indoor_concurrency_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut indoor_concurrency_list);
    let mut range: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
    let mut i: u8 = (0 as u8);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_add_indoor_concurrency\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((width) > ((0 as u32))) {
        range = wlan_reg_get_bonded_chan_entry(freq, width, (0 as u32));
    }
    list = (((((((&raw mut (*(pdev_priv_obj)).indoor_list)) as *mut indoor_concurrency_list)).wrapping_offset(((0 as i32)) as isize))) as *mut indoor_concurrency_list);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = list; let __nv = (__old).wrapping_offset(1); list = __nv; __old } }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if (((((*(list)).freq) == ((0 as u32)))) && ((((((*(list)).vdev_id) as i32)) == ((255 as i32))))) {
                (*(list)).freq = freq;
                (*(list)).vdev_id = vdev_id;
                (*(list)).chan_range = range;
                __qdf_trace_noop((((81 as i32)) as u32), ((b"Added freq %d vdev %d width %d at idx %d\0".as_ptr()) as *const u8), freq, ((vdev_id) as i32), width, ((i) as i32));
                return (0 as u32);
            }
        }
    }
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to add indoor concurrency for vdev %d freq %d width %d\0".as_ptr()) as *const u8), ((b"reg_add_indoor_concurrency\0".as_ptr()) as *const u8), ((vdev_id) as i32), freq, width);
    return (((16 as i32)) as u32);
}

// source line 7002
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_remove_indoor_concurrency(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut freq: u32) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut list: *mut indoor_concurrency_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut indoor_concurrency_list);
    let mut i: u8 = (0 as u8);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_remove_indoor_concurrency\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    list = (((((((&raw mut (*(pdev_priv_obj)).indoor_list)) as *mut indoor_concurrency_list)).wrapping_offset(((0 as i32)) as isize))) as *mut indoor_concurrency_list);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = list; let __nv = (__old).wrapping_offset(1); list = __nv; __old } }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if (((((*(list)).freq) == (freq))) || (((((((vdev_id) as i32)) != ((255 as i32)))) && ((((((*(list)).vdev_id) as i32)) == (((vdev_id) as i32))))))) {
                __qdf_trace_noop((((81 as i32)) as u32), ((b"Removed freq %d from idx %d\0".as_ptr()) as *const u8), (*(list)).freq, ((i) as i32));
                (*(list)).freq = (0 as u32);
                (*(list)).vdev_id = (((255 as i32)) as u8);
                (*(list)).chan_range = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
                return (0 as u32);
            }
            continue '__kf_loop_1;
        }
    }
    return (((16 as i32)) as u32);
}

// source line 7033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_init_indoor_channel_list(mut pdev: *mut wlan_objmgr_pdev) {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut list: *mut indoor_concurrency_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut indoor_concurrency_list);
    let mut i: u8 = 0 as u8;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"reg pdev priv obj is NULL\0".as_ptr()) as *const u8));
        return;
    }
    list = (((&raw mut (*(pdev_priv_obj)).indoor_list)) as *mut indoor_concurrency_list);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = list; let __nv = (__old).wrapping_offset(1); list = __nv; __old } }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            (*(list)).freq = (0 as u32);
            (*(list)).vdev_id = (((255 as i32)) as u8);
            (*(list)).chan_range = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
        }
    }
}

// source line 7055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_compute_indoor_list_on_cc_change(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut chan_enum: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                pdev_priv_obj = reg_get_pdev_obj(pdev);
                if (!(!(pdev_priv_obj).is_null())) {
                    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_compute_indoor_list_on_cc_change\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
                if ((((((*(pdev_priv_obj)).indoor_chan_enabled) as i32)) != 0) || ((!((*(pdev_priv_obj)).sta_sap_scc_on_indoor_channel)))) {
                    return (0 as u32);
                }
                vdev_id = (0 as u8);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((vdev_id) as i32)) < ((6 as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((21 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((((((*(vdev)).vdev_mlme).vdev_opmode) != ((0 as u32)))) && (((((*(vdev)).vdev_mlme).vdev_opmode) != ((((2 as i32)) as u32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                des_chan = ((*(vdev)).vdev_mlme).des_chan;
                if (!(!(des_chan).is_null())) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!(reg_is_5ghz_ch_freq((((*(des_chan)).ch_freq) as u32)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                chan_enum = reg_get_chan_enum_for_freq((((*(des_chan)).ch_freq) as u32));
                if reg_is_chan_enum_invalid(chan_enum) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid chan enum %d\0".as_ptr()) as *const u8), ((b"reg_compute_indoor_list_on_cc_change\0".as_ptr()) as *const u8), chan_enum);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if ((((((*((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((chan_enum) as isize))).state) != ((0 as u32)))) && ((((((((*((((&raw mut (*(pdev_priv_obj)).mas_chan_list)) as *mut regulatory_channel)).wrapping_offset((chan_enum) as isize))).chan_flags) as u64)) & ((512 as u64)))) != 0)) {
                    reg_add_indoor_concurrency(pdev, vdev_id, (((*(des_chan)).ch_freq) as u32), (*(des_chan)).ch_width);
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next
            2 => {
                wlan_objmgr_vdev_release_ref(vdev, (((21 as i32)) as u32));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                return (0 as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 7118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_cur_6g_ap_pwr_type(mut pdev: *mut wlan_objmgr_pdev, mut reg_cur_6g_ap_pwr_type: u32) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_cur_6g_ap_pwr_type\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((reg_cur_6g_ap_pwr_type) > ((((3 as i32)) as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unsupported 6G AP power type\0".as_ptr()) as *const u8), ((b"reg_set_cur_6g_ap_pwr_type\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pdev_priv_obj)).reg_cur_6g_ap_pwr_type = reg_cur_6g_ap_pwr_type;
    return (0 as u32);
}

// source line 7139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_cur_6g_ap_pwr_type(mut pdev: *mut wlan_objmgr_pdev, mut reg_cur_6g_ap_pwr_type: *mut u32) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_cur_6g_ap_pwr_type\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(pdev_priv_obj)).reg_cur_6g_ap_pwr_type) >= ((((4 as i32)) as u32))) {
        return (((16 as i32)) as u32);
    }
    (*(reg_cur_6g_ap_pwr_type)) = (*(pdev_priv_obj)).reg_cur_6g_ap_pwr_type;
    return (0 as u32);
}

// source line 7165
unsafe extern "C" fn reg_get_reg_rules_for_pdev(mut pdev: *mut wlan_objmgr_pdev) -> *mut reg_rule_info {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_reg_priv: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut phy_id: u8 = 0 as u8;
    let mut psoc_reg_rules: *mut reg_rule_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_rule_info);
    psoc = wlan_pdev_get_psoc(pdev);
    psoc_reg_priv = reg_get_psoc_obj(psoc);
    if (!(!(psoc_reg_priv).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"Regulatory psoc private object is NULL\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_rule_info);
    }
    phy_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    psoc_reg_rules = (((&raw mut ((*((((&raw mut (*(psoc_reg_priv)).mas_chan_params)) as *mut mas_chan_params)).wrapping_offset((phy_id) as isize))).reg_rules)) as *mut reg_rule_info);
    return psoc_reg_rules;
}

// source line 7187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_num_rules_of_ap_pwr_type(mut pdev: *mut wlan_objmgr_pdev, mut ap_pwr_type: u32) -> u8 {
    let mut psoc_reg_rules: *mut reg_rule_info = reg_get_reg_rules_for_pdev(pdev);
    if (!(!(psoc_reg_rules).is_null())) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"No psoc_reg_rules\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    if ((ap_pwr_type) > ((((3 as i32)) as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unsupported 6G AP power type\0".as_ptr()) as *const u8), ((b"reg_get_num_rules_of_ap_pwr_type\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    return (*((((&raw mut (*(psoc_reg_rules)).num_of_6g_ap_reg_rules)) as *mut u8)).wrapping_offset((ap_pwr_type) as isize));
}

// source line 8306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_cur_6g_client_type(mut pdev: *mut wlan_objmgr_pdev, mut reg_cur_6g_client_mobility_type: *mut u32) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_cur_6g_client_type\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(pdev_priv_obj)).reg_cur_6g_client_mobility_type) >= ((((2 as i32)) as u32))) {
        return (((16 as i32)) as u32);
    }
    (*(reg_cur_6g_client_mobility_type)) = (*(pdev_priv_obj)).reg_cur_6g_client_mobility_type;
    return (0 as u32);
}

// source line 8329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_cur_6ghz_client_type(mut pdev: *mut wlan_objmgr_pdev, mut in_6ghz_client_type: u32) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_cur_6ghz_client_type\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((in_6ghz_client_type) >= ((((2 as i32)) as u32))) {
        return (((16 as i32)) as u32);
    }
    (*(pdev_priv_obj)).reg_cur_6g_client_mobility_type = in_6ghz_client_type;
    return (0 as u32);
}

// source line 8349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_6ghz_client_type_from_target(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_6ghz_client_type_from_target\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(pdev_priv_obj)).reg_cur_6g_client_mobility_type = (*(pdev_priv_obj)).reg_target_client_type;
    return (0 as u32);
}

// source line 8365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_rnr_tpe_usable(mut pdev: *mut wlan_objmgr_pdev, mut reg_rnr_tpe_usable: *mut bool) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_rnr_tpe_usable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(reg_rnr_tpe_usable)) = (*(pdev_priv_obj)).reg_rnr_tpe_usable;
    return (0 as u32);
}

// source line 8379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_unspecified_ap_usable(mut pdev: *mut wlan_objmgr_pdev, mut reg_unspecified_ap_usable: *mut bool) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_unspecified_ap_usable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(reg_unspecified_ap_usable)) = (*(pdev_priv_obj)).reg_unspecified_ap_usable;
    return (0 as u32);
}

// source line 8394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_find_txpower_from_6g_list(mut freq: u32, mut chan_list: *mut regulatory_channel, mut txpower: *mut i16) -> u32 {
    let mut chan_enum: u32 = 0 as u32;
    (*(txpower)) = (0 as i16);
    {
        chan_enum = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old }; }
            if !(((chan_enum) < ((((60 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((*(chan_list).wrapping_offset((chan_enum) as isize))).center_freq) == (freq)) {
                (*(txpower)) = ((((*(chan_list).wrapping_offset((chan_enum) as isize))).tx_power) as i16);
                return (0 as u32);
            }
        }
    }
    return (((16 as i32)) as u32);
}

// source line 8412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_6g_psd_power(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut i: u32 = 0 as u32;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"reg_is_6g_psd_power\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_is_6g_psd_power\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    cur_chan_list = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    {
        i = (((42 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((((101 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!((((((((*(cur_chan_list).wrapping_offset((i) as isize))).chan_flags) as u64)) & ((1 as u64)))) != 0)) {
                return ((*(cur_chan_list).wrapping_offset((i) as isize))).psd_flag;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 8440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_6g_chan_psd_eirp_power(mut freq: u32, mut mas_chan_list: *mut regulatory_channel, mut eirp_psd_power: *mut i16) -> u32 {
    let mut i: u16 = 0 as u16;
    if (!(!(mas_chan_list).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mas_chan_list is NULL\0".as_ptr()) as *const u8), ((b"reg_get_6g_chan_psd_eirp_power\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((60 as i32)))) { break '__kf_loop_1; }
            if ((freq) == (((*(mas_chan_list).wrapping_offset((i) as isize))).center_freq)) {
                (*(eirp_psd_power)) = ((((((*(mas_chan_list).wrapping_offset((i) as isize))).psd_eirp) as i8)) as i16);
                return (0 as u32);
            }
        }
    }
    return (((16 as i32)) as u32);
}

// source line 8464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_6g_chan_ap_power(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq: u32, mut is_psd: *mut bool, mut tx_power: *mut i16, mut eirp_psd_power: *mut i16) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut master_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut ap_pwr_type: u32 = 0 as u32;
    let mut status: u32 = (0 as u32);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_6g_chan_ap_power\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = reg_get_cur_6g_ap_pwr_type(pdev, (((&raw mut (ap_pwr_type))) as *mut u32));
    if (!((((0 as u32)) == (status)))) {
        return status;
    }
    master_chan_list = (((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_ap)) as *mut [regulatory_channel; 60])).wrapping_offset((ap_pwr_type) as isize))) as *mut regulatory_channel);
    reg_find_txpower_from_6g_list(chan_freq, master_chan_list, tx_power);
    (*(is_psd)) = reg_is_6g_psd_power(pdev);
    if (*(is_psd)) {
        status = reg_get_6g_chan_psd_eirp_power(chan_freq, master_chan_list, eirp_psd_power);
    }
    return status;
}

// source line 8498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_client_power_for_connecting_ap(mut pdev: *mut wlan_objmgr_pdev, mut ap_type: u32, mut chan_freq: u32, mut is_psd: bool, mut tx_power: *mut i16, mut eirp_psd_power: *mut i16) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut client_type: u32 = (0 as u32);
    let mut master_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut status: u32 = (0 as u32);
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_client_power_for_connecting_ap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    reg_get_cur_6g_client_type(pdev, (((&raw mut (client_type))) as *mut u32));
    master_chan_list = (((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_client)) as *mut [[regulatory_channel; 60]; 2])).wrapping_offset((ap_type) as isize))) as *mut [regulatory_channel; 60])).wrapping_offset((client_type) as isize))) as *mut regulatory_channel);
    reg_find_txpower_from_6g_list(chan_freq, master_chan_list, tx_power);
    if is_psd {
        status = reg_get_6g_chan_psd_eirp_power(chan_freq, master_chan_list, eirp_psd_power);
    }
    return status;
}

// source line 8532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_client_power_for_6ghz_ap(mut pdev: *mut wlan_objmgr_pdev, mut client_type: u32, mut chan_freq: u32, mut is_psd: *mut bool, mut tx_power: *mut i16, mut eirp_psd_power: *mut i16) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut ap_pwr_type: u32 = 0 as u32;
    let mut master_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut status: u32 = (0 as u32);
    status = reg_get_cur_6g_ap_pwr_type(pdev, (((&raw mut (ap_pwr_type))) as *mut u32));
    if (!((((0 as u32)) == (status)))) {
        return status;
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_client_power_for_6ghz_ap\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    master_chan_list = (((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_client)) as *mut [[regulatory_channel; 60]; 2])).wrapping_offset((ap_pwr_type) as isize))) as *mut [regulatory_channel; 60])).wrapping_offset((client_type) as isize))) as *mut regulatory_channel);
    reg_find_txpower_from_6g_list(chan_freq, master_chan_list, tx_power);
    (*(is_psd)) = reg_is_6g_psd_power(pdev);
    if (*(is_psd)) {
        status = reg_get_6g_chan_psd_eirp_power(chan_freq, master_chan_list, eirp_psd_power);
    }
    return status;
}

// source line 8568
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_ap_pwr_and_update_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut ap_pwr_type: u32) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut status: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_ap_pwr_and_update_chan_list\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!((reg_get_num_rules_of_ap_pwr_type(pdev, ap_pwr_type)) != 0)) {
        return (((16 as i32)) as u32);
    }
    status = reg_set_cur_6g_ap_pwr_type(pdev, ap_pwr_type);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"failed to set AP power type to %d\0".as_ptr()) as *const u8), ap_pwr_type);
        return status;
    }
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    return (0 as u32);
}

// source line 8594
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_both_psd_eirp_preferred_support(mut psoc: *mut wlan_objmgr_psoc, mut reg_is_both_psd_eirp_support_preferred: bool) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_both_psd_eirp_preferred_support\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(psoc_priv_obj)).reg_is_both_psd_eirp_support_preferred = reg_is_both_psd_eirp_support_preferred;
    return (0 as u32);
}

// source line 8612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_both_psd_eirp_preferred_support(mut psoc: *mut wlan_objmgr_psoc, mut reg_is_both_psd_eirp_support_preferred: *mut bool) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_both_psd_eirp_preferred_support\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(reg_is_both_psd_eirp_support_preferred)) = (*(psoc_priv_obj)).reg_is_both_psd_eirp_support_preferred;
    return (0 as u32);
}

// source line 8631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_regdb_offloaded(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_is_regdb_offloaded\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_priv_obj)).offload_enabled;
}

// source line 8645
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_ext_tpc_supported(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_ext_tpc_supported\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(psoc_priv_obj)).is_ext_tpc_supported = val;
    return (0 as u32);
}

// source line 8661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_ext_tpc_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_is_ext_tpc_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_priv_obj)).is_ext_tpc_supported;
}

// source line 8677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_lower_6g_edge_ch_supp(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_lower_6g_edge_ch_supp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(psoc_priv_obj)).is_lower_6g_edge_ch_supported = val;
    return (0 as u32);
}

// source line 8694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_set_disable_upper_6g_edge_ch_supp(mut psoc: *mut wlan_objmgr_psoc, mut val: bool) -> u32 {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_set_disable_upper_6g_edge_ch_supp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(psoc_priv_obj)).is_upper_6g_edge_ch_disabled = val;
    return (0 as u32);
}

// source line 8710
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_lower_6g_edge_ch_supp(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_is_lower_6g_edge_ch_supp\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_priv_obj)).is_lower_6g_edge_ch_supported;
}

// source line 8724
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_upper_6g_edge_ch_disabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_is_upper_6g_edge_ch_disabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_priv_obj)).is_upper_6g_edge_ch_disabled;
}

// source line 8738
#[inline(always)]
unsafe extern "C" fn reg_is_within_range_inclusive(mut left: u32, mut right: u32, mut idx: u32) -> bool {
    return ((((idx) >= (left))) && (((idx) <= (right))));
}

// source line 8745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_convert_enum_to_6g_idx(mut ch_idx: u32) -> u16 {
    if (!(reg_is_within_range_inclusive((((42 as i32)) as u32), (((101 as i32)) as u32), ch_idx))) {
        return (((102 as i32)) as u16);
    }
    return ((((ch_idx).wrapping_sub((((42 as i32)) as u32)))) as u16);
}

// source line 8756
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_superchan_entry(mut pdev: *mut wlan_objmgr_pdev, mut chan_enum: u32, mut p_sup_chan_entry: *mut *const super_chan_info) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut sup_idx: u16 = reg_convert_enum_to_6g_idx(chan_enum);
    if reg_is_chan_enum_invalid(((sup_idx) as u32)) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"super channel idx is invalid for the chan_enum %d\0".as_ptr()) as *const u8), chan_enum);
        return (((4 as i32)) as u32);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_superchan_entry\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    if (!(!(p_sup_chan_entry).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: p_sup_chan_entry is NULL\0".as_ptr()) as *const u8), ((b"reg_get_superchan_entry\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((4 as i32)) as u32);
    }
    if ((((sup_idx) as i32)) >= ((60 as i32))) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"sup_idx is out of bounds\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (*(p_sup_chan_entry)) = (((((((((&raw mut (*(pdev_priv_obj)).super_chan_list)) as *mut super_chan_info)).wrapping_offset((sup_idx) as isize))) as *mut super_chan_info)) as *const super_chan_info);
    return (0 as u32);
}

// source line 8803
unsafe extern "C" fn reg_process_ch_avoid_freq_ext(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut start_channel: u8 = 0 as u8;
    let mut end_channel: u8 = 0 as u8;
    let mut txpower: i32 = 0 as i32;
    let mut is_valid_txpower: bool = false;
    let mut range: *mut ch_avoid_freq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_avoid_freq_type);
    let mut ch_loop: u32 = 0 as u32;
    let mut start_ch_idx: u32 = 0 as u32;
    let mut end_ch_idx: u32 = 0 as u32;
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut len: u32 = 0 as u32;
    let mut unsafe_ch_list: *mut unsafe_ch_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut unsafe_ch_list);
    let mut coex_unsafe_nb_user_prefer: bool = false;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_process_ch_avoid_freq_ext\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_process_ch_avoid_freq_ext\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    unsafe_ch_list = (((&raw mut (*(psoc_priv_obj)).unsafe_chan_list)) as *mut unsafe_ch_list);
    coex_unsafe_nb_user_prefer = (*(psoc_priv_obj)).coex_unsafe_chan_nb_user_prefer;
    if ((((((*(pdev_priv_obj)).avoid_chan_ext_list).chan_cnt) as i32)) > ((0 as i32))) {
        len = (((204u64)) as u32);
        ((*(pdev_priv_obj)).avoid_chan_ext_list).chan_cnt = (0 as u16);
        qdf_mem_zero((((((&raw mut ((*(pdev_priv_obj)).avoid_chan_ext_list).chan_freq_list)) as *mut [u16; 102])) as *mut core::ffi::c_void), len);
    }
    if (((((*(unsafe_ch_list)).chan_cnt) as i32)) > ((0 as i32))) {
        len = (((204u64)) as u32);
        (*(unsafe_ch_list)).chan_cnt = (0 as u16);
        qdf_mem_zero((((((&raw mut (*(unsafe_ch_list)).chan_freq_list)) as *mut u16)) as *mut core::ffi::c_void), len);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((*(psoc_priv_obj)).avoid_freq_ext_list).ch_avoid_range_cnt))) { break '__kf_loop_1; }
            if ((((((*(pdev_priv_obj)).avoid_chan_ext_list).chan_cnt) as i32)) >= ((102 as i32))) {
                __qdf_trace_noop((((81 as i32)) as u32), ((b"ext avoid channel list full\0".as_ptr()) as *const u8));
                break '__kf_loop_1;
            }
            if (((((*(unsafe_ch_list)).chan_cnt) as i32)) >= ((102 as i32))) {
                qdf_trace_msg((((81 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: LTE Coex unsafe channel list full\0".as_ptr()) as *const u8), ((b"reg_process_ch_avoid_freq_ext\0".as_ptr()) as *const u8));
                break '__kf_loop_1;
            }
            start_ch_idx = (((102 as i32)) as u32);
            end_ch_idx = (((102 as i32)) as u32);
            range = (((((((&raw mut ((*(psoc_priv_obj)).avoid_freq_ext_list).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))) as *mut ch_avoid_freq_type);
            start_channel = reg_freq_to_chan(pdev, (*(range)).start_freq);
            end_channel = reg_freq_to_chan(pdev, (*(range)).end_freq);
            txpower = (*(range)).txpower;
            is_valid_txpower = (*(range)).is_valid_txpower;
            __qdf_trace_noop((((81 as i32)) as u32), ((b"start: freq %d, ch %d, end: freq %d, ch %d txpower %d\0".as_ptr()) as *const u8), (*(range)).start_freq, ((start_channel) as i32), (*(range)).end_freq, ((end_channel) as i32), txpower);
            if ((((((start_channel) as i32)) == ((0 as i32)))) || (((((end_channel) as i32)) == ((0 as i32))))) {
                continue '__kf_loop_1;
            }
            {
                ch_loop = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = ch_loop; let __nv = (__old).wrapping_add(1); ch_loop = __nv; __old }; }
                    if !(((ch_loop) < ((((102 as i32)) as u32)))) { break '__kf_loop_2; }
                    if ((((*(channel_map).wrapping_offset((ch_loop) as isize))).center_freq) >= ((*(range)).start_freq)) {
                        start_ch_idx = ch_loop;
                        break '__kf_loop_2;
                    }
                }
            }
            {
                ch_loop = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = ch_loop; let __nv = (__old).wrapping_add(1); ch_loop = __nv; __old }; }
                    if !(((ch_loop) < ((((102 as i32)) as u32)))) { break '__kf_loop_3; }
                    if ((((*(channel_map).wrapping_offset((ch_loop) as isize))).center_freq) >= ((*(range)).end_freq)) {
                        end_ch_idx = ch_loop;
                        if ((((*(channel_map).wrapping_offset((ch_loop) as isize))).center_freq) > ((*(range)).end_freq)) {
                            { let __old = end_ch_idx; let __nv = (__old).wrapping_sub(1); end_ch_idx = __nv; __old };
                        }
                        break '__kf_loop_3;
                    }
                }
            }
            if (((((reg_is_chan_enum_invalid(start_ch_idx)) as i32)) != 0) || ((((reg_is_chan_enum_invalid(end_ch_idx)) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            {
                ch_loop = start_ch_idx;
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = ch_loop; let __nv = (__old).wrapping_add(1); ch_loop = __nv; __old }; }
                    if !(((ch_loop) <= (end_ch_idx))) { break '__kf_loop_4; }
                    (*((((&raw mut ((*(pdev_priv_obj)).avoid_chan_ext_list).chan_freq_list)) as *mut u16)).wrapping_offset(({ let __lp = ((&raw mut ((*(pdev_priv_obj)).avoid_chan_ext_list).chan_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((((*(channel_map).wrapping_offset((ch_loop) as isize))).center_freq) as u16);
                    if coex_unsafe_nb_user_prefer {
                        if (((((*(unsafe_ch_list)).chan_cnt) as i32)) >= ((102 as i32))) {
                            qdf_trace_msg((((81 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: LTECoex unsafe ch list full\0".as_ptr()) as *const u8), ((b"reg_process_ch_avoid_freq_ext\0".as_ptr()) as *const u8));
                            break '__kf_loop_4;
                        }
                        (*((((&raw mut (*(unsafe_ch_list)).txpower)) as *mut i32)).wrapping_offset(((*(unsafe_ch_list)).chan_cnt) as isize)) = txpower;
                        (*((((&raw mut (*(unsafe_ch_list)).is_valid_txpower)) as *mut bool)).wrapping_offset(((*(unsafe_ch_list)).chan_cnt) as isize)) = is_valid_txpower;
                        (*((((&raw mut (*(unsafe_ch_list)).chan_freq_list)) as *mut u16)).wrapping_offset(({ let __lp = ((&raw mut (*(unsafe_ch_list)).chan_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ((((*(channel_map).wrapping_offset((ch_loop) as isize))).center_freq) as u16);
                    }
                    if ((((((*(pdev_priv_obj)).avoid_chan_ext_list).chan_cnt) as i32)) >= ((102 as i32))) {
                        __qdf_trace_noop((((81 as i32)) as u32), ((b"avoid freq ext list full\0".as_ptr()) as *const u8));
                        break '__kf_loop_4;
                    }
                }
            }
            if ((((((((ch_loop).wrapping_sub(start_ch_idx))) == ((((1 as i32)) as u32)))) && ((((((*(range)).end_freq).wrapping_sub((*(range)).start_freq))) == ((0 as u32)))))) && ((((reg_is_5ghz_ch_freq((*(range)).start_freq)) as i32)) != 0)) {
                (*(range)).start_freq = (((*(range)).start_freq).wrapping_sub((((10 as i32)) as u32)));
                (*(range)).end_freq = (((*(range)).end_freq).wrapping_add((((10 as i32)) as u32)));
            }
            {
                ch_loop = (0 as u32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = ch_loop; let __nv = (__old).wrapping_add(1); ch_loop = __nv; __old }; }
                    if !(((ch_loop) < ((((*(unsafe_ch_list)).chan_cnt) as u32)))) { break '__kf_loop_5; }
                    if ((ch_loop) >= ((((102 as i32)) as u32))) {
                        break '__kf_loop_5;
                    }
                    __qdf_trace_noop((((81 as i32)) as u32), ((b"Unsafe freq %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(unsafe_ch_list)).chan_freq_list)) as *mut u16)).wrapping_offset((ch_loop) as isize))) as i32));
                }
            }
        }
    }
    return (0 as u32);
}

// source line 8968
unsafe extern "C" fn reg_update_avoid_ch_ext(mut psoc: *mut wlan_objmgr_psoc, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut pdev: *mut wlan_objmgr_pdev = ((object) as *mut wlan_objmgr_pdev);
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut status: u32 = 0 as u32;
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_update_avoid_ch_ext\0".as_ptr()) as *const u8));
        return;
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_update_avoid_ch_ext\0".as_ptr()) as *const u8));
        return;
    }
    if (*(psoc_priv_obj)).ch_avoid_ext_ind {
        status = reg_process_ch_avoid_freq_ext(psoc, pdev);
        if (((0 as u32)) != (status)) {
            (*(psoc_priv_obj)).ch_avoid_ext_ind = ((0 as i32)) != 0;
        }
    }
    reg_compute_pdev_current_chan_list(pdev_priv_obj);
    status = reg_send_scheduler_msg_sb(psoc, pdev);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel change msg schedule failed\0".as_ptr()) as *const u8), ((b"reg_update_avoid_ch_ext\0".as_ptr()) as *const u8));
    }
}

// source line 9003
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_process_ch_avoid_ext_event(mut psoc: *mut wlan_objmgr_psoc, mut ch_avoid_event: *mut ch_avoid_ind_type) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut range: *mut ch_avoid_freq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_avoid_freq_type);
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_process_ch_avoid_ext_event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((81 as i32)) as u32), ((b"freq range count %d\0".as_ptr()) as *const u8), (*(ch_avoid_event)).ch_avoid_range_cnt);
    qdf_mem_zero((((((&raw mut (*(psoc_priv_obj)).avoid_freq_ext_list)) as *mut ch_avoid_ind_type)) as *mut core::ffi::c_void), (((680u64)) as u32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ch_avoid_event)).ch_avoid_range_cnt))) { break '__kf_loop_1; }
            range = (((((((&raw mut ((*(psoc_priv_obj)).avoid_freq_ext_list).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))) as *mut ch_avoid_freq_type);
            (*(range)).start_freq = ((*((((&raw mut (*(ch_avoid_event)).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))).start_freq;
            (*(range)).end_freq = ((*((((&raw mut (*(ch_avoid_event)).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))).end_freq;
            (*(range)).txpower = ((*((((&raw mut (*(ch_avoid_event)).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))).txpower;
            (*(range)).is_valid_txpower = ((*((((&raw mut (*(ch_avoid_event)).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))).is_valid_txpower;
        }
    }
    ((*(psoc_priv_obj)).avoid_freq_ext_list).restriction_mask = (*(ch_avoid_event)).restriction_mask;
    ((*(psoc_priv_obj)).avoid_freq_ext_list).ch_avoid_range_cnt = (*(ch_avoid_event)).ch_avoid_range_cnt;
    (*(psoc_priv_obj)).ch_avoid_ext_ind = ((1 as i32)) != 0;
    status = wlan_objmgr_psoc_try_get_ref(psoc, (((21 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: error taking psoc ref cnt\0".as_ptr()) as *const u8), ((b"reg_process_ch_avoid_ext_event\0".as_ptr()) as *const u8));
        return status;
    }
    status = wlan_objmgr_iterate_obj_list(psoc, (((1 as i32)) as u32), Some(reg_update_avoid_ch_ext), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((1 as i32)) as u8), (((21 as i32)) as u32));
    wlan_objmgr_psoc_release_ref(psoc, (((21 as i32)) as u32));
    return status;
}

// source line 9058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_check_coex_unsafe_nb_user_prefer(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_check_coex_unsafe_nb_user_prefer\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_priv_obj)).coex_unsafe_chan_nb_user_prefer;
}

// source line 9071
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_check_coex_unsafe_chan_reg_disable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_check_coex_unsafe_chan_reg_disable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_priv_obj)).coex_unsafe_chan_reg_disable;
}

// source line 9205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_chwidth_supported(mut pdev: *mut wlan_objmgr_pdev, mut ch_width: u32, mut is_supported: *mut bool) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut wireless_modes: u64 = 0 as u64;
    let mut num_bws: u8 = 0 as u8;
    let mut idx: u8 = 0 as u8;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_is_chwidth_supported\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(is_supported)) = ((0 as i32)) != 0;
    wireless_modes = (*(pdev_priv_obj)).wireless_modes;
    num_bws = (((8 as u64)) as u8);
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __nv }; }
            if !(((((idx) as i32)) < (((num_bws) as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw const (bw_wireless_modes_pair_map))) as *const bw_wireless_modes_pair)).wrapping_offset((idx) as isize))).ch_width) == (ch_width)) {
                (*(is_supported)) = (!((!((((wireless_modes) & (((*((((&raw const (bw_wireless_modes_pair_map))) as *const bw_wireless_modes_pair)).wrapping_offset((idx) as isize))).wireless_modes))) != 0))));
                break '__kf_loop_1;
            }
        }
    }
    return (0 as u32);
}

// source line 9236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_state_allowed(mut chan_state: u32) -> bool {
    return (!(((((chan_state) == ((((4 as i32)) as u32)))) || (((chan_state) == ((0 as u32)))))));
}

// source line 9243
unsafe extern "C" fn reg_is_freq_idx_enabled_on_cur_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut freq_idx: u32) -> bool {
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    if ((freq_idx) >= ((((102 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    cur_chan_list = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    return (!(reg_is_chan_disabled_and_not_nol(((((cur_chan_list).wrapping_offset((freq_idx) as isize))) as *mut regulatory_channel))));
}

// source line 9258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_min_max_bw_on_cur_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut freq_idx: u32, mut min_bw: *mut u16, mut max_bw: *mut u16) -> u32 {
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_min_max_bw_on_cur_chan_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((freq_idx) >= ((((102 as i32)) as u32))) {
        return (((16 as i32)) as u32);
    }
    cur_chan_list = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    if !(min_bw).is_null() {
        (*(min_bw)) = ((*(cur_chan_list).wrapping_offset((freq_idx) as isize))).min_bw;
    }
    if !(max_bw).is_null() {
        (*(max_bw)) = ((*(cur_chan_list).wrapping_offset((freq_idx) as isize))).max_bw;
    }
    return (0 as u32);
}

// source line 9284
unsafe extern "C" fn reg_get_chan_state_on_cur_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut freq_idx: u32) -> u32 {
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut chan_state: u32 = 0 as u32;
    if ((freq_idx) >= ((((102 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    cur_chan_list = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    chan_state = ((*(cur_chan_list).wrapping_offset((freq_idx) as isize))).state;
    return chan_state;
}

// source line 9301
unsafe extern "C" fn reg_get_chan_state_based_on_nol_flag_cur_chan_list(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut freq_idx: u32) -> u32 {
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut chan_state: u32 = 0 as u32;
    if ((freq_idx) >= ((((102 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    cur_chan_list = (((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel);
    chan_state = ((*(cur_chan_list).wrapping_offset((freq_idx) as isize))).state;
    if (((((((((*(cur_chan_list).wrapping_offset((freq_idx) as isize))).nol_chan) as i32)) != 0) || ((((((*(cur_chan_list).wrapping_offset((freq_idx) as isize))).nol_history) as i32)) != 0))) && (((chan_state) == ((0 as u32))))) {
        chan_state = (((2 as i32)) as u32);
    }
    return chan_state;
}

// source line 9324
#[inline(always)]
unsafe extern "C" fn reg_is_supr_entry_mode_disabled(mut super_chan_ent: *const super_chan_info, mut in_6g_pwr_mode: i32) -> bool {
    return ((((((((*((((&raw const (*(super_chan_ent)).chan_flags_arr)) as *const u32)).wrapping_offset((in_6g_pwr_mode) as isize))) as u64)) & ((1 as u64)))) != 0) && ((((*((((&raw const (*(super_chan_ent)).state_arr)) as *const u32)).wrapping_offset((in_6g_pwr_mode) as isize))) == ((0 as u32)))));
}

// source line 9334
unsafe extern "C" fn reg_is_freq_idx_enabled_on_given_pwr_mode(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut freq_idx: u32, mut in_6g_pwr_mode: i32) -> bool {
    let mut super_chan_ent: *const super_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const super_chan_info);
    let mut status: u32 = 0 as u32;
    if ((freq_idx) >= ((((102 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    if ((freq_idx) < ((((42 as i32)) as u32))) {
        return reg_is_freq_idx_enabled_on_cur_chan_list(pdev_priv_obj, freq_idx);
    }
    status = reg_get_superchan_entry((*(pdev_priv_obj)).pdev_ptr, freq_idx, (((&raw mut (super_chan_ent))) as *mut *const super_chan_info));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"Failed to get super channel entry for freq_idx %d\0".as_ptr()) as *const u8), freq_idx);
        return ((0 as i32)) != 0;
    }
    if ((in_6g_pwr_mode) == (((-1i128) as i32))) {
        in_6g_pwr_mode = (*(super_chan_ent)).best_power_mode;
    }
    return (!(reg_is_supr_entry_mode_disabled(super_chan_ent, in_6g_pwr_mode)));
}

// source line 9368
unsafe extern "C" fn reg_get_min_max_bw_on_given_pwr_mode(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut freq_idx: u32, mut in_6g_pwr_mode: i32, mut min_bw: *mut u16, mut max_bw: *mut u16) -> u32 {
    let mut super_chan_ent: *const super_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const super_chan_info);
    let mut status: u32 = 0 as u32;
    if ((freq_idx) >= ((((102 as i32)) as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((freq_idx) < ((((42 as i32)) as u32))) {
        return reg_get_min_max_bw_on_cur_chan_list((*(pdev_priv_obj)).pdev_ptr, freq_idx, min_bw, max_bw);
    }
    status = reg_get_superchan_entry((*(pdev_priv_obj)).pdev_ptr, freq_idx, (((&raw mut (super_chan_ent))) as *mut *const super_chan_info));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"Failed to get super channel entry for freq_idx %d\0".as_ptr()) as *const u8), freq_idx);
        return (((16 as i32)) as u32);
    }
    if ((in_6g_pwr_mode) == (((-1i128) as i32))) {
        in_6g_pwr_mode = (*(super_chan_ent)).best_power_mode;
    }
    if reg_is_supp_pwr_mode_invalid(in_6g_pwr_mode) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"pwr_type invalid\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if !(min_bw).is_null() {
        (*(min_bw)) = (*((((&raw const (*(super_chan_ent)).min_bw)) as *const u16)).wrapping_offset((in_6g_pwr_mode) as isize));
    }
    if !(max_bw).is_null() {
        (*(max_bw)) = (*((((&raw const (*(super_chan_ent)).max_bw)) as *const u16)).wrapping_offset((in_6g_pwr_mode) as isize));
    }
    return (0 as u32);
}

// source line 9416
unsafe extern "C" fn reg_get_chan_state_on_given_pwr_mode(mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj, mut freq_idx: u32, mut in_6g_pwr_mode: i32) -> u32 {
    let mut super_chan_ent: *const super_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const super_chan_info);
    let mut chan_state: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if ((freq_idx) >= ((((102 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    if ((freq_idx) < ((((42 as i32)) as u32))) {
        return reg_get_chan_state_on_cur_chan_list(pdev_priv_obj, freq_idx);
    }
    status = reg_get_superchan_entry((*(pdev_priv_obj)).pdev_ptr, freq_idx, (((&raw mut (super_chan_ent))) as *mut *const super_chan_info));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"Failed to get super channel entry for freq_idx %d\0".as_ptr()) as *const u8), freq_idx);
        return (((4 as i32)) as u32);
    }
    if ((in_6g_pwr_mode) == (((-1i128) as i32))) {
        in_6g_pwr_mode = (*(super_chan_ent)).best_power_mode;
    }
    if reg_is_supp_pwr_mode_invalid(in_6g_pwr_mode) {
        __qdf_trace_noop((((81 as i32)) as u32), ((b"pwr_type invalid\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    chan_state = (*((((&raw const (*(super_chan_ent)).state_arr)) as *const u32)).wrapping_offset((in_6g_pwr_mode) as isize));
    return chan_state;
}

// source line 9458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_best_6g_pwr_type(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32) -> i32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut freq_idx: u32 = 0 as u32;
    let mut sixg_freq_idx: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_get_best_6g_pwr_type\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (13 as i32);
    }
    freq_idx = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(freq_idx) {
        return (13 as i32);
    }
    sixg_freq_idx = ((reg_convert_enum_to_6g_idx(freq_idx)) as u32);
    if (((((reg_is_chan_enum_invalid(sixg_freq_idx)) as i32)) != 0) || (((sixg_freq_idx) >= ((((60 as i32)) as u32))))) {
        return (13 as i32);
    }
    return ((*((((&raw mut (*(pdev_priv_obj)).super_chan_list)) as *mut super_chan_info)).wrapping_offset((sixg_freq_idx) as isize))).best_power_mode;
}

// source line 9483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_6g_ap_type_invalid(mut ap_pwr_type: u32) -> bool {
    return ((((ap_pwr_type) < ((0 as u32)))) || (((ap_pwr_type) > ((((3 as i32)) as u32)))));
}

// source line 9498
unsafe extern "C" fn reg_conv_6g_ap_type_to_addn_supported_6g_pwr_types(mut ap_pwr_type: u32) -> i32 {
    if ((ap_pwr_type) == ((((3 as i32)) as u32))) {
        return (10 as i32);
    }
    return (13 as i32);
}

// source line 9516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_conv_6g_ap_type_to_supported_6g_pwr_types(mut ap_pwr_type: u32) -> i32 {
    static reg_enum_conv: [i32; 3] = unsafe { { let mut __init: [i32; 3] = core::mem::zeroed();
__init[0] = (1 as i32);
__init[1] = (2 as i32);
__init[2] = (3 as i32);
__init } };
    let mut additional_pwr_mode: i32 = 0 as i32;
    if reg_is_6g_ap_type_invalid(ap_pwr_type) {
        return (13 as i32);
    }
    additional_pwr_mode = reg_conv_6g_ap_type_to_addn_supported_6g_pwr_types(ap_pwr_type);
    if ((additional_pwr_mode) != ((13 as i32))) {
        return additional_pwr_mode;
    }
    return (*((((&raw const (reg_enum_conv))) as *const i32)).wrapping_offset((ap_pwr_type) as isize));
}

// source line 9573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_freq_enabled(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut in_6g_pwr_mode: i32) -> bool {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut freq_idx: u32 = 0 as u32;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_is_freq_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    freq_idx = reg_get_chan_enum_for_freq(freq);
    if reg_is_chan_enum_invalid(freq_idx) {
        return ((0 as i32)) != 0;
    }
    return reg_is_freq_idx_enabled(pdev, freq_idx, in_6g_pwr_mode);
}

// source line 9595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_is_freq_idx_enabled(mut pdev: *mut wlan_objmgr_pdev, mut freq_idx: u32, mut in_6g_pwr_mode: i32) -> bool {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_is_freq_idx_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((freq_idx) < ((((42 as i32)) as u32))) {
        return reg_is_freq_idx_enabled_on_cur_chan_list(pdev_priv_obj, freq_idx);
    }
    match ((in_6g_pwr_mode) as i128) {
        0 => '__kf_sw_1: {
            return reg_is_freq_idx_enabled_on_cur_chan_list(pdev_priv_obj, freq_idx);
        },
        _ => '__kf_sw_1: {
            return reg_is_freq_idx_enabled_on_given_pwr_mode(pdev_priv_obj, freq_idx, in_6g_pwr_mode);
        },
    }
    false
}

// source line 9626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_min_max_bw_reg_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut freq_idx: u32, mut in_6g_pwr_mode: i32, mut min_bw: *mut u16, mut max_bw: *mut u16) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_min_max_bw_reg_chan_list\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((freq_idx) < ((((42 as i32)) as u32))) {
        return reg_get_min_max_bw_on_cur_chan_list(pdev, freq_idx, min_bw, max_bw);
    }
    match ((in_6g_pwr_mode) as i128) {
        0 => '__kf_sw_1: {
            return reg_get_min_max_bw_on_cur_chan_list(pdev, freq_idx, min_bw, max_bw);
        },
        _ => '__kf_sw_1: {
            return reg_get_min_max_bw_on_given_pwr_mode(pdev_priv_obj, freq_idx, in_6g_pwr_mode, min_bw, max_bw);
        },
    }
    0 as u32
}

// source line 9664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_chan_state(mut pdev: *mut wlan_objmgr_pdev, mut freq_idx: u32, mut in_6g_pwr_mode: i32, mut treat_nol_chan_as_disabled: bool) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_chan_state\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((freq_idx) < ((((42 as i32)) as u32))) {
        if treat_nol_chan_as_disabled {
            return reg_get_chan_state_on_cur_chan_list(pdev_priv_obj, freq_idx);
        } else {
            return reg_get_chan_state_based_on_nol_flag_cur_chan_list(pdev_priv_obj, freq_idx);
        }
    }
    match ((in_6g_pwr_mode) as i128) {
        0 => '__kf_sw_1: {
            return reg_get_chan_state_on_cur_chan_list(pdev_priv_obj, freq_idx);
        },
        _ => '__kf_sw_1: {
            return reg_get_chan_state_on_given_pwr_mode(pdev_priv_obj, freq_idx, in_6g_pwr_mode);
        },
    }
    0 as u32
}

// source line 9704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_find_chwidth_from_bw(mut bw: u16) -> u32 {
    match ((((bw) as i32)) as i128) {
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        20 => '__kf_sw_1: {
            return (0 as u32);
        },
        40 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        80 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        160 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        320 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 9748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_thresh_priority_freq(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg pdev private obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_thresh_priority_freq\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(pdev_priv_obj)).reg_6g_thresh_priority_freq;
}

// source line 9774
unsafe extern "C" fn reg_get_eirp_from_psd_and_reg_max_eirp(mut pdev: *mut wlan_objmgr_pdev, mut mas_chan_list: *mut regulatory_channel, mut freq: u32, mut bw: u16, mut reg_eirp_pwr: *mut i16) {
    let mut eirp_from_psd: i16 = (0 as i16);
    let mut psd: i16 = (0 as i16);
    reg_get_6g_chan_psd_eirp_power(freq, mas_chan_list, (((&raw mut (psd))) as *mut i16));
    reg_psd_2_eirp(pdev, psd, bw, (((&raw mut (eirp_from_psd))) as *mut i16));
    (*(reg_eirp_pwr)) = (((if (((((*(reg_eirp_pwr))) as i32)) < (((eirp_from_psd) as i32))) { (((*(reg_eirp_pwr))) as i32) } else { ((eirp_from_psd) as i32) })) as i16);
}

// source line 9800
unsafe extern "C" fn reg_get_mas_chan_list_for_lookup(mut pdev: *mut wlan_objmgr_pdev, mut master_chan_list: *mut *mut regulatory_channel, mut ap_pwr_type: u32, mut is_client_list_lookup_needed: bool, mut client_type: u32) {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_mas_chan_list_for_lookup\0".as_ptr()) as *const u8));
        return;
    }
    if ((client_type) > ((((2 as i32)) as u32))) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid client type\0".as_ptr()) as *const u8), ((b"reg_get_mas_chan_list_for_lookup\0".as_ptr()) as *const u8));
        return;
    }
    if is_client_list_lookup_needed {
        (*(master_chan_list)) = (((((((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_client)) as *mut [[regulatory_channel; 60]; 2])).wrapping_offset((ap_pwr_type) as isize))) as *mut [regulatory_channel; 60])).wrapping_offset((client_type) as isize))) as *mut regulatory_channel);
    } else {
        (*(master_chan_list)) = (((((((&raw mut (*(pdev_priv_obj)).mas_chan_list_6g_ap)) as *mut [regulatory_channel; 60])).wrapping_offset((ap_pwr_type) as isize))) as *mut regulatory_channel);
    }
}

// source line 9853
#[inline(always)]
unsafe extern "C" fn reg_is_chan_punc(mut in_punc_pattern: u16, mut bw: u16) -> bool {
    return ((0 as i32)) != 0;
}

// source line 9876
unsafe extern "C" fn reg_get_eirp_from_mas_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut bw: u16, mut in_punc_pattern: u16, mut ap_pwr_type: u32, mut is_client_list_lookup_needed: bool, mut client_type: u32, mut is_twice_power: bool) -> i16 {
    let mut is_psd: bool = false;
    let mut master_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut txpower: i16 = (0 as i16);
    let mut non_punc_bw: u16 = bw;
    reg_get_mas_chan_list_for_lookup(pdev, (((&raw mut (master_chan_list))) as *mut *mut regulatory_channel), ap_pwr_type, is_client_list_lookup_needed, client_type);
    if (!(!(master_chan_list).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: master_chan_list is NULL\0".as_ptr()) as *const u8), ((b"reg_get_eirp_from_mas_chan_list\0".as_ptr()) as *const u8));
        return (0 as i16);
    }
    is_psd = reg_is_6g_psd_power(pdev);
    reg_find_txpower_from_6g_list(freq, master_chan_list, (((&raw mut (txpower))) as *mut i16));
    if reg_is_chan_punc(in_punc_pattern, bw) {
        non_punc_bw = reg_find_non_punctured_bw(bw, in_punc_pattern);
    }
    if is_psd {
        reg_get_eirp_from_psd_and_reg_max_eirp(pdev, master_chan_list, freq, non_punc_bw, (((&raw mut (txpower))) as *mut i16));
    }
    if is_twice_power {
        return ((((((txpower) as i32)).wrapping_mul((2 as i32)))) as i16);
    }
    return txpower;
}

// source line 9913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_compute_6g_center_freq_from_cfi(mut ieee_6g_cfi: u8) -> u32 {
    return (((((5950 as i32)).wrapping_add(((((ieee_6g_cfi) as i32)).wrapping_mul((5 as i32)))))) as u32);
}

// source line 10308
unsafe extern "C" fn reg_get_sp_eirp(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut cen320: u32, mut bw: u16, mut in_punc_pattern: u16, mut is_client_list_lookup_needed: bool, mut client_type: u32, mut is_twice_power: bool) -> i8 {
    return ((reg_get_eirp_from_mas_chan_list(pdev, freq, bw, in_punc_pattern, (((1 as i32)) as u32), is_client_list_lookup_needed, client_type, is_twice_power)) as i8);
}

// source line 10334
unsafe extern "C" fn reg_get_best_pwr_mode_from_eirp_list(mut eirp_list: *mut i16, mut size: u8) -> u32 {
    let mut max: i8 = (0 as i8);
    let mut i: u8 = 0 as u8;
    let mut best_pwr_mode: u32 = (((4 as i32)) as u32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((size) as i32)))) { break '__kf_loop_1; }
            if (!(((*(eirp_list).wrapping_offset((i) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            if (((((*(eirp_list).wrapping_offset((i) as isize))) as i32)) > (((max) as i32))) {
                max = (((*(eirp_list).wrapping_offset((i) as isize))) as i8);
                best_pwr_mode = ((i) as u32);
            }
        }
    }
    return best_pwr_mode;
}

// source line 10358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_eirp_pwr(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut cen320: u32, mut bw: u16, mut ap_pwr_type: u32, mut in_punc_pattern: u16, mut is_client_list_lookup_needed: bool, mut client_type: u32, mut is_twice_power: bool) -> i16 {
    if ((ap_pwr_type) == ((((1 as i32)) as u32))) {
        return ((reg_get_sp_eirp(pdev, freq, cen320, bw, in_punc_pattern, is_client_list_lookup_needed, client_type, is_twice_power)) as i16);
    }
    return reg_get_eirp_from_mas_chan_list(pdev, freq, bw, in_punc_pattern, ap_pwr_type, is_client_list_lookup_needed, client_type, is_twice_power);
}

// source line 10491
#[inline(always)]
unsafe extern "C" fn reg_handle_invalid_best_power_mode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut cen320: u32, mut bw: u16, mut best_pwr_mode: *mut u32, mut eirp_list: *mut i16, mut in_punc_pattern: u16) {
}

// source line 10502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_best_pwr_mode(mut pdev: *mut wlan_objmgr_pdev, mut freq: u32, mut cen320: u32, mut bw: u16, mut in_punc_pattern: u16) -> u32 {
    let mut eirp_list: [i16; 4] = core::mem::zeroed::<[i16; 4]>();
    let mut ap_pwr_type: u32 = 0 as u32;
    let mut best_pwr_mode: u32 = 0 as u32;
    {
        ap_pwr_type = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ap_pwr_type; let __nv = (__old).wrapping_add(1); ap_pwr_type = __nv; __old }; }
            if !(((ap_pwr_type) <= ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            (*((((&raw mut (eirp_list))) as *mut i16)).wrapping_offset((ap_pwr_type) as isize)) = reg_get_eirp_pwr(pdev, freq, cen320, bw, ap_pwr_type, in_punc_pattern, ((0 as i32)) != 0, (((2 as i32)) as u32), ((0 as i32)) != 0);
        }
    }
    best_pwr_mode = reg_get_best_pwr_mode_from_eirp_list((((&raw mut (eirp_list))) as *mut i16), (((4 as i32)) as u8));
    if ((best_pwr_mode) != ((((4 as i32)) as u32))) {
        return best_pwr_mode;
    }
    reg_handle_invalid_best_power_mode(pdev, freq, cen320, bw, (((&raw mut (best_pwr_mode))) as *mut u32), (((&raw mut (eirp_list))) as *mut i16), in_punc_pattern);
    return best_pwr_mode;
}

// source line 10534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_get_regd_rules(mut pdev: *mut wlan_objmgr_pdev, mut reg_rules: *mut reg_rule_info) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"reg_get_regd_rules\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev priv obj is NULL\0".as_ptr()) as *const u8), ((b"reg_get_regd_rules\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(pdev_priv_obj)).reg_rules_lock)) as *mut qdf_spinlock), ((b"reg_get_regd_rules\0".as_ptr()) as *const u8));
    qdf_mem_copy(((reg_rules) as *mut core::ffi::c_void), (((((&raw mut (*(pdev_priv_obj)).reg_rules)) as *mut reg_rule_info)) as *const core::ffi::c_void), (((720u64)) as u32));
    qdf_spin_unlock_bh((((&raw mut (*(pdev_priv_obj)).reg_rules_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 10588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_display_super_chan_list(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut pdev_priv_obj: *mut wlan_regulatory_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_pdev_priv_obj);
    let mut super_chan_list: *mut super_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut super_chan_info);
    let mut i: u8 = 0 as u8;
    pdev_priv_obj = reg_get_pdev_obj(pdev);
    if (!(!(pdev_priv_obj).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev reg component is NULL\0".as_ptr()) as *const u8), ((b"reg_display_super_chan_list\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (((16 as i32)) as u32);
    }
    super_chan_list = (((&raw mut (*(pdev_priv_obj)).super_chan_list)) as *mut super_chan_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((60 as i32)))) { break '__kf_loop_1; }
            let mut chan_info: *mut super_chan_info = ((((super_chan_list).wrapping_offset((i) as isize))) as *mut super_chan_info);
            let mut cur_chan_list: regulatory_channel = (*((((&raw mut (*(pdev_priv_obj)).cur_chan_list)) as *mut regulatory_channel)).wrapping_offset(((((42 as i32)).wrapping_add(((i) as i32)))) as isize));
            let mut j: u8 = 0 as u8;
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Freq = %d\tPower types = 0x%x\tBest power mode = 0x%x\n\0".as_ptr()) as *const u8), ((b"reg_display_super_chan_list\0".as_ptr()) as *const u8), (cur_chan_list).center_freq, (((*(chan_info)).power_types) as i32), (*(chan_info)).best_power_mode);
            {
                j = (((1 as i32)) as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((13 as i32)))) { break '__kf_loop_2; }
                    let mut afc_not_done_bit: bool = ((((((*((((&raw mut (*(chan_info)).chan_flags_arr)) as *mut u32)).wrapping_offset((j) as isize))) as u64)) & ((65536 as u64)))) != 0;
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Power mode = %d\tPSD flag = %d\tPSD power = %d\tEIRP power = %d\tChan flags = 0x%x\tChannel state = %d\tMin bw = %d\tMax bw = %d\tAFC_NOT_DONE = %d\n\0".as_ptr()) as *const u8), ((b"reg_display_super_chan_list\0".as_ptr()) as *const u8), ((j) as i32), ((((*((((&raw mut (*(chan_info)).reg_chan_pwr)) as *mut psd_val)).wrapping_offset((j) as isize))).psd_flag) as i32), ((((*((((&raw mut (*(chan_info)).reg_chan_pwr)) as *mut psd_val)).wrapping_offset((j) as isize))).psd_eirp) as i32), ((*((((&raw mut (*(chan_info)).reg_chan_pwr)) as *mut psd_val)).wrapping_offset((j) as isize))).tx_power, (*((((&raw mut (*(chan_info)).chan_flags_arr)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(chan_info)).state_arr)) as *mut u32)).wrapping_offset((j) as isize)), (((*((((&raw mut (*(chan_info)).min_bw)) as *mut u16)).wrapping_offset((j) as isize))) as i32), (((*((((&raw mut (*(chan_info)).max_bw)) as *mut u16)).wrapping_offset((j) as isize))) as i32), ((afc_not_done_bit) as i32));
                }
            }
        }
    }
    return (0 as u32);
}

// source line 10807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_process_r2p_table_update_response(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u32) -> u32 {
    let mut reg_tx_ops: *mut wlan_lmac_if_reg_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_reg_tx_ops);
    let mut status: u32 = (((16 as i32)) as u32);
    reg_tx_ops = reg_get_psoc_tx_ops(psoc);
    if ((*(reg_tx_ops)).end_r2p_table_update_wait).is_some() {
        status = (((*(reg_tx_ops)).end_r2p_table_update_wait).unwrap_unchecked())(psoc, pdev_id);
    }
    return status;
}

// source line 10847
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reg_find_non_punctured_bw(mut bw: u16, mut in_punc_pattern: u16) -> u16 {
    let mut num_punc_bw: u8 = (0 as u8);
    '__kf_loop_1: while (in_punc_pattern) != 0 {
        if (((((in_punc_pattern) as i32)) & ((1 as i32)))) != 0 {
            { let __old = num_punc_bw; let __nv = (__old).wrapping_add(1); num_punc_bw = __nv; __nv };
        }
        { let __old = in_punc_pattern; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u16); in_punc_pattern = __nv; __nv };
    }
    if ((((bw) as i32)) <= (((((num_punc_bw) as i32)).wrapping_mul((20 as i32))))) {
        return (0 as u16);
    }
    return ((((((bw) as i32)).wrapping_sub(((((num_punc_bw) as i32)).wrapping_mul((20 as i32)))))) as u16);
}

