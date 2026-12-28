// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_stats
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_stats.c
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
    pub static supported_data_rate: [index_data_rate_type; 14] = unsafe { { let mut __init: [index_data_rate_type; 14] = core::mem::zeroed();
__init[0].beacon_rate_index = (((2 as i32)) as u8);
__init[0].supported_rate[0] = (((10 as i32)) as u16);
__init[0].supported_rate[1] = (((10 as i32)) as u16);
__init[0].supported_rate[2] = (((10 as i32)) as u16);
__init[0].supported_rate[3] = (0 as u16);
__init[1].beacon_rate_index = (((4 as i32)) as u8);
__init[1].supported_rate[0] = (((20 as i32)) as u16);
__init[1].supported_rate[1] = (((20 as i32)) as u16);
__init[1].supported_rate[2] = (((10 as i32)) as u16);
__init[1].supported_rate[3] = (0 as u16);
__init[2].beacon_rate_index = (((11 as i32)) as u8);
__init[2].supported_rate[0] = (((55 as i32)) as u16);
__init[2].supported_rate[1] = (((20 as i32)) as u16);
__init[2].supported_rate[2] = (((10 as i32)) as u16);
__init[2].supported_rate[3] = (0 as u16);
__init[3].beacon_rate_index = (((12 as i32)) as u8);
__init[3].supported_rate[0] = (((60 as i32)) as u16);
__init[3].supported_rate[1] = (((55 as i32)) as u16);
__init[3].supported_rate[2] = (((20 as i32)) as u16);
__init[3].supported_rate[3] = (0 as u16);
__init[4].beacon_rate_index = (((18 as i32)) as u8);
__init[4].supported_rate[0] = (((90 as i32)) as u16);
__init[4].supported_rate[1] = (((55 as i32)) as u16);
__init[4].supported_rate[2] = (((20 as i32)) as u16);
__init[4].supported_rate[3] = (0 as u16);
__init[5].beacon_rate_index = (((22 as i32)) as u8);
__init[5].supported_rate[0] = (((110 as i32)) as u16);
__init[5].supported_rate[1] = (((55 as i32)) as u16);
__init[5].supported_rate[2] = (((20 as i32)) as u16);
__init[5].supported_rate[3] = (0 as u16);
__init[6].beacon_rate_index = (((24 as i32)) as u8);
__init[6].supported_rate[0] = (((120 as i32)) as u16);
__init[6].supported_rate[1] = (((90 as i32)) as u16);
__init[6].supported_rate[2] = (((60 as i32)) as u16);
__init[6].supported_rate[3] = (0 as u16);
__init[7].beacon_rate_index = (((36 as i32)) as u8);
__init[7].supported_rate[0] = (((180 as i32)) as u16);
__init[7].supported_rate[1] = (((120 as i32)) as u16);
__init[7].supported_rate[2] = (((60 as i32)) as u16);
__init[7].supported_rate[3] = (0 as u16);
__init[8].beacon_rate_index = (((44 as i32)) as u8);
__init[8].supported_rate[0] = (((220 as i32)) as u16);
__init[8].supported_rate[1] = (((180 as i32)) as u16);
__init[8].supported_rate[2] = (((60 as i32)) as u16);
__init[8].supported_rate[3] = (0 as u16);
__init[9].beacon_rate_index = (((48 as i32)) as u8);
__init[9].supported_rate[0] = (((240 as i32)) as u16);
__init[9].supported_rate[1] = (((180 as i32)) as u16);
__init[9].supported_rate[2] = (((90 as i32)) as u16);
__init[9].supported_rate[3] = (0 as u16);
__init[10].beacon_rate_index = (((66 as i32)) as u8);
__init[10].supported_rate[0] = (((330 as i32)) as u16);
__init[10].supported_rate[1] = (((180 as i32)) as u16);
__init[10].supported_rate[2] = (((90 as i32)) as u16);
__init[10].supported_rate[3] = (0 as u16);
__init[11].beacon_rate_index = (((72 as i32)) as u8);
__init[11].supported_rate[0] = (((360 as i32)) as u16);
__init[11].supported_rate[1] = (((240 as i32)) as u16);
__init[11].supported_rate[2] = (((90 as i32)) as u16);
__init[11].supported_rate[3] = (0 as u16);
__init[12].beacon_rate_index = (((96 as i32)) as u8);
__init[12].supported_rate[0] = (((480 as i32)) as u16);
__init[12].supported_rate[1] = (((240 as i32)) as u16);
__init[12].supported_rate[2] = (((120 as i32)) as u16);
__init[12].supported_rate[3] = (0 as u16);
__init[13].beacon_rate_index = (((108 as i32)) as u8);
__init[13].supported_rate[0] = (((540 as i32)) as u16);
__init[13].supported_rate[1] = (((240 as i32)) as u16);
__init[13].supported_rate[2] = (((120 as i32)) as u16);
__init[13].supported_rate[3] = (0 as u16);
__init } };
    pub static supported_mcs_rate_nss1: [index_data_rate_type; 8] = unsafe { { let mut __init: [index_data_rate_type; 8] = core::mem::zeroed();
__init[0].beacon_rate_index = (0 as u8);
__init[0].supported_rate[0] = (((65 as i32)) as u16);
__init[0].supported_rate[1] = (((135 as i32)) as u16);
__init[0].supported_rate[2] = (((72 as i32)) as u16);
__init[0].supported_rate[3] = (((150 as i32)) as u16);
__init[1].beacon_rate_index = (((1 as i32)) as u8);
__init[1].supported_rate[0] = (((130 as i32)) as u16);
__init[1].supported_rate[1] = (((270 as i32)) as u16);
__init[1].supported_rate[2] = (((144 as i32)) as u16);
__init[1].supported_rate[3] = (((300 as i32)) as u16);
__init[2].beacon_rate_index = (((2 as i32)) as u8);
__init[2].supported_rate[0] = (((195 as i32)) as u16);
__init[2].supported_rate[1] = (((405 as i32)) as u16);
__init[2].supported_rate[2] = (((217 as i32)) as u16);
__init[2].supported_rate[3] = (((450 as i32)) as u16);
__init[3].beacon_rate_index = (((3 as i32)) as u8);
__init[3].supported_rate[0] = (((260 as i32)) as u16);
__init[3].supported_rate[1] = (((540 as i32)) as u16);
__init[3].supported_rate[2] = (((289 as i32)) as u16);
__init[3].supported_rate[3] = (((600 as i32)) as u16);
__init[4].beacon_rate_index = (((4 as i32)) as u8);
__init[4].supported_rate[0] = (((390 as i32)) as u16);
__init[4].supported_rate[1] = (((810 as i32)) as u16);
__init[4].supported_rate[2] = (((433 as i32)) as u16);
__init[4].supported_rate[3] = (((900 as i32)) as u16);
__init[5].beacon_rate_index = (((5 as i32)) as u8);
__init[5].supported_rate[0] = (((520 as i32)) as u16);
__init[5].supported_rate[1] = (((1080 as i32)) as u16);
__init[5].supported_rate[2] = (((578 as i32)) as u16);
__init[5].supported_rate[3] = (((1200 as i32)) as u16);
__init[6].beacon_rate_index = (((6 as i32)) as u8);
__init[6].supported_rate[0] = (((585 as i32)) as u16);
__init[6].supported_rate[1] = (((1215 as i32)) as u16);
__init[6].supported_rate[2] = (((650 as i32)) as u16);
__init[6].supported_rate[3] = (((1350 as i32)) as u16);
__init[7].beacon_rate_index = (((7 as i32)) as u8);
__init[7].supported_rate[0] = (((650 as i32)) as u16);
__init[7].supported_rate[1] = (((1350 as i32)) as u16);
__init[7].supported_rate[2] = (((722 as i32)) as u16);
__init[7].supported_rate[3] = (((1500 as i32)) as u16);
__init } };
    pub static supported_mcs_rate_nss2: [index_data_rate_type; 8] = unsafe { { let mut __init: [index_data_rate_type; 8] = core::mem::zeroed();
__init[0].beacon_rate_index = (0 as u8);
__init[0].supported_rate[0] = (((130 as i32)) as u16);
__init[0].supported_rate[1] = (((270 as i32)) as u16);
__init[0].supported_rate[2] = (((144 as i32)) as u16);
__init[0].supported_rate[3] = (((300 as i32)) as u16);
__init[1].beacon_rate_index = (((1 as i32)) as u8);
__init[1].supported_rate[0] = (((260 as i32)) as u16);
__init[1].supported_rate[1] = (((540 as i32)) as u16);
__init[1].supported_rate[2] = (((289 as i32)) as u16);
__init[1].supported_rate[3] = (((600 as i32)) as u16);
__init[2].beacon_rate_index = (((2 as i32)) as u8);
__init[2].supported_rate[0] = (((390 as i32)) as u16);
__init[2].supported_rate[1] = (((810 as i32)) as u16);
__init[2].supported_rate[2] = (((433 as i32)) as u16);
__init[2].supported_rate[3] = (((900 as i32)) as u16);
__init[3].beacon_rate_index = (((3 as i32)) as u8);
__init[3].supported_rate[0] = (((520 as i32)) as u16);
__init[3].supported_rate[1] = (((1080 as i32)) as u16);
__init[3].supported_rate[2] = (((578 as i32)) as u16);
__init[3].supported_rate[3] = (((1200 as i32)) as u16);
__init[4].beacon_rate_index = (((4 as i32)) as u8);
__init[4].supported_rate[0] = (((780 as i32)) as u16);
__init[4].supported_rate[1] = (((1620 as i32)) as u16);
__init[4].supported_rate[2] = (((867 as i32)) as u16);
__init[4].supported_rate[3] = (((1800 as i32)) as u16);
__init[5].beacon_rate_index = (((5 as i32)) as u8);
__init[5].supported_rate[0] = (((1040 as i32)) as u16);
__init[5].supported_rate[1] = (((2160 as i32)) as u16);
__init[5].supported_rate[2] = (((1156 as i32)) as u16);
__init[5].supported_rate[3] = (((2400 as i32)) as u16);
__init[6].beacon_rate_index = (((6 as i32)) as u8);
__init[6].supported_rate[0] = (((1170 as i32)) as u16);
__init[6].supported_rate[1] = (((2430 as i32)) as u16);
__init[6].supported_rate[2] = (((1300 as i32)) as u16);
__init[6].supported_rate[3] = (((2700 as i32)) as u16);
__init[7].beacon_rate_index = (((7 as i32)) as u8);
__init[7].supported_rate[0] = (((1300 as i32)) as u16);
__init[7].supported_rate[1] = (((2700 as i32)) as u16);
__init[7].supported_rate[2] = (((1444 as i32)) as u16);
__init[7].supported_rate[3] = (((3000 as i32)) as u16);
__init } };
    pub static supported_vht_mcs_rate_nss1: [index_vht_data_rate_type; 12] = unsafe { { let mut __init: [index_vht_data_rate_type; 12] = core::mem::zeroed();
__init[0].beacon_rate_index = (0 as u8);
__init[0].supported_VHT80_rate[0] = (((293 as i32)) as u16);
__init[0].supported_VHT80_rate[1] = (((325 as i32)) as u16);
__init[0].supported_VHT40_rate[0] = (((135 as i32)) as u16);
__init[0].supported_VHT40_rate[1] = (((150 as i32)) as u16);
__init[0].supported_VHT20_rate[0] = (((65 as i32)) as u16);
__init[0].supported_VHT20_rate[1] = (((72 as i32)) as u16);
__init[1].beacon_rate_index = (((1 as i32)) as u8);
__init[1].supported_VHT80_rate[0] = (((585 as i32)) as u16);
__init[1].supported_VHT80_rate[1] = (((650 as i32)) as u16);
__init[1].supported_VHT40_rate[0] = (((270 as i32)) as u16);
__init[1].supported_VHT40_rate[1] = (((300 as i32)) as u16);
__init[1].supported_VHT20_rate[0] = (((130 as i32)) as u16);
__init[1].supported_VHT20_rate[1] = (((144 as i32)) as u16);
__init[2].beacon_rate_index = (((2 as i32)) as u8);
__init[2].supported_VHT80_rate[0] = (((878 as i32)) as u16);
__init[2].supported_VHT80_rate[1] = (((975 as i32)) as u16);
__init[2].supported_VHT40_rate[0] = (((405 as i32)) as u16);
__init[2].supported_VHT40_rate[1] = (((450 as i32)) as u16);
__init[2].supported_VHT20_rate[0] = (((195 as i32)) as u16);
__init[2].supported_VHT20_rate[1] = (((217 as i32)) as u16);
__init[3].beacon_rate_index = (((3 as i32)) as u8);
__init[3].supported_VHT80_rate[0] = (((1170 as i32)) as u16);
__init[3].supported_VHT80_rate[1] = (((1300 as i32)) as u16);
__init[3].supported_VHT40_rate[0] = (((540 as i32)) as u16);
__init[3].supported_VHT40_rate[1] = (((600 as i32)) as u16);
__init[3].supported_VHT20_rate[0] = (((260 as i32)) as u16);
__init[3].supported_VHT20_rate[1] = (((289 as i32)) as u16);
__init[4].beacon_rate_index = (((4 as i32)) as u8);
__init[4].supported_VHT80_rate[0] = (((1755 as i32)) as u16);
__init[4].supported_VHT80_rate[1] = (((1950 as i32)) as u16);
__init[4].supported_VHT40_rate[0] = (((810 as i32)) as u16);
__init[4].supported_VHT40_rate[1] = (((900 as i32)) as u16);
__init[4].supported_VHT20_rate[0] = (((390 as i32)) as u16);
__init[4].supported_VHT20_rate[1] = (((433 as i32)) as u16);
__init[5].beacon_rate_index = (((5 as i32)) as u8);
__init[5].supported_VHT80_rate[0] = (((2340 as i32)) as u16);
__init[5].supported_VHT80_rate[1] = (((2600 as i32)) as u16);
__init[5].supported_VHT40_rate[0] = (((1080 as i32)) as u16);
__init[5].supported_VHT40_rate[1] = (((1200 as i32)) as u16);
__init[5].supported_VHT20_rate[0] = (((520 as i32)) as u16);
__init[5].supported_VHT20_rate[1] = (((578 as i32)) as u16);
__init[6].beacon_rate_index = (((6 as i32)) as u8);
__init[6].supported_VHT80_rate[0] = (((2633 as i32)) as u16);
__init[6].supported_VHT80_rate[1] = (((2925 as i32)) as u16);
__init[6].supported_VHT40_rate[0] = (((1215 as i32)) as u16);
__init[6].supported_VHT40_rate[1] = (((1350 as i32)) as u16);
__init[6].supported_VHT20_rate[0] = (((585 as i32)) as u16);
__init[6].supported_VHT20_rate[1] = (((650 as i32)) as u16);
__init[7].beacon_rate_index = (((7 as i32)) as u8);
__init[7].supported_VHT80_rate[0] = (((2925 as i32)) as u16);
__init[7].supported_VHT80_rate[1] = (((3250 as i32)) as u16);
__init[7].supported_VHT40_rate[0] = (((1350 as i32)) as u16);
__init[7].supported_VHT40_rate[1] = (((1500 as i32)) as u16);
__init[7].supported_VHT20_rate[0] = (((650 as i32)) as u16);
__init[7].supported_VHT20_rate[1] = (((722 as i32)) as u16);
__init[8].beacon_rate_index = (((8 as i32)) as u8);
__init[8].supported_VHT80_rate[0] = (((3510 as i32)) as u16);
__init[8].supported_VHT80_rate[1] = (((3900 as i32)) as u16);
__init[8].supported_VHT40_rate[0] = (((1620 as i32)) as u16);
__init[8].supported_VHT40_rate[1] = (((1800 as i32)) as u16);
__init[8].supported_VHT20_rate[0] = (((780 as i32)) as u16);
__init[8].supported_VHT20_rate[1] = (((867 as i32)) as u16);
__init[9].beacon_rate_index = (((9 as i32)) as u8);
__init[9].supported_VHT80_rate[0] = (((3900 as i32)) as u16);
__init[9].supported_VHT80_rate[1] = (((4333 as i32)) as u16);
__init[9].supported_VHT40_rate[0] = (((1800 as i32)) as u16);
__init[9].supported_VHT40_rate[1] = (((2000 as i32)) as u16);
__init[9].supported_VHT20_rate[0] = (((780 as i32)) as u16);
__init[9].supported_VHT20_rate[1] = (((867 as i32)) as u16);
__init[10].beacon_rate_index = (((10 as i32)) as u8);
__init[10].supported_VHT80_rate[0] = (((4388 as i32)) as u16);
__init[10].supported_VHT80_rate[1] = (((4875 as i32)) as u16);
__init[10].supported_VHT40_rate[0] = (((2025 as i32)) as u16);
__init[10].supported_VHT40_rate[1] = (((2250 as i32)) as u16);
__init[10].supported_VHT20_rate[0] = (((975 as i32)) as u16);
__init[10].supported_VHT20_rate[1] = (((1083 as i32)) as u16);
__init[11].beacon_rate_index = (((11 as i32)) as u8);
__init[11].supported_VHT80_rate[0] = (((4875 as i32)) as u16);
__init[11].supported_VHT80_rate[1] = (((5417 as i32)) as u16);
__init[11].supported_VHT40_rate[0] = (((2250 as i32)) as u16);
__init[11].supported_VHT40_rate[1] = (((2500 as i32)) as u16);
__init[11].supported_VHT20_rate[0] = (((1083 as i32)) as u16);
__init[11].supported_VHT20_rate[1] = (((1203 as i32)) as u16);
__init } };
    pub static supported_vht_mcs_rate_nss2: [index_vht_data_rate_type; 12] = unsafe { { let mut __init: [index_vht_data_rate_type; 12] = core::mem::zeroed();
__init[0].beacon_rate_index = (0 as u8);
__init[0].supported_VHT80_rate[0] = (((585 as i32)) as u16);
__init[0].supported_VHT80_rate[1] = (((650 as i32)) as u16);
__init[0].supported_VHT40_rate[0] = (((270 as i32)) as u16);
__init[0].supported_VHT40_rate[1] = (((300 as i32)) as u16);
__init[0].supported_VHT20_rate[0] = (((130 as i32)) as u16);
__init[0].supported_VHT20_rate[1] = (((144 as i32)) as u16);
__init[1].beacon_rate_index = (((1 as i32)) as u8);
__init[1].supported_VHT80_rate[0] = (((1170 as i32)) as u16);
__init[1].supported_VHT80_rate[1] = (((1300 as i32)) as u16);
__init[1].supported_VHT40_rate[0] = (((540 as i32)) as u16);
__init[1].supported_VHT40_rate[1] = (((600 as i32)) as u16);
__init[1].supported_VHT20_rate[0] = (((260 as i32)) as u16);
__init[1].supported_VHT20_rate[1] = (((289 as i32)) as u16);
__init[2].beacon_rate_index = (((2 as i32)) as u8);
__init[2].supported_VHT80_rate[0] = (((1755 as i32)) as u16);
__init[2].supported_VHT80_rate[1] = (((1950 as i32)) as u16);
__init[2].supported_VHT40_rate[0] = (((810 as i32)) as u16);
__init[2].supported_VHT40_rate[1] = (((900 as i32)) as u16);
__init[2].supported_VHT20_rate[0] = (((390 as i32)) as u16);
__init[2].supported_VHT20_rate[1] = (((433 as i32)) as u16);
__init[3].beacon_rate_index = (((3 as i32)) as u8);
__init[3].supported_VHT80_rate[0] = (((2340 as i32)) as u16);
__init[3].supported_VHT80_rate[1] = (((2600 as i32)) as u16);
__init[3].supported_VHT40_rate[0] = (((1080 as i32)) as u16);
__init[3].supported_VHT40_rate[1] = (((1200 as i32)) as u16);
__init[3].supported_VHT20_rate[0] = (((520 as i32)) as u16);
__init[3].supported_VHT20_rate[1] = (((578 as i32)) as u16);
__init[4].beacon_rate_index = (((4 as i32)) as u8);
__init[4].supported_VHT80_rate[0] = (((3510 as i32)) as u16);
__init[4].supported_VHT80_rate[1] = (((3900 as i32)) as u16);
__init[4].supported_VHT40_rate[0] = (((1620 as i32)) as u16);
__init[4].supported_VHT40_rate[1] = (((1800 as i32)) as u16);
__init[4].supported_VHT20_rate[0] = (((780 as i32)) as u16);
__init[4].supported_VHT20_rate[1] = (((867 as i32)) as u16);
__init[5].beacon_rate_index = (((5 as i32)) as u8);
__init[5].supported_VHT80_rate[0] = (((4680 as i32)) as u16);
__init[5].supported_VHT80_rate[1] = (((5200 as i32)) as u16);
__init[5].supported_VHT40_rate[0] = (((2160 as i32)) as u16);
__init[5].supported_VHT40_rate[1] = (((2400 as i32)) as u16);
__init[5].supported_VHT20_rate[0] = (((1040 as i32)) as u16);
__init[5].supported_VHT20_rate[1] = (((1156 as i32)) as u16);
__init[6].beacon_rate_index = (((6 as i32)) as u8);
__init[6].supported_VHT80_rate[0] = (((5265 as i32)) as u16);
__init[6].supported_VHT80_rate[1] = (((5850 as i32)) as u16);
__init[6].supported_VHT40_rate[0] = (((2430 as i32)) as u16);
__init[6].supported_VHT40_rate[1] = (((2700 as i32)) as u16);
__init[6].supported_VHT20_rate[0] = (((1170 as i32)) as u16);
__init[6].supported_VHT20_rate[1] = (((1300 as i32)) as u16);
__init[7].beacon_rate_index = (((7 as i32)) as u8);
__init[7].supported_VHT80_rate[0] = (((5850 as i32)) as u16);
__init[7].supported_VHT80_rate[1] = (((6500 as i32)) as u16);
__init[7].supported_VHT40_rate[0] = (((2700 as i32)) as u16);
__init[7].supported_VHT40_rate[1] = (((3000 as i32)) as u16);
__init[7].supported_VHT20_rate[0] = (((1300 as i32)) as u16);
__init[7].supported_VHT20_rate[1] = (((1444 as i32)) as u16);
__init[8].beacon_rate_index = (((8 as i32)) as u8);
__init[8].supported_VHT80_rate[0] = (((7020 as i32)) as u16);
__init[8].supported_VHT80_rate[1] = (((7800 as i32)) as u16);
__init[8].supported_VHT40_rate[0] = (((3240 as i32)) as u16);
__init[8].supported_VHT40_rate[1] = (((3600 as i32)) as u16);
__init[8].supported_VHT20_rate[0] = (((1560 as i32)) as u16);
__init[8].supported_VHT20_rate[1] = (((1733 as i32)) as u16);
__init[9].beacon_rate_index = (((9 as i32)) as u8);
__init[9].supported_VHT80_rate[0] = (((7800 as i32)) as u16);
__init[9].supported_VHT80_rate[1] = (((8667 as i32)) as u16);
__init[9].supported_VHT40_rate[0] = (((3600 as i32)) as u16);
__init[9].supported_VHT40_rate[1] = (((4000 as i32)) as u16);
__init[9].supported_VHT20_rate[0] = (((1730 as i32)) as u16);
__init[9].supported_VHT20_rate[1] = (((1920 as i32)) as u16);
__init[10].beacon_rate_index = (((10 as i32)) as u8);
__init[10].supported_VHT80_rate[0] = (((8775 as i32)) as u16);
__init[10].supported_VHT80_rate[1] = (((9750 as i32)) as u16);
__init[10].supported_VHT40_rate[0] = (((4050 as i32)) as u16);
__init[10].supported_VHT40_rate[1] = (((4500 as i32)) as u16);
__init[10].supported_VHT20_rate[0] = (((1950 as i32)) as u16);
__init[10].supported_VHT20_rate[1] = (((2167 as i32)) as u16);
__init[11].beacon_rate_index = (((11 as i32)) as u8);
__init[11].supported_VHT80_rate[0] = (((9750 as i32)) as u16);
__init[11].supported_VHT80_rate[1] = (((10833 as i32)) as u16);
__init[11].supported_VHT40_rate[0] = (((4500 as i32)) as u16);
__init[11].supported_VHT40_rate[1] = (((5000 as i32)) as u16);
__init[11].supported_VHT20_rate[0] = (((2167 as i32)) as u16);
__init[11].supported_VHT20_rate[1] = (((2407 as i32)) as u16);
__init } };
    pub static mut rssi_mcs_tbl: [[i32; 14]; 5] = unsafe { { let mut __init: [[i32; 14]; 5] = core::mem::zeroed();
__init[0][0] = ((82 as i32)).wrapping_neg();
__init[0][1] = ((79 as i32)).wrapping_neg();
__init[0][2] = ((77 as i32)).wrapping_neg();
__init[0][3] = ((74 as i32)).wrapping_neg();
__init[0][4] = ((70 as i32)).wrapping_neg();
__init[0][5] = ((66 as i32)).wrapping_neg();
__init[0][6] = ((65 as i32)).wrapping_neg();
__init[0][7] = ((64 as i32)).wrapping_neg();
__init[0][8] = ((59 as i32)).wrapping_neg();
__init[0][9] = ((57 as i32)).wrapping_neg();
__init[0][10] = ((52 as i32)).wrapping_neg();
__init[0][11] = ((48 as i32)).wrapping_neg();
__init[0][12] = ((46 as i32)).wrapping_neg();
__init[0][13] = ((42 as i32)).wrapping_neg();
__init[1][0] = ((79 as i32)).wrapping_neg();
__init[1][1] = ((76 as i32)).wrapping_neg();
__init[1][2] = ((74 as i32)).wrapping_neg();
__init[1][3] = ((71 as i32)).wrapping_neg();
__init[1][4] = ((67 as i32)).wrapping_neg();
__init[1][5] = ((63 as i32)).wrapping_neg();
__init[1][6] = ((62 as i32)).wrapping_neg();
__init[1][7] = ((61 as i32)).wrapping_neg();
__init[1][8] = ((56 as i32)).wrapping_neg();
__init[1][9] = ((54 as i32)).wrapping_neg();
__init[1][10] = ((49 as i32)).wrapping_neg();
__init[1][11] = ((45 as i32)).wrapping_neg();
__init[1][12] = ((43 as i32)).wrapping_neg();
__init[1][13] = ((39 as i32)).wrapping_neg();
__init[2][0] = ((76 as i32)).wrapping_neg();
__init[2][1] = ((73 as i32)).wrapping_neg();
__init[2][2] = ((71 as i32)).wrapping_neg();
__init[2][3] = ((68 as i32)).wrapping_neg();
__init[2][4] = ((64 as i32)).wrapping_neg();
__init[2][5] = ((60 as i32)).wrapping_neg();
__init[2][6] = ((59 as i32)).wrapping_neg();
__init[2][7] = ((58 as i32)).wrapping_neg();
__init[2][8] = ((53 as i32)).wrapping_neg();
__init[2][9] = ((51 as i32)).wrapping_neg();
__init[2][10] = ((46 as i32)).wrapping_neg();
__init[2][11] = ((42 as i32)).wrapping_neg();
__init[2][12] = ((46 as i32)).wrapping_neg();
__init[2][13] = ((36 as i32)).wrapping_neg();
__init[3][0] = ((73 as i32)).wrapping_neg();
__init[3][1] = ((70 as i32)).wrapping_neg();
__init[3][2] = ((68 as i32)).wrapping_neg();
__init[3][3] = ((65 as i32)).wrapping_neg();
__init[3][4] = ((61 as i32)).wrapping_neg();
__init[3][5] = ((57 as i32)).wrapping_neg();
__init[3][6] = ((56 as i32)).wrapping_neg();
__init[3][7] = ((55 as i32)).wrapping_neg();
__init[3][8] = ((50 as i32)).wrapping_neg();
__init[3][9] = ((48 as i32)).wrapping_neg();
__init[3][10] = ((43 as i32)).wrapping_neg();
__init[3][11] = ((39 as i32)).wrapping_neg();
__init[3][12] = ((43 as i32)).wrapping_neg();
__init[3][13] = ((33 as i32)).wrapping_neg();
__init[4][0] = ((70 as i32)).wrapping_neg();
__init[4][1] = ((67 as i32)).wrapping_neg();
__init[4][2] = ((65 as i32)).wrapping_neg();
__init[4][3] = ((62 as i32)).wrapping_neg();
__init[4][4] = ((58 as i32)).wrapping_neg();
__init[4][5] = ((54 as i32)).wrapping_neg();
__init[4][6] = ((53 as i32)).wrapping_neg();
__init[4][7] = ((52 as i32)).wrapping_neg();
__init[4][8] = ((47 as i32)).wrapping_neg();
__init[4][9] = ((45 as i32)).wrapping_neg();
__init[4][10] = ((40 as i32)).wrapping_neg();
__init[4][11] = ((36 as i32)).wrapping_neg();
__init[4][12] = ((40 as i32)).wrapping_neg();
__init[4][13] = ((30 as i32)).wrapping_neg();
__init } };
    pub static mut get_station_fw_request_needed: bool = ((1 as i32)) != 0;
    #[unsafe(no_mangle)]
    pub static qca_wlan_vendor_ll_set_policy: [nla_policy; 3] = unsafe { { let mut __init: [nla_policy; 3] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static qca_wlan_vendor_ll_get_policy: [nla_policy; 3] = unsafe { { let mut __init: [nla_policy; 3] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static qca_wlan_vendor_ll_clr_policy: [nla_policy; 5] = unsafe { { let mut __init: [nla_policy; 5] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((1 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((1 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static qca_wlan_vendor_ll_ext_policy: [nla_policy; 69] = unsafe { { let mut __init: [nla_policy; 69] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((3 as i32)) as u8);
__init[6].r#type = (((3 as i32)) as u8);
__init[7].r#type = (((3 as i32)) as u8);
__init[8].r#type = (((3 as i32)) as u8);
__init[9].r#type = (((3 as i32)) as u8);
__init[10].r#type = (((3 as i32)) as u8);
__init[11].r#type = (((3 as i32)) as u8);
__init[12].r#type = (((3 as i32)) as u8);
__init[13].r#type = (((3 as i32)) as u8);
__init[14].r#type = (((3 as i32)) as u8);
__init[15].r#type = (((3 as i32)) as u8);
__init[16].r#type = (((3 as i32)) as u8);
__init[17].r#type = (((3 as i32)) as u8);
__init[18].r#type = (((3 as i32)) as u8);
__init[19].r#type = (((3 as i32)) as u8);
__init[20].r#type = (((3 as i32)) as u8);
__init[21].r#type = (((3 as i32)) as u8);
__init[22].r#type = (((3 as i32)) as u8);
__init[23].r#type = (((3 as i32)) as u8);
__init[24].r#type = (((3 as i32)) as u8);
__init[25].r#type = (((3 as i32)) as u8);
__init[26].r#type = (((3 as i32)) as u8);
__init[27].r#type = (((3 as i32)) as u8);
__init[28].r#type = (((3 as i32)) as u8);
__init[29].r#type = (((3 as i32)) as u8);
__init[30].r#type = (((3 as i32)) as u8);
__init[31].r#type = (((3 as i32)) as u8);
__init[32].r#type = (((3 as i32)) as u8);
__init[33].r#type = (((3 as i32)) as u8);
__init[34].r#type = (((3 as i32)) as u8);
__init[35].r#type = (((3 as i32)) as u8);
__init[36].r#type = (((3 as i32)) as u8);
__init[37].r#type = (((3 as i32)) as u8);
__init[38].r#type = (((3 as i32)) as u8);
__init[39].r#type = (((3 as i32)) as u8);
__init[40].r#type = (((3 as i32)) as u8);
__init[41].r#type = (((3 as i32)) as u8);
__init[42].r#type = (((3 as i32)) as u8);
__init[43].r#type = (((3 as i32)) as u8);
__init[44].r#type = (((3 as i32)) as u8);
__init[45].r#type = (((3 as i32)) as u8);
__init[46].r#type = (((3 as i32)) as u8);
__init[47].r#type = (((3 as i32)) as u8);
__init[48].r#type = (((3 as i32)) as u8);
__init[49].r#type = (((3 as i32)) as u8);
__init[50].r#type = (((3 as i32)) as u8);
__init[51].r#type = (((3 as i32)) as u8);
__init[52].r#type = (((3 as i32)) as u8);
__init[53].r#type = (((3 as i32)) as u8);
__init[54].r#type = (((3 as i32)) as u8);
__init[55].r#type = (((3 as i32)) as u8);
__init[56].r#type = (((3 as i32)) as u8);
__init[57].r#type = (((3 as i32)) as u8);
__init[58].r#type = (((3 as i32)) as u8);
__init[59].r#type = (((3 as i32)) as u8);
__init[60].r#type = (((3 as i32)) as u8);
__init[61].r#type = (((3 as i32)) as u8);
__init[62].r#type = (((3 as i32)) as u8);
__init[63].r#type = (((3 as i32)) as u8);
__init[64].r#type = (((3 as i32)) as u8);
__init[65].r#type = (((3 as i32)) as u8);
__init[66].r#type = (((3 as i32)) as u8);
__init[67].r#type = (((3 as i32)) as u8);
__init[68].r#type = (((3 as i32)) as u8);
__init } };
    pub static supported_he_mcs_rate_nss1: [index_he_data_rate_type; 14] = unsafe { { let mut __init: [index_he_data_rate_type; 14] = core::mem::zeroed();
__init[0].beacon_rate_index = (0 as u8);
__init[0].supported_HE20_rate[0][0] = (((86 as i32)) as u16);
__init[0].supported_HE20_rate[0][1] = (((81 as i32)) as u16);
__init[0].supported_HE20_rate[0][2] = (((73 as i32)) as u16);
__init[0].supported_HE20_rate[1][0] = (((43 as i32)) as u16);
__init[0].supported_HE20_rate[1][1] = (((40 as i32)) as u16);
__init[0].supported_HE20_rate[1][2] = (((36 as i32)) as u16);
__init[0].supported_HE40_rate[0][0] = (((172 as i32)) as u16);
__init[0].supported_HE40_rate[0][1] = (((163 as i32)) as u16);
__init[0].supported_HE40_rate[0][2] = (((146 as i32)) as u16);
__init[0].supported_HE40_rate[1][0] = (((86 as i32)) as u16);
__init[0].supported_HE40_rate[1][1] = (((81 as i32)) as u16);
__init[0].supported_HE40_rate[1][2] = (((73 as i32)) as u16);
__init[0].supported_HE80_rate[0][0] = (((360 as i32)) as u16);
__init[0].supported_HE80_rate[0][1] = (((340 as i32)) as u16);
__init[0].supported_HE80_rate[0][2] = (((306 as i32)) as u16);
__init[0].supported_HE80_rate[1][0] = (((180 as i32)) as u16);
__init[0].supported_HE80_rate[1][1] = (((170 as i32)) as u16);
__init[0].supported_HE80_rate[1][2] = (((153 as i32)) as u16);
__init[0].supported_HE160_rate[0][0] = (((721 as i32)) as u16);
__init[0].supported_HE160_rate[0][1] = (((681 as i32)) as u16);
__init[0].supported_HE160_rate[0][2] = (((613 as i32)) as u16);
__init[0].supported_HE160_rate[1][0] = (((360 as i32)) as u16);
__init[0].supported_HE160_rate[1][1] = (((340 as i32)) as u16);
__init[0].supported_HE160_rate[1][2] = (((306 as i32)) as u16);
__init[1].beacon_rate_index = (((1 as i32)) as u8);
__init[1].supported_HE20_rate[0][0] = (((172 as i32)) as u16);
__init[1].supported_HE20_rate[0][1] = (((163 as i32)) as u16);
__init[1].supported_HE20_rate[0][2] = (((146 as i32)) as u16);
__init[1].supported_HE20_rate[1][0] = (((86 as i32)) as u16);
__init[1].supported_HE20_rate[1][1] = (((81 as i32)) as u16);
__init[1].supported_HE20_rate[1][2] = (((73 as i32)) as u16);
__init[1].supported_HE40_rate[0][0] = (((344 as i32)) as u16);
__init[1].supported_HE40_rate[0][1] = (((325 as i32)) as u16);
__init[1].supported_HE40_rate[0][2] = (((293 as i32)) as u16);
__init[1].supported_HE40_rate[1][0] = (((172 as i32)) as u16);
__init[1].supported_HE40_rate[1][1] = (((163 as i32)) as u16);
__init[1].supported_HE40_rate[1][2] = (((146 as i32)) as u16);
__init[1].supported_HE80_rate[0][0] = (((721 as i32)) as u16);
__init[1].supported_HE80_rate[0][1] = (((681 as i32)) as u16);
__init[1].supported_HE80_rate[0][2] = (((613 as i32)) as u16);
__init[1].supported_HE80_rate[1][0] = (((360 as i32)) as u16);
__init[1].supported_HE80_rate[1][1] = (((340 as i32)) as u16);
__init[1].supported_HE80_rate[1][2] = (((306 as i32)) as u16);
__init[1].supported_HE160_rate[0][0] = (((1441 as i32)) as u16);
__init[1].supported_HE160_rate[0][1] = (((1361 as i32)) as u16);
__init[1].supported_HE160_rate[0][2] = (((1225 as i32)) as u16);
__init[1].supported_HE160_rate[1][0] = (((721 as i32)) as u16);
__init[1].supported_HE160_rate[1][1] = (((681 as i32)) as u16);
__init[1].supported_HE160_rate[1][2] = (((613 as i32)) as u16);
__init[2].beacon_rate_index = (((2 as i32)) as u8);
__init[2].supported_HE20_rate[0][0] = (((258 as i32)) as u16);
__init[2].supported_HE20_rate[0][1] = (((244 as i32)) as u16);
__init[2].supported_HE20_rate[0][2] = (((219 as i32)) as u16);
__init[2].supported_HE20_rate[1][0] = (0 as u16);
__init[2].supported_HE40_rate[0][0] = (((516 as i32)) as u16);
__init[2].supported_HE40_rate[0][1] = (((488 as i32)) as u16);
__init[2].supported_HE40_rate[0][2] = (((439 as i32)) as u16);
__init[2].supported_HE40_rate[1][0] = (0 as u16);
__init[2].supported_HE80_rate[0][0] = (((1081 as i32)) as u16);
__init[2].supported_HE80_rate[0][1] = (((1021 as i32)) as u16);
__init[2].supported_HE80_rate[0][2] = (((919 as i32)) as u16);
__init[2].supported_HE80_rate[1][0] = (0 as u16);
__init[2].supported_HE160_rate[0][0] = (((2162 as i32)) as u16);
__init[2].supported_HE160_rate[0][1] = (((2042 as i32)) as u16);
__init[2].supported_HE160_rate[0][2] = (((1838 as i32)) as u16);
__init[2].supported_HE160_rate[1][0] = (0 as u16);
__init[3].beacon_rate_index = (((3 as i32)) as u8);
__init[3].supported_HE20_rate[0][0] = (((344 as i32)) as u16);
__init[3].supported_HE20_rate[0][1] = (((325 as i32)) as u16);
__init[3].supported_HE20_rate[0][2] = (((293 as i32)) as u16);
__init[3].supported_HE20_rate[1][0] = (((172 as i32)) as u16);
__init[3].supported_HE20_rate[1][1] = (((163 as i32)) as u16);
__init[3].supported_HE20_rate[1][2] = (((146 as i32)) as u16);
__init[3].supported_HE40_rate[0][0] = (((688 as i32)) as u16);
__init[3].supported_HE40_rate[0][1] = (((650 as i32)) as u16);
__init[3].supported_HE40_rate[0][2] = (((585 as i32)) as u16);
__init[3].supported_HE40_rate[1][0] = (((344 as i32)) as u16);
__init[3].supported_HE40_rate[1][1] = (((325 as i32)) as u16);
__init[3].supported_HE40_rate[1][2] = (((293 as i32)) as u16);
__init[3].supported_HE80_rate[0][0] = (((1441 as i32)) as u16);
__init[3].supported_HE80_rate[0][1] = (((1361 as i32)) as u16);
__init[3].supported_HE80_rate[0][2] = (((1225 as i32)) as u16);
__init[3].supported_HE80_rate[1][0] = (((721 as i32)) as u16);
__init[3].supported_HE80_rate[1][1] = (((681 as i32)) as u16);
__init[3].supported_HE80_rate[1][2] = (((613 as i32)) as u16);
__init[3].supported_HE160_rate[0][0] = (((2882 as i32)) as u16);
__init[3].supported_HE160_rate[0][1] = (((2722 as i32)) as u16);
__init[3].supported_HE160_rate[0][2] = (((2450 as i32)) as u16);
__init[3].supported_HE160_rate[1][0] = (((1441 as i32)) as u16);
__init[3].supported_HE160_rate[1][1] = (((1361 as i32)) as u16);
__init[3].supported_HE160_rate[1][2] = (((1225 as i32)) as u16);
__init[4].beacon_rate_index = (((4 as i32)) as u8);
__init[4].supported_HE20_rate[0][0] = (((516 as i32)) as u16);
__init[4].supported_HE20_rate[0][1] = (((488 as i32)) as u16);
__init[4].supported_HE20_rate[0][2] = (((439 as i32)) as u16);
__init[4].supported_HE20_rate[1][0] = (((258 as i32)) as u16);
__init[4].supported_HE20_rate[1][1] = (((244 as i32)) as u16);
__init[4].supported_HE20_rate[1][2] = (((219 as i32)) as u16);
__init[4].supported_HE40_rate[0][0] = (((1032 as i32)) as u16);
__init[4].supported_HE40_rate[0][1] = (((975 as i32)) as u16);
__init[4].supported_HE40_rate[0][2] = (((878 as i32)) as u16);
__init[4].supported_HE40_rate[1][0] = (((516 as i32)) as u16);
__init[4].supported_HE40_rate[1][1] = (((488 as i32)) as u16);
__init[4].supported_HE40_rate[1][2] = (((439 as i32)) as u16);
__init[4].supported_HE80_rate[0][0] = (((2162 as i32)) as u16);
__init[4].supported_HE80_rate[0][1] = (((2042 as i32)) as u16);
__init[4].supported_HE80_rate[0][2] = (((1838 as i32)) as u16);
__init[4].supported_HE80_rate[1][0] = (((1081 as i32)) as u16);
__init[4].supported_HE80_rate[1][1] = (((1021 as i32)) as u16);
__init[4].supported_HE80_rate[1][2] = (((919 as i32)) as u16);
__init[4].supported_HE160_rate[0][0] = (((4324 as i32)) as u16);
__init[4].supported_HE160_rate[0][1] = (((4083 as i32)) as u16);
__init[4].supported_HE160_rate[0][2] = (((3675 as i32)) as u16);
__init[4].supported_HE160_rate[1][0] = (((2162 as i32)) as u16);
__init[4].supported_HE160_rate[1][1] = (((2042 as i32)) as u16);
__init[4].supported_HE160_rate[1][2] = (((1838 as i32)) as u16);
__init[5].beacon_rate_index = (((5 as i32)) as u8);
__init[5].supported_HE20_rate[0][0] = (((688 as i32)) as u16);
__init[5].supported_HE20_rate[0][1] = (((650 as i32)) as u16);
__init[5].supported_HE20_rate[0][2] = (((585 as i32)) as u16);
__init[5].supported_HE20_rate[1][0] = (0 as u16);
__init[5].supported_HE40_rate[0][0] = (((1376 as i32)) as u16);
__init[5].supported_HE40_rate[0][1] = (((1300 as i32)) as u16);
__init[5].supported_HE40_rate[0][2] = (((1170 as i32)) as u16);
__init[5].supported_HE40_rate[1][0] = (0 as u16);
__init[5].supported_HE80_rate[0][0] = (((2882 as i32)) as u16);
__init[5].supported_HE80_rate[0][1] = (((2722 as i32)) as u16);
__init[5].supported_HE80_rate[0][2] = (((2450 as i32)) as u16);
__init[5].supported_HE80_rate[1][0] = (0 as u16);
__init[5].supported_HE160_rate[0][0] = (((5765 as i32)) as u16);
__init[5].supported_HE160_rate[0][1] = (((5444 as i32)) as u16);
__init[5].supported_HE160_rate[0][2] = (((4900 as i32)) as u16);
__init[5].supported_HE160_rate[1][0] = (0 as u16);
__init[6].beacon_rate_index = (((6 as i32)) as u8);
__init[6].supported_HE20_rate[0][0] = (((774 as i32)) as u16);
__init[6].supported_HE20_rate[0][1] = (((731 as i32)) as u16);
__init[6].supported_HE20_rate[0][2] = (((658 as i32)) as u16);
__init[6].supported_HE20_rate[1][0] = (0 as u16);
__init[6].supported_HE40_rate[0][0] = (((1549 as i32)) as u16);
__init[6].supported_HE40_rate[0][1] = (((1463 as i32)) as u16);
__init[6].supported_HE40_rate[0][2] = (((1316 as i32)) as u16);
__init[6].supported_HE40_rate[1][0] = (0 as u16);
__init[6].supported_HE80_rate[0][0] = (((3243 as i32)) as u16);
__init[6].supported_HE80_rate[0][1] = (((3063 as i32)) as u16);
__init[6].supported_HE80_rate[0][2] = (((2756 as i32)) as u16);
__init[6].supported_HE80_rate[1][0] = (0 as u16);
__init[6].supported_HE160_rate[0][0] = (((6485 as i32)) as u16);
__init[6].supported_HE160_rate[0][1] = (((6125 as i32)) as u16);
__init[6].supported_HE160_rate[0][2] = (((5513 as i32)) as u16);
__init[6].supported_HE160_rate[1][0] = (0 as u16);
__init[7].beacon_rate_index = (((7 as i32)) as u8);
__init[7].supported_HE20_rate[0][0] = (((860 as i32)) as u16);
__init[7].supported_HE20_rate[0][1] = (((813 as i32)) as u16);
__init[7].supported_HE20_rate[0][2] = (((731 as i32)) as u16);
__init[7].supported_HE20_rate[1][0] = (0 as u16);
__init[7].supported_HE40_rate[0][0] = (((1721 as i32)) as u16);
__init[7].supported_HE40_rate[0][1] = (((1625 as i32)) as u16);
__init[7].supported_HE40_rate[0][2] = (((1463 as i32)) as u16);
__init[7].supported_HE40_rate[1][0] = (0 as u16);
__init[7].supported_HE80_rate[0][0] = (((3603 as i32)) as u16);
__init[7].supported_HE80_rate[0][1] = (((3403 as i32)) as u16);
__init[7].supported_HE80_rate[0][2] = (((3063 as i32)) as u16);
__init[7].supported_HE80_rate[1][0] = (0 as u16);
__init[7].supported_HE160_rate[0][0] = (((7206 as i32)) as u16);
__init[7].supported_HE160_rate[0][1] = (((6806 as i32)) as u16);
__init[7].supported_HE160_rate[0][2] = (((6125 as i32)) as u16);
__init[7].supported_HE160_rate[1][0] = (0 as u16);
__init[8].beacon_rate_index = (((8 as i32)) as u8);
__init[8].supported_HE20_rate[0][0] = (((1032 as i32)) as u16);
__init[8].supported_HE20_rate[0][1] = (((975 as i32)) as u16);
__init[8].supported_HE20_rate[0][2] = (((878 as i32)) as u16);
__init[8].supported_HE20_rate[1][0] = (0 as u16);
__init[8].supported_HE40_rate[0][0] = (((2065 as i32)) as u16);
__init[8].supported_HE40_rate[0][1] = (((1950 as i32)) as u16);
__init[8].supported_HE40_rate[0][2] = (((1755 as i32)) as u16);
__init[8].supported_HE40_rate[1][0] = (0 as u16);
__init[8].supported_HE80_rate[0][0] = (((4324 as i32)) as u16);
__init[8].supported_HE80_rate[0][1] = (((4083 as i32)) as u16);
__init[8].supported_HE80_rate[0][2] = (((3675 as i32)) as u16);
__init[8].supported_HE80_rate[1][0] = (0 as u16);
__init[8].supported_HE160_rate[0][0] = (((8647 as i32)) as u16);
__init[8].supported_HE160_rate[0][1] = (((8167 as i32)) as u16);
__init[8].supported_HE160_rate[0][2] = (((7350 as i32)) as u16);
__init[8].supported_HE160_rate[1][0] = (0 as u16);
__init[9].beacon_rate_index = (((9 as i32)) as u8);
__init[9].supported_HE20_rate[0][0] = (((1147 as i32)) as u16);
__init[9].supported_HE20_rate[0][1] = (((1083 as i32)) as u16);
__init[9].supported_HE20_rate[0][2] = (((975 as i32)) as u16);
__init[9].supported_HE20_rate[1][0] = (0 as u16);
__init[9].supported_HE40_rate[0][0] = (((2294 as i32)) as u16);
__init[9].supported_HE40_rate[0][1] = (((2167 as i32)) as u16);
__init[9].supported_HE40_rate[0][2] = (((1950 as i32)) as u16);
__init[9].supported_HE40_rate[1][0] = (0 as u16);
__init[9].supported_HE80_rate[0][0] = (((4804 as i32)) as u16);
__init[9].supported_HE80_rate[0][1] = (((4537 as i32)) as u16);
__init[9].supported_HE80_rate[0][2] = (((4083 as i32)) as u16);
__init[9].supported_HE80_rate[1][0] = (0 as u16);
__init[9].supported_HE160_rate[0][0] = (((9607 as i32)) as u16);
__init[9].supported_HE160_rate[0][1] = (((9074 as i32)) as u16);
__init[9].supported_HE160_rate[0][2] = (((8166 as i32)) as u16);
__init[9].supported_HE160_rate[1][0] = (0 as u16);
__init[10].beacon_rate_index = (((10 as i32)) as u8);
__init[10].supported_HE20_rate[0][0] = (((1290 as i32)) as u16);
__init[10].supported_HE20_rate[0][1] = (((1219 as i32)) as u16);
__init[10].supported_HE20_rate[0][2] = (((1097 as i32)) as u16);
__init[10].supported_HE20_rate[1][0] = (0 as u16);
__init[10].supported_HE40_rate[0][0] = (((2581 as i32)) as u16);
__init[10].supported_HE40_rate[0][1] = (((2438 as i32)) as u16);
__init[10].supported_HE40_rate[0][2] = (((2194 as i32)) as u16);
__init[10].supported_HE40_rate[1][0] = (0 as u16);
__init[10].supported_HE80_rate[0][0] = (((5404 as i32)) as u16);
__init[10].supported_HE80_rate[0][1] = (((5104 as i32)) as u16);
__init[10].supported_HE80_rate[0][2] = (((4594 as i32)) as u16);
__init[10].supported_HE80_rate[1][0] = (0 as u16);
__init[10].supported_HE160_rate[0][0] = (((10809 as i32)) as u16);
__init[10].supported_HE160_rate[0][1] = (((10208 as i32)) as u16);
__init[10].supported_HE160_rate[0][2] = (((9188 as i32)) as u16);
__init[10].supported_HE160_rate[1][0] = (0 as u16);
__init[11].beacon_rate_index = (((11 as i32)) as u8);
__init[11].supported_HE20_rate[0][0] = (((1434 as i32)) as u16);
__init[11].supported_HE20_rate[0][1] = (((1354 as i32)) as u16);
__init[11].supported_HE20_rate[0][2] = (((1219 as i32)) as u16);
__init[11].supported_HE20_rate[1][0] = (0 as u16);
__init[11].supported_HE40_rate[0][0] = (((2868 as i32)) as u16);
__init[11].supported_HE40_rate[0][1] = (((2708 as i32)) as u16);
__init[11].supported_HE40_rate[0][2] = (((2438 as i32)) as u16);
__init[11].supported_HE40_rate[1][0] = (0 as u16);
__init[11].supported_HE80_rate[0][0] = (((6004 as i32)) as u16);
__init[11].supported_HE80_rate[0][1] = (((5671 as i32)) as u16);
__init[11].supported_HE80_rate[0][2] = (((5104 as i32)) as u16);
__init[11].supported_HE80_rate[1][0] = (0 as u16);
__init[11].supported_HE160_rate[0][0] = (((12010 as i32)) as u16);
__init[11].supported_HE160_rate[0][1] = (((11342 as i32)) as u16);
__init[11].supported_HE160_rate[0][2] = (((10208 as i32)) as u16);
__init[11].supported_HE160_rate[1][0] = (0 as u16);
__init[12].beacon_rate_index = (((12 as i32)) as u8);
__init[12].supported_HE20_rate[0][0] = (((1549 as i32)) as u16);
__init[12].supported_HE20_rate[0][1] = (((1463 as i32)) as u16);
__init[12].supported_HE20_rate[0][2] = (((1316 as i32)) as u16);
__init[12].supported_HE20_rate[1][0] = (0 as u16);
__init[12].supported_HE40_rate[0][0] = (((3097 as i32)) as u16);
__init[12].supported_HE40_rate[0][1] = (((2925 as i32)) as u16);
__init[12].supported_HE40_rate[0][2] = (((2633 as i32)) as u16);
__init[12].supported_HE40_rate[1][0] = (0 as u16);
__init[12].supported_HE80_rate[0][0] = (((6485 as i32)) as u16);
__init[12].supported_HE80_rate[0][1] = (((6125 as i32)) as u16);
__init[12].supported_HE80_rate[0][2] = (((5513 as i32)) as u16);
__init[12].supported_HE80_rate[1][0] = (0 as u16);
__init[12].supported_HE160_rate[0][0] = (((12971 as i32)) as u16);
__init[12].supported_HE160_rate[0][1] = (((12250 as i32)) as u16);
__init[12].supported_HE160_rate[0][2] = (((11025 as i32)) as u16);
__init[12].supported_HE160_rate[1][0] = (0 as u16);
__init[13].beacon_rate_index = (((13 as i32)) as u8);
__init[13].supported_HE20_rate[0][0] = (((1721 as i32)) as u16);
__init[13].supported_HE20_rate[0][1] = (((1625 as i32)) as u16);
__init[13].supported_HE20_rate[0][2] = (((1463 as i32)) as u16);
__init[13].supported_HE20_rate[1][0] = (0 as u16);
__init[13].supported_HE40_rate[0][0] = (((3441 as i32)) as u16);
__init[13].supported_HE40_rate[0][1] = (((3250 as i32)) as u16);
__init[13].supported_HE40_rate[0][2] = (((2925 as i32)) as u16);
__init[13].supported_HE40_rate[1][0] = (0 as u16);
__init[13].supported_HE80_rate[0][0] = (((7206 as i32)) as u16);
__init[13].supported_HE80_rate[0][1] = (((6806 as i32)) as u16);
__init[13].supported_HE80_rate[0][2] = (((6125 as i32)) as u16);
__init[13].supported_HE80_rate[1][0] = (0 as u16);
__init[13].supported_HE160_rate[0][0] = (((14412 as i32)) as u16);
__init[13].supported_HE160_rate[0][1] = (((13611 as i32)) as u16);
__init[13].supported_HE160_rate[0][2] = (((12250 as i32)) as u16);
__init[13].supported_HE160_rate[1][0] = (0 as u16);
__init } };
    pub static supported_he_mcs_rate_nss2: [index_he_data_rate_type; 14] = unsafe { { let mut __init: [index_he_data_rate_type; 14] = core::mem::zeroed();
__init[0].beacon_rate_index = (0 as u8);
__init[0].supported_HE20_rate[0][0] = (((172 as i32)) as u16);
__init[0].supported_HE20_rate[0][1] = (((163 as i32)) as u16);
__init[0].supported_HE20_rate[0][2] = (((146 as i32)) as u16);
__init[0].supported_HE20_rate[1][0] = (((86 as i32)) as u16);
__init[0].supported_HE20_rate[1][1] = (((81 as i32)) as u16);
__init[0].supported_HE20_rate[1][2] = (((73 as i32)) as u16);
__init[0].supported_HE40_rate[0][0] = (((344 as i32)) as u16);
__init[0].supported_HE40_rate[0][1] = (((325 as i32)) as u16);
__init[0].supported_HE40_rate[0][2] = (((293 as i32)) as u16);
__init[0].supported_HE40_rate[1][0] = (((172 as i32)) as u16);
__init[0].supported_HE40_rate[1][1] = (((163 as i32)) as u16);
__init[0].supported_HE40_rate[1][2] = (((146 as i32)) as u16);
__init[0].supported_HE80_rate[0][0] = (((721 as i32)) as u16);
__init[0].supported_HE80_rate[0][1] = (((681 as i32)) as u16);
__init[0].supported_HE80_rate[0][2] = (((613 as i32)) as u16);
__init[0].supported_HE80_rate[1][0] = (((360 as i32)) as u16);
__init[0].supported_HE80_rate[1][1] = (((340 as i32)) as u16);
__init[0].supported_HE80_rate[1][2] = (((306 as i32)) as u16);
__init[0].supported_HE160_rate[0][0] = (((1441 as i32)) as u16);
__init[0].supported_HE160_rate[0][1] = (((1361 as i32)) as u16);
__init[0].supported_HE160_rate[0][2] = (((1225 as i32)) as u16);
__init[0].supported_HE160_rate[1][0] = (((721 as i32)) as u16);
__init[0].supported_HE160_rate[1][1] = (((681 as i32)) as u16);
__init[0].supported_HE160_rate[1][2] = (((613 as i32)) as u16);
__init[1].beacon_rate_index = (((1 as i32)) as u8);
__init[1].supported_HE20_rate[0][0] = (((344 as i32)) as u16);
__init[1].supported_HE20_rate[0][1] = (((325 as i32)) as u16);
__init[1].supported_HE20_rate[0][2] = (((293 as i32)) as u16);
__init[1].supported_HE20_rate[1][0] = (((172 as i32)) as u16);
__init[1].supported_HE20_rate[1][1] = (((163 as i32)) as u16);
__init[1].supported_HE20_rate[1][2] = (((146 as i32)) as u16);
__init[1].supported_HE40_rate[0][0] = (((688 as i32)) as u16);
__init[1].supported_HE40_rate[0][1] = (((650 as i32)) as u16);
__init[1].supported_HE40_rate[0][2] = (((585 as i32)) as u16);
__init[1].supported_HE40_rate[1][0] = (((344 as i32)) as u16);
__init[1].supported_HE40_rate[1][1] = (((325 as i32)) as u16);
__init[1].supported_HE40_rate[1][2] = (((293 as i32)) as u16);
__init[1].supported_HE80_rate[0][0] = (((1441 as i32)) as u16);
__init[1].supported_HE80_rate[0][1] = (((1361 as i32)) as u16);
__init[1].supported_HE80_rate[0][2] = (((1225 as i32)) as u16);
__init[1].supported_HE80_rate[1][0] = (((721 as i32)) as u16);
__init[1].supported_HE80_rate[1][1] = (((681 as i32)) as u16);
__init[1].supported_HE80_rate[1][2] = (((613 as i32)) as u16);
__init[1].supported_HE160_rate[0][0] = (((2882 as i32)) as u16);
__init[1].supported_HE160_rate[0][1] = (((2722 as i32)) as u16);
__init[1].supported_HE160_rate[0][2] = (((2450 as i32)) as u16);
__init[1].supported_HE160_rate[1][0] = (((1441 as i32)) as u16);
__init[1].supported_HE160_rate[1][1] = (((1361 as i32)) as u16);
__init[1].supported_HE160_rate[1][2] = (((1225 as i32)) as u16);
__init[2].beacon_rate_index = (((2 as i32)) as u8);
__init[2].supported_HE20_rate[0][0] = (((516 as i32)) as u16);
__init[2].supported_HE20_rate[0][1] = (((488 as i32)) as u16);
__init[2].supported_HE20_rate[0][2] = (((439 as i32)) as u16);
__init[2].supported_HE20_rate[1][0] = (0 as u16);
__init[2].supported_HE40_rate[0][0] = (((1032 as i32)) as u16);
__init[2].supported_HE40_rate[0][1] = (((975 as i32)) as u16);
__init[2].supported_HE40_rate[0][2] = (((878 as i32)) as u16);
__init[2].supported_HE40_rate[1][0] = (0 as u16);
__init[2].supported_HE80_rate[0][0] = (((2162 as i32)) as u16);
__init[2].supported_HE80_rate[0][1] = (((2042 as i32)) as u16);
__init[2].supported_HE80_rate[0][2] = (((1838 as i32)) as u16);
__init[2].supported_HE80_rate[1][0] = (0 as u16);
__init[2].supported_HE160_rate[0][0] = (((4324 as i32)) as u16);
__init[2].supported_HE160_rate[0][1] = (((4083 as i32)) as u16);
__init[2].supported_HE160_rate[0][2] = (((3675 as i32)) as u16);
__init[2].supported_HE160_rate[1][0] = (0 as u16);
__init[3].beacon_rate_index = (((3 as i32)) as u8);
__init[3].supported_HE20_rate[0][0] = (((688 as i32)) as u16);
__init[3].supported_HE20_rate[0][1] = (((650 as i32)) as u16);
__init[3].supported_HE20_rate[0][2] = (((585 as i32)) as u16);
__init[3].supported_HE20_rate[1][0] = (((344 as i32)) as u16);
__init[3].supported_HE20_rate[1][1] = (((325 as i32)) as u16);
__init[3].supported_HE20_rate[1][2] = (((293 as i32)) as u16);
__init[3].supported_HE40_rate[0][0] = (((1376 as i32)) as u16);
__init[3].supported_HE40_rate[0][1] = (((1300 as i32)) as u16);
__init[3].supported_HE40_rate[0][2] = (((1170 as i32)) as u16);
__init[3].supported_HE40_rate[1][0] = (((688 as i32)) as u16);
__init[3].supported_HE40_rate[1][1] = (((650 as i32)) as u16);
__init[3].supported_HE40_rate[1][2] = (((585 as i32)) as u16);
__init[3].supported_HE80_rate[0][0] = (((2882 as i32)) as u16);
__init[3].supported_HE80_rate[0][1] = (((2722 as i32)) as u16);
__init[3].supported_HE80_rate[0][2] = (((2450 as i32)) as u16);
__init[3].supported_HE80_rate[1][0] = (((1441 as i32)) as u16);
__init[3].supported_HE80_rate[1][1] = (((1361 as i32)) as u16);
__init[3].supported_HE80_rate[1][2] = (((1225 as i32)) as u16);
__init[3].supported_HE160_rate[0][0] = (((5765 as i32)) as u16);
__init[3].supported_HE160_rate[0][1] = (((5444 as i32)) as u16);
__init[3].supported_HE160_rate[0][2] = (((4900 as i32)) as u16);
__init[3].supported_HE160_rate[1][0] = (((2882 as i32)) as u16);
__init[3].supported_HE160_rate[1][1] = (((2722 as i32)) as u16);
__init[3].supported_HE160_rate[1][2] = (((2450 as i32)) as u16);
__init[4].beacon_rate_index = (((4 as i32)) as u8);
__init[4].supported_HE20_rate[0][0] = (((1032 as i32)) as u16);
__init[4].supported_HE20_rate[0][1] = (((975 as i32)) as u16);
__init[4].supported_HE20_rate[0][2] = (((878 as i32)) as u16);
__init[4].supported_HE20_rate[1][0] = (((516 as i32)) as u16);
__init[4].supported_HE20_rate[1][1] = (((488 as i32)) as u16);
__init[4].supported_HE20_rate[1][2] = (((439 as i32)) as u16);
__init[4].supported_HE40_rate[0][0] = (((2065 as i32)) as u16);
__init[4].supported_HE40_rate[0][1] = (((1950 as i32)) as u16);
__init[4].supported_HE40_rate[0][2] = (((1755 as i32)) as u16);
__init[4].supported_HE40_rate[1][0] = (((1032 as i32)) as u16);
__init[4].supported_HE40_rate[1][1] = (((975 as i32)) as u16);
__init[4].supported_HE40_rate[1][2] = (((878 as i32)) as u16);
__init[4].supported_HE80_rate[0][0] = (((4324 as i32)) as u16);
__init[4].supported_HE80_rate[0][1] = (((4083 as i32)) as u16);
__init[4].supported_HE80_rate[0][2] = (((3675 as i32)) as u16);
__init[4].supported_HE80_rate[1][0] = (((2162 as i32)) as u16);
__init[4].supported_HE80_rate[1][1] = (((2042 as i32)) as u16);
__init[4].supported_HE80_rate[1][2] = (((1838 as i32)) as u16);
__init[4].supported_HE160_rate[0][0] = (((8647 as i32)) as u16);
__init[4].supported_HE160_rate[0][1] = (((8167 as i32)) as u16);
__init[4].supported_HE160_rate[0][2] = (((7350 as i32)) as u16);
__init[4].supported_HE160_rate[1][0] = (((4324 as i32)) as u16);
__init[4].supported_HE160_rate[1][1] = (((4083 as i32)) as u16);
__init[4].supported_HE160_rate[1][2] = (((3675 as i32)) as u16);
__init[5].beacon_rate_index = (((5 as i32)) as u8);
__init[5].supported_HE20_rate[0][0] = (((1376 as i32)) as u16);
__init[5].supported_HE20_rate[0][1] = (((1300 as i32)) as u16);
__init[5].supported_HE20_rate[0][2] = (((1170 as i32)) as u16);
__init[5].supported_HE20_rate[1][0] = (0 as u16);
__init[5].supported_HE40_rate[0][0] = (((2753 as i32)) as u16);
__init[5].supported_HE40_rate[0][1] = (((2600 as i32)) as u16);
__init[5].supported_HE40_rate[0][2] = (((2340 as i32)) as u16);
__init[5].supported_HE40_rate[1][0] = (0 as u16);
__init[5].supported_HE80_rate[0][0] = (((5765 as i32)) as u16);
__init[5].supported_HE80_rate[0][1] = (((5444 as i32)) as u16);
__init[5].supported_HE80_rate[0][2] = (((4900 as i32)) as u16);
__init[5].supported_HE80_rate[1][0] = (0 as u16);
__init[5].supported_HE160_rate[0][0] = (((11529 as i32)) as u16);
__init[5].supported_HE160_rate[0][1] = (((10889 as i32)) as u16);
__init[5].supported_HE160_rate[0][2] = (((9800 as i32)) as u16);
__init[5].supported_HE160_rate[1][0] = (0 as u16);
__init[6].beacon_rate_index = (((6 as i32)) as u8);
__init[6].supported_HE20_rate[0][0] = (((1549 as i32)) as u16);
__init[6].supported_HE20_rate[0][1] = (((1463 as i32)) as u16);
__init[6].supported_HE20_rate[0][2] = (((1316 as i32)) as u16);
__init[6].supported_HE20_rate[1][0] = (0 as u16);
__init[6].supported_HE40_rate[0][0] = (((3097 as i32)) as u16);
__init[6].supported_HE40_rate[0][1] = (((2925 as i32)) as u16);
__init[6].supported_HE40_rate[0][2] = (((2633 as i32)) as u16);
__init[6].supported_HE40_rate[1][0] = (0 as u16);
__init[6].supported_HE80_rate[0][0] = (((6485 as i32)) as u16);
__init[6].supported_HE80_rate[0][1] = (((6125 as i32)) as u16);
__init[6].supported_HE80_rate[0][2] = (((5513 as i32)) as u16);
__init[6].supported_HE80_rate[1][0] = (0 as u16);
__init[6].supported_HE160_rate[0][0] = (((12971 as i32)) as u16);
__init[6].supported_HE160_rate[0][1] = (((12250 as i32)) as u16);
__init[6].supported_HE160_rate[0][2] = (((11025 as i32)) as u16);
__init[6].supported_HE160_rate[1][0] = (0 as u16);
__init[7].beacon_rate_index = (((7 as i32)) as u8);
__init[7].supported_HE20_rate[0][0] = (((1721 as i32)) as u16);
__init[7].supported_HE20_rate[0][1] = (((1625 as i32)) as u16);
__init[7].supported_HE20_rate[0][2] = (((1463 as i32)) as u16);
__init[7].supported_HE20_rate[1][0] = (0 as u16);
__init[7].supported_HE40_rate[0][0] = (((3441 as i32)) as u16);
__init[7].supported_HE40_rate[0][1] = (((3250 as i32)) as u16);
__init[7].supported_HE40_rate[0][2] = (((2925 as i32)) as u16);
__init[7].supported_HE40_rate[1][0] = (0 as u16);
__init[7].supported_HE80_rate[0][0] = (((7206 as i32)) as u16);
__init[7].supported_HE80_rate[0][1] = (((6806 as i32)) as u16);
__init[7].supported_HE80_rate[0][2] = (((6125 as i32)) as u16);
__init[7].supported_HE80_rate[1][0] = (0 as u16);
__init[7].supported_HE160_rate[0][0] = (((14412 as i32)) as u16);
__init[7].supported_HE160_rate[0][1] = (((13611 as i32)) as u16);
__init[7].supported_HE160_rate[0][2] = (((12250 as i32)) as u16);
__init[7].supported_HE160_rate[1][0] = (0 as u16);
__init[8].beacon_rate_index = (((8 as i32)) as u8);
__init[8].supported_HE20_rate[0][0] = (((2065 as i32)) as u16);
__init[8].supported_HE20_rate[0][1] = (((1950 as i32)) as u16);
__init[8].supported_HE20_rate[0][2] = (((1755 as i32)) as u16);
__init[8].supported_HE20_rate[1][0] = (0 as u16);
__init[8].supported_HE40_rate[0][0] = (((4129 as i32)) as u16);
__init[8].supported_HE40_rate[0][1] = (((3900 as i32)) as u16);
__init[8].supported_HE40_rate[0][2] = (((3510 as i32)) as u16);
__init[8].supported_HE40_rate[1][0] = (0 as u16);
__init[8].supported_HE80_rate[0][0] = (((8647 as i32)) as u16);
__init[8].supported_HE80_rate[0][1] = (((8167 as i32)) as u16);
__init[8].supported_HE80_rate[0][2] = (((7350 as i32)) as u16);
__init[8].supported_HE80_rate[1][0] = (0 as u16);
__init[8].supported_HE160_rate[0][0] = (((17294 as i32)) as u16);
__init[8].supported_HE160_rate[0][1] = (((16333 as i32)) as u16);
__init[8].supported_HE160_rate[0][2] = (((14700 as i32)) as u16);
__init[8].supported_HE160_rate[1][0] = (0 as u16);
__init[9].beacon_rate_index = (((9 as i32)) as u8);
__init[9].supported_HE20_rate[0][0] = (((2294 as i32)) as u16);
__init[9].supported_HE20_rate[0][1] = (((2167 as i32)) as u16);
__init[9].supported_HE20_rate[0][2] = (((1950 as i32)) as u16);
__init[9].supported_HE20_rate[1][0] = (0 as u16);
__init[9].supported_HE40_rate[0][0] = (((4588 as i32)) as u16);
__init[9].supported_HE40_rate[0][1] = (((4333 as i32)) as u16);
__init[9].supported_HE40_rate[0][2] = (((3900 as i32)) as u16);
__init[9].supported_HE40_rate[1][0] = (0 as u16);
__init[9].supported_HE80_rate[0][0] = (((9607 as i32)) as u16);
__init[9].supported_HE80_rate[0][1] = (((9074 as i32)) as u16);
__init[9].supported_HE80_rate[0][2] = (((8166 as i32)) as u16);
__init[9].supported_HE80_rate[1][0] = (0 as u16);
__init[9].supported_HE160_rate[0][0] = (((19215 as i32)) as u16);
__init[9].supported_HE160_rate[0][1] = (((18148 as i32)) as u16);
__init[9].supported_HE160_rate[0][2] = (((16333 as i32)) as u16);
__init[9].supported_HE160_rate[1][0] = (0 as u16);
__init[10].beacon_rate_index = (((10 as i32)) as u8);
__init[10].supported_HE20_rate[0][0] = (((2581 as i32)) as u16);
__init[10].supported_HE20_rate[0][1] = (((2438 as i32)) as u16);
__init[10].supported_HE20_rate[0][2] = (((2194 as i32)) as u16);
__init[10].supported_HE20_rate[1][0] = (0 as u16);
__init[10].supported_HE40_rate[0][0] = (((5162 as i32)) as u16);
__init[10].supported_HE40_rate[0][1] = (((4875 as i32)) as u16);
__init[10].supported_HE40_rate[0][2] = (((4388 as i32)) as u16);
__init[10].supported_HE40_rate[1][0] = (0 as u16);
__init[10].supported_HE80_rate[0][0] = (((10809 as i32)) as u16);
__init[10].supported_HE80_rate[0][1] = (((10208 as i32)) as u16);
__init[10].supported_HE80_rate[0][2] = (((9188 as i32)) as u16);
__init[10].supported_HE80_rate[1][0] = (0 as u16);
__init[10].supported_HE160_rate[0][0] = (((21618 as i32)) as u16);
__init[10].supported_HE160_rate[0][1] = (((20417 as i32)) as u16);
__init[10].supported_HE160_rate[0][2] = (((18375 as i32)) as u16);
__init[10].supported_HE160_rate[1][0] = (0 as u16);
__init[11].beacon_rate_index = (((11 as i32)) as u8);
__init[11].supported_HE20_rate[0][0] = (((2868 as i32)) as u16);
__init[11].supported_HE20_rate[0][1] = (((2708 as i32)) as u16);
__init[11].supported_HE20_rate[0][2] = (((2438 as i32)) as u16);
__init[11].supported_HE20_rate[1][0] = (0 as u16);
__init[11].supported_HE40_rate[0][0] = (((5735 as i32)) as u16);
__init[11].supported_HE40_rate[0][1] = (((5417 as i32)) as u16);
__init[11].supported_HE40_rate[0][2] = (((4875 as i32)) as u16);
__init[11].supported_HE40_rate[1][0] = (0 as u16);
__init[11].supported_HE80_rate[0][0] = (((12010 as i32)) as u16);
__init[11].supported_HE80_rate[0][1] = (((11343 as i32)) as u16);
__init[11].supported_HE80_rate[0][2] = (((10208 as i32)) as u16);
__init[11].supported_HE80_rate[1][0] = (0 as u16);
__init[11].supported_HE160_rate[0][0] = (((24019 as i32)) as u16);
__init[11].supported_HE160_rate[0][1] = (((22685 as i32)) as u16);
__init[11].supported_HE160_rate[0][2] = (((20416 as i32)) as u16);
__init[11].supported_HE160_rate[1][0] = (0 as u16);
__init[12].beacon_rate_index = (((12 as i32)) as u8);
__init[12].supported_HE20_rate[0][0] = (((3097 as i32)) as u16);
__init[12].supported_HE20_rate[0][1] = (((2925 as i32)) as u16);
__init[12].supported_HE20_rate[0][2] = (((2633 as i32)) as u16);
__init[12].supported_HE20_rate[1][0] = (0 as u16);
__init[12].supported_HE40_rate[0][0] = (((6194 as i32)) as u16);
__init[12].supported_HE40_rate[0][1] = (((5850 as i32)) as u16);
__init[12].supported_HE40_rate[0][2] = (((5265 as i32)) as u16);
__init[12].supported_HE40_rate[1][0] = (0 as u16);
__init[12].supported_HE80_rate[0][0] = (((12971 as i32)) as u16);
__init[12].supported_HE80_rate[0][1] = (((12250 as i32)) as u16);
__init[12].supported_HE80_rate[0][2] = (((11025 as i32)) as u16);
__init[12].supported_HE80_rate[1][0] = (0 as u16);
__init[12].supported_HE160_rate[0][0] = (((25941 as i32)) as u16);
__init[12].supported_HE160_rate[0][1] = (((24500 as i32)) as u16);
__init[12].supported_HE160_rate[0][2] = (((22050 as i32)) as u16);
__init[12].supported_HE160_rate[1][0] = (0 as u16);
__init[13].beacon_rate_index = (((13 as i32)) as u8);
__init[13].supported_HE20_rate[0][0] = (((3441 as i32)) as u16);
__init[13].supported_HE20_rate[0][1] = (((3250 as i32)) as u16);
__init[13].supported_HE20_rate[0][2] = (((2925 as i32)) as u16);
__init[13].supported_HE20_rate[1][0] = (0 as u16);
__init[13].supported_HE40_rate[0][0] = (((6882 as i32)) as u16);
__init[13].supported_HE40_rate[0][1] = (((6500 as i32)) as u16);
__init[13].supported_HE40_rate[0][2] = (((5850 as i32)) as u16);
__init[13].supported_HE40_rate[1][0] = (0 as u16);
__init[13].supported_HE80_rate[0][0] = (((14412 as i32)) as u16);
__init[13].supported_HE80_rate[0][1] = (((13611 as i32)) as u16);
__init[13].supported_HE80_rate[0][2] = (((12250 as i32)) as u16);
__init[13].supported_HE80_rate[1][0] = (0 as u16);
__init[13].supported_HE160_rate[0][0] = (((28824 as i32)) as u16);
__init[13].supported_HE160_rate[0][1] = (((27222 as i32)) as u16);
__init[13].supported_HE160_rate[0][2] = (((24500 as i32)) as u16);
__init[13].supported_HE160_rate[1][0] = (0 as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cstats_ops: cstats_tx_rx_ops = unsafe { { let mut __init: cstats_tx_rx_ops = core::mem::zeroed();
__init.cstats_send_data_to_usr = Some(hdd_cstats_send_data_to_userspace);
__init } };
}
use __globals::supported_data_rate;
use __globals::supported_mcs_rate_nss1;
use __globals::supported_mcs_rate_nss2;
use __globals::supported_vht_mcs_rate_nss1;
use __globals::supported_vht_mcs_rate_nss2;
use __globals::rssi_mcs_tbl;
use __globals::get_station_fw_request_needed;
pub use __globals::qca_wlan_vendor_ll_set_policy;
pub use __globals::qca_wlan_vendor_ll_get_policy;
pub use __globals::qca_wlan_vendor_ll_clr_policy;
pub use __globals::qca_wlan_vendor_ll_ext_policy;
use __globals::supported_he_mcs_rate_nss1;
use __globals::supported_he_mcs_rate_nss2;
pub use __globals::cstats_ops;

// source line 218
unsafe extern "C" fn wlan_hdd_is_he_mcs_12_13_supported(mut he_mcs_12_13_map: u16) -> bool {
    if (he_mcs_12_13_map) != 0 {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 242
#[inline(always)]
unsafe extern "C" fn hdd_map_he_gi_to_os(mut guard_interval: u32) -> u8 {
    match ((guard_interval) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u8);
        },
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
        3 => '__kf_sw_1: {
            return (((2 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (0 as u8);
        },
    }
    0 as u8
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_reset_bcn_rssi_history_stats(mut link_info: *mut wlan_hdd_link_info) {
    qdf_mem_zero((((((&raw mut ((*(link_info)).hdd_stats).bcn_rssi_his_stats)) as *mut bcn_his_info_stats)) as *mut core::ffi::c_void), (((80u64)) as u32));
}

// source line 270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_station_bcn_rssi_history(mut link_info: *mut wlan_hdd_link_info, mut bcn_rssi_stats: *mut bcn_his_info_stats) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_id: u8 = 0 as u8;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    if (((!(!(link_info).is_null()))) || ((!(!(bcn_rssi_stats).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    adapter = (*(link_info)).adapter;
    if (__hdd_validate_adapter(adapter, ((b"wlan_hdd_get_station_bcn_rssi_history\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(adapter)).device_mode) != ((0 as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_get_station_bcn_rssi_history\0".as_ptr()) as *const u8))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hdd context\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_station_bcn_rssi_history\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(ucfg_cp_stats_is_bcn_rssi_history_report_cfg_enable((*(hdd_ctx)).psoc))) {
        return ((22 as i32)).wrapping_neg();
    }
    if wlan_hdd_is_mlo_connection((*(adapter)).deflink) {
        link_id = ((hdd_cm_get_ieee_link_id(link_info, ((0 as i32)) != 0)) as u8);
        if ((((link_id) as i32)) == ((255 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        if ((link_info) != ((*(adapter)).deflink)) {
            return ((22 as i32)).wrapping_neg();
        }
    }
    qdf_mem_copy(((bcn_rssi_stats) as *mut core::ffi::c_void), (((((&raw mut ((*(link_info)).hdd_stats).bcn_rssi_his_stats)) as *mut bcn_his_info_stats)) as *const core::ffi::c_void), (((80u64)) as u32));
    return (0 as i32);
}

// source line 315
unsafe extern "C" fn hdd_dump_bcn_rssi_history(mut adapter: *mut hdd_adapter) {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut bcn_rssi_stats: bcn_his_info_stats = core::mem::zeroed::<bcn_his_info_stats>();
    let mut ret: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut info: [u8; 192] = core::mem::zeroed::<[u8; 192]>();
    let mut len: i32 = 0 as i32;
    {
        link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old }; }
            if !((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_1; }
            ret = wlan_hdd_get_station_bcn_rssi_history(link_info, (((&raw mut (bcn_rssi_stats))) as *mut bcn_his_info_stats));
            if (ret) != 0 {
                continue '__kf_loop_1;
            }
            len = (0 as i32);
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((10 as u64)))) { break '__kf_loop_2; }
                    let mut bcn_rssi_info: *mut bcn_his_info = (((((((&raw mut (bcn_rssi_stats).bcn_history)) as *mut bcn_his_info)).wrapping_offset((i) as isize))) as *mut bcn_his_info);
                    ret = scnprintf(((((&raw mut (info))) as *mut u8)).wrapping_offset((len) as isize), (((192u64)).wrapping_sub(((len) as u64))), ((b"%d 0x%x,\0".as_ptr()) as *const u8), (*(bcn_rssi_info)).bcn_rssi, (*(bcn_rssi_info)).bcn_tsf);
                    if ((ret) <= ((0 as i32))) {
                        break '__kf_loop_2;
                    }
                    { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
                    if ((((len) as u64)) >= ((172 as u64))) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"bcn_rssi_his vdev %d (rssi and tsf): %s\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((&raw mut (info))) as *mut u8));
                        len = (0 as i32);
                    }
                }
            }
            if ((len) > ((0 as i32))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"bcn_rssi_his vdev %d (rssi and tsf): %s\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((&raw mut (info))) as *mut u8));
            }
        }
    }
}

// source line 355
unsafe extern "C" fn copy_station_bcn_rssi_stats(mut psoc: *mut wlan_objmgr_psoc, mut adapter: *mut hdd_adapter, mut stats: *mut stats_event) {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut i: u8 = 0 as u8;
    if (!(ucfg_cp_stats_is_bcn_rssi_history_report_cfg_enable(psoc))) {
        return;
    }
    if (((!(((*(stats)).num_recv_bcn_stats) != 0))) || ((!(!((*(stats)).bcn_stats).is_null())))) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(stats)).num_recv_bcn_stats))) { break '__kf_loop_1; }
            let mut bcn_rssi_his_stats: *mut bcn_his_info_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bcn_his_info_stats);
            link_info = wlan_hdd_get_link_info_from_vdev(psoc, ((*((*(stats)).bcn_stats).wrapping_offset((i) as isize))).vdev_id);
            if (!(!(link_info).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"no link info found vdev %d\0".as_ptr()) as *const u8), ((((*((*(stats)).bcn_stats).wrapping_offset((i) as isize))).vdev_id) as i32));
                continue '__kf_loop_1;
            }
            bcn_rssi_his_stats = (((&raw mut ((*(link_info)).hdd_stats).bcn_rssi_his_stats)) as *mut bcn_his_info_stats);
            qdf_mem_copy((((((((((&raw mut (*(bcn_rssi_his_stats)).bcn_history)) as *mut bcn_his_info)).wrapping_offset(((0 as i32)) as isize))) as *mut bcn_his_info)) as *mut core::ffi::c_void), (((((((((&raw mut ((*((*(stats)).bcn_stats).wrapping_offset((i) as isize))).bcn_history)) as *mut bcn_his_info)).wrapping_offset(((0 as i32)) as isize))) as *mut bcn_his_info)) as *const core::ffi::c_void), (((80u64)) as u32));
        }
    }
    hdd_dump_bcn_rssi_history(adapter);
}

// source line 393
unsafe extern "C" fn copy_station_stats_to_adapter(mut link_info: *mut wlan_hdd_link_info, mut stats: *mut stats_event) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dynamic_cfg: *mut wlan_mlme_nss_chains = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    let mut tx_nss: u32 = 0 as u32;
    let mut rx_nss: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut he_mcs_12_13_map: u16 = 0 as u16;
    let mut is_he_mcs_12_13_supported: bool = false;
    let mut hdd_stats: *mut hdd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_stats);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    '__lbl_out: {
        ret = (0 as i32);
        adapter = (*(link_info)).adapter;
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((81 as i32)) as u32), ((b"copy_station_stats_to_adapter\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        hdd_stats = (((&raw mut (*(link_info)).hdd_stats)) as *mut hdd_stats);
        qdf_mem_copy((((((&raw mut ((*(hdd_stats)).summary_stat).retry_cnt)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).retry_cnt)) as *mut u32)) as *const core::ffi::c_void), (((16u64)) as u32));
        qdf_mem_copy((((((&raw mut ((*(hdd_stats)).summary_stat).multiple_retry_cnt)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).multiple_retry_cnt)) as *mut u32)) as *const core::ffi::c_void), (((16u64)) as u32));
        qdf_mem_copy((((((&raw mut ((*(hdd_stats)).summary_stat).tx_frm_cnt)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).tx_frm_cnt)) as *mut u32)) as *const core::ffi::c_void), (((16u64)) as u32));
        qdf_mem_copy((((((&raw mut ((*(hdd_stats)).summary_stat).fail_cnt)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).fail_cnt)) as *mut u32)) as *const core::ffi::c_void), (((16u64)) as u32));
        ((*(hdd_stats)).summary_stat).snr = (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).snr;
        ((*(hdd_stats)).summary_stat).rssi = (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).rssi;
        ((*(hdd_stats)).summary_stat).rx_frm_cnt = (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).rx_frm_cnt;
        ((*(hdd_stats)).summary_stat).frm_dup_cnt = (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).frm_dup_cnt;
        ((*(hdd_stats)).summary_stat).rts_fail_cnt = (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).rts_fail_cnt;
        ((*(hdd_stats)).summary_stat).ack_fail_cnt = (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).ack_fail_cnt;
        ((*(hdd_stats)).summary_stat).rts_succ_cnt = (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).rts_succ_cnt;
        ((*(hdd_stats)).summary_stat).rx_discard_cnt = (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).rx_discard_cnt;
        ((*(hdd_stats)).summary_stat).rx_error_cnt = (((*((*(stats)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats).rx_error_cnt;
        ((*(hdd_stats)).peer_stats).rx_count = (*((*(stats)).peer_adv_stats)).rx_count;
        ((*(hdd_stats)).peer_stats).rx_bytes = (*((*(stats)).peer_adv_stats)).rx_bytes;
        ((*(hdd_stats)).peer_stats).fcs_count = (*((*(stats)).peer_adv_stats)).fcs_count;
        ((*(adapter)).tx_power).tx_pwr = (*((*(stats)).pdev_stats)).max_pwr;
        ((*(adapter)).tx_power).tx_pwr_cached_timestamp = qdf_system_ticks_to_msecs(qdf_system_ticks());
        if !((*(stats)).vdev_extd_stats).is_null() {
            (*(link_info)).is_mlo_vdev_active = ((*((*(stats)).vdev_extd_stats).wrapping_offset(((0 as i32)) as isize))).is_mlo_vdev_active;
        }
        qdf_mem_copy((((((&raw mut ((*(hdd_stats)).per_chain_rssi_stats).rssi)) as *mut i8)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(stats)).vdev_chain_rssi).wrapping_offset(((0 as i32)) as isize))).chain_rssi)) as *mut i8)) as *const core::ffi::c_void), (((2u64)) as u32));
        (*(hdd_stats)).bcn_protect_stats = (*(stats)).bcn_protect_stats;
        copy_station_bcn_rssi_stats(wlan_vdev_get_psoc(vdev), adapter, stats);
        dynamic_cfg = mlme_get_dynamic_vdev_config(vdev);
        if (!(!(dynamic_cfg).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nss chain dynamic config NULL\0".as_ptr()) as *const u8), ((b"copy_station_stats_to_adapter\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        match ((hdd_conn_get_connected_band(link_info)) as i128) {
            1 => '__kf_sw_1: {
                tx_nss = (*((((&raw mut (*(dynamic_cfg)).tx_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                rx_nss = (*((((&raw mut (*(dynamic_cfg)).rx_nss)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                tx_nss = (*((((&raw mut (*(dynamic_cfg)).tx_nss)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                rx_nss = (*((((&raw mut (*(dynamic_cfg)).rx_nss)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                tx_nss = ((wlan_vdev_mlme_get_nss(vdev)) as u32);
                rx_nss = ((wlan_vdev_mlme_get_nss(vdev)) as u32);
            },
        }
        if ((rx_nss) > (((wlan_vdev_mlme_get_nss(vdev)) as u32))) {
            rx_nss = ((wlan_vdev_mlme_get_nss(vdev)) as u32);
        }
        ((*(hdd_stats)).class_a_stat).rx_nss = ((rx_nss) as u8);
        ((*(hdd_stats)).class_a_stat).rx_rate = (*(stats)).rx_rate;
        ((*(hdd_stats)).class_a_stat).tx_rx_rate_flags = (*(stats)).tx_rate_flags;
        he_mcs_12_13_map = wlan_vdev_mlme_get_he_mcs_12_13_map(vdev);
        is_he_mcs_12_13_supported = wlan_hdd_is_he_mcs_12_13_supported(he_mcs_12_13_map);
        ((*(hdd_stats)).class_a_stat).rx_mcs_index = ((sme_get_mcs_idx((((*(stats)).rx_rate) as u16), (*(stats)).tx_rate_flags, is_he_mcs_12_13_supported, (((&raw mut ((*(hdd_stats)).class_a_stat).rx_nss)) as *mut u8), (((&raw mut ((*(hdd_stats)).class_a_stat).rx_dcm)) as *mut u8), (((&raw mut ((*(hdd_stats)).class_a_stat).rx_gi)) as *mut u32), (((&raw mut ((*(hdd_stats)).class_a_stat).rx_mcs_rate_flags)) as *mut u32))) as u32);
        if (((((((*(hdd_stats)).class_a_stat).tx_rate_version) as i32)) != 0) || ((!((((*(hdd_stats)).class_a_stat).is_tx_rate_version_checked) != 0)))) {
            break '__lbl_out;
        }
        if ((tx_nss) > (((wlan_vdev_mlme_get_nss(vdev)) as u32))) {
            tx_nss = ((wlan_vdev_mlme_get_nss(vdev)) as u32);
        }
        ((*(hdd_stats)).class_a_stat).tx_nss = ((tx_nss) as u8);
        ((*(hdd_stats)).class_a_stat).tx_rate = (*(stats)).tx_rate;
        ((*(hdd_stats)).class_a_stat).tx_mcs_index = ((sme_get_mcs_idx((((*(stats)).tx_rate) as u16), (*(stats)).tx_rate_flags, is_he_mcs_12_13_supported, (((&raw mut ((*(hdd_stats)).class_a_stat).tx_nss)) as *mut u8), (((&raw mut ((*(hdd_stats)).class_a_stat).tx_dcm)) as *mut u8), (((&raw mut ((*(hdd_stats)).class_a_stat).tx_gi)) as *mut u32), (((&raw mut ((*(hdd_stats)).class_a_stat).tx_mcs_rate_flags)) as *mut u32))) as u32);
    } // label: out
    __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"copy_station_stats_to_adapter\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 535
unsafe extern "C" fn copy_station_big_data_stats_to_adapter(mut link_info: *mut wlan_hdd_link_info, mut stats: *mut big_data_stats_event) {
    let mut big_data_stats: *mut big_data_stats_event = (((&raw mut (*(link_info)).big_data_stats)) as *mut big_data_stats_event);
    (*(big_data_stats)).vdev_id = (*(stats)).vdev_id;
    (*(big_data_stats)).tsf_out_of_sync = (*(stats)).tsf_out_of_sync;
    (*(big_data_stats)).ani_level = (*(stats)).ani_level;
    (*(big_data_stats)).last_data_tx_pwr = (*(stats)).last_data_tx_pwr;
    (*(big_data_stats)).target_power_dsss = (*(stats)).target_power_dsss;
    (*(big_data_stats)).target_power_ofdm = (*(stats)).target_power_ofdm;
    (*(big_data_stats)).last_tx_data_rix = (*(stats)).last_tx_data_rix;
    (*(big_data_stats)).last_tx_data_rate_kbps = (*(stats)).last_tx_data_rate_kbps;
}

// source line 554
unsafe extern "C" fn hdd_update_station_stats_cached_timestamp(mut adapter: *mut hdd_adapter) {
    (*(adapter)).sta_stats_cached_timestamp = qdf_system_ticks_to_msecs(qdf_system_ticks());
}

// source line 580
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_qmi_get_sync_resume() -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_qmi_get_sync_resume\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"wlan_hdd_qmi_get_sync_resume\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_qmi_get_sync_resume\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*((*(hdd_ctx)).config)).is_qmi_stats_enabled)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"periodic stats over qmi is disabled\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (!(!(qdf_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf_ctx is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_qmi_get_sync_resume\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return pld_qmi_send_get((*(qdf_ctx)).dev);
}

// source line 607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_qmi_put_suspend() -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_qmi_put_suspend\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut qdf_ctx: *mut __qdf_device = ((__cds_get_context((((64 as i32)) as u32), ((b"wlan_hdd_qmi_put_suspend\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_qmi_put_suspend\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*((*(hdd_ctx)).config)).is_qmi_stats_enabled)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"periodic stats over qmi is disabled\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (!(!(qdf_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf_ctx is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_qmi_put_suspend\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return pld_qmi_send_put((*(qdf_ctx)).dev);
}

// source line 640
unsafe extern "C" fn hdd_get_link_info_by_bssid(mut hdd_ctx: *mut hdd_context, mut bssid: *const u8) -> *mut wlan_hdd_link_info {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut dbgid: u32 = (((62 as i32)) as u32);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if qdf_is_macaddr_zero(((((bssid) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_get_link_info_by_bssid\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_get_link_info_by_bssid\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            {
                link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old }; }
                    if !((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_2; }
                    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
                    if qdf_is_macaddr_equal(((((bssid) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                        hdd_adapter_dev_put_debug(adapter, dbgid);
                        if !(next_adapter).is_null() {
                            hdd_adapter_dev_put_debug(next_adapter, dbgid);
                        }
                        return link_info;
                    }
                }
            }
            hdd_adapter_dev_put_debug(adapter, dbgid);
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
}

// source line 677
unsafe extern "C" fn wlan_hdd_is_per_link_stats_supported(mut hdd_ctx: *mut hdd_context) -> bool {
    if (*(hdd_ctx)).is_mlo_per_link_stats_supported {
        return ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"mlo per link stats is not supported by FW\0".as_ptr()) as *const u8));
    return ((0 as i32)) != 0;
}

// source line 694
unsafe extern "C" fn wlan_hdd_get_bss_peer_mld_mac(mut link_info: *mut wlan_hdd_link_info, mut mld_mac: *mut qdf_mac_addr) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((81 as i32)) as u32), ((b"wlan_hdd_get_bss_peer_mld_mac\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_get_bss_peer_mld_mac\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = wlan_vdev_get_bss_peer_mld_mac(vdev, mld_mac);
    __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_get_bss_peer_mld_mac\0".as_ptr()) as *const u8));
    return status;
}

// source line 723
unsafe extern "C" fn wlan_hdd_copy_sinfo_to_link_info(mut link_info: *mut wlan_hdd_link_info, mut sinfo: *mut station_info) {
    let mut hdd_sinfo: *mut wlan_hdd_station_stats_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_station_stats_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut i: u8 = 0 as u8;
    let mut link_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(wlan_hdd_is_mlo_connection(link_info))) {
        return;
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    hdd_sinfo = (((&raw mut (*(link_info)).hdd_sinfo)) as *mut wlan_hdd_station_stats_info);
    (*(hdd_sinfo)).signal = (*(sinfo)).signal;
    (*(hdd_sinfo)).signal_avg = (*(sinfo)).signal_avg;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(hdd_sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize));
        }
    }
    qdf_mem_copy((((((&raw mut (*(hdd_sinfo)).txrate)) as *mut rate_info)) as *mut core::ffi::c_void), (((((&raw mut (*(sinfo)).txrate)) as *mut rate_info)) as *const core::ffi::c_void), (((14u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(hdd_sinfo)).rxrate)) as *mut rate_info)) as *mut core::ffi::c_void), (((((&raw mut (*(sinfo)).rxrate)) as *mut rate_info)) as *const core::ffi::c_void), (((14u64)) as u32));
    (*(hdd_sinfo)).rx_bytes = (*(sinfo)).rx_bytes;
    (*(hdd_sinfo)).tx_bytes = (*(sinfo)).tx_bytes;
    (*(hdd_sinfo)).rx_packets = (*(sinfo)).rx_packets;
    (*(hdd_sinfo)).tx_packets = (*(sinfo)).tx_packets;
    (*(hdd_sinfo)).tx_retries = (*(sinfo)).tx_retries;
    (*(hdd_sinfo)).tx_failed = (*(sinfo)).tx_failed;
    (*(hdd_sinfo)).rx_mpdu_count = (*(sinfo)).rx_mpdu_count;
    (*(hdd_sinfo)).fcs_err_count = (*(sinfo)).fcs_err_count;
    link_mac = (((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"copied sinfo for %pM into link_info\0".as_ptr()) as *const u8), link_mac);
}

// source line 769
unsafe extern "C" fn wlan_hdd_copy_hdd_stats_to_sinfo(mut sinfo: *mut station_info, mut hdd_sinfo: *mut wlan_hdd_station_stats_info) {
    let mut i: u8 = 0 as u8;
    (*(sinfo)).signal = (*(hdd_sinfo)).signal;
    (*(sinfo)).signal_avg = (*(hdd_sinfo)).signal_avg;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(hdd_sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize));
        }
    }
    if (!(((*(hdd_sinfo)).signal) != 0)) {
        (*(sinfo)).signal = ((((128 as i32)).wrapping_neg()) as i8);
        (*(sinfo)).signal_avg = ((((128 as i32)).wrapping_neg()) as i8);
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
                (*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize)) = ((((128 as i32)).wrapping_neg()) as i8);
            }
        }
    }
    qdf_mem_copy((((((&raw mut (*(sinfo)).txrate)) as *mut rate_info)) as *mut core::ffi::c_void), (((((&raw mut (*(hdd_sinfo)).txrate)) as *mut rate_info)) as *const core::ffi::c_void), (((14u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(sinfo)).rxrate)) as *mut rate_info)) as *mut core::ffi::c_void), (((((&raw mut (*(hdd_sinfo)).rxrate)) as *mut rate_info)) as *const core::ffi::c_void), (((14u64)) as u32));
    (*(sinfo)).rx_bytes = (*(hdd_sinfo)).rx_bytes;
    (*(sinfo)).tx_bytes = (*(hdd_sinfo)).tx_bytes;
    (*(sinfo)).rx_packets = (*(hdd_sinfo)).rx_packets;
    (*(sinfo)).tx_packets = (*(hdd_sinfo)).tx_packets;
    (*(sinfo)).tx_retries = (*(hdd_sinfo)).tx_retries;
    (*(sinfo)).tx_failed = (*(hdd_sinfo)).tx_failed;
    (*(sinfo)).rx_mpdu_count = (*(hdd_sinfo)).rx_mpdu_count;
    (*(sinfo)).fcs_err_count = (*(hdd_sinfo)).fcs_err_count;
    (*(sinfo)).filled = (*(hdd_sinfo)).filled;
}

// source line 809
unsafe extern "C" fn wlan_hdd_update_sinfo(mut sinfo: *mut station_info, mut link_info: *mut wlan_hdd_link_info) {
    let mut i: u8 = 0 as u8;
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid link_info\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_sinfo\0".as_ptr()) as *const u8));
        return;
    }
    wlan_hdd_copy_hdd_stats_to_sinfo(sinfo, (((&raw mut (*(link_info)).hdd_sinfo)) as *mut wlan_hdd_station_stats_info));
    if (((((*(link_info)).vdev_id) as i32)) == ((255 as i32))) {
        (*(sinfo)).signal = ((((128 as i32)).wrapping_neg()) as i8);
        (*(sinfo)).signal_avg = ((((128 as i32)).wrapping_neg()) as i8);
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize)) = ((((128 as i32)).wrapping_neg()) as i8);
            }
        }
    }
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((206225571724 as u64))); *__lp = __nv; __nv };
}

// source line 838
unsafe extern "C" fn wlan_hdd_get_mlo_links_count(mut adapter: *mut hdd_adapter, mut count: *mut u32) {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut num_links: u32 = (0 as u32);
    {
        link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old }; }
            if !((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_1; }
            if (((((*((*(link_info)).adapter)).device_mode) == ((((2 as i32)) as u32)))) || ((((*((*(link_info)).adapter)).device_mode) == ((0 as u32))))) {
                sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
                if ((((*(sta_ctx)).conn_info).ieee_link_id) != ((255 as i32))) {
                    { let __old = num_links; let __nv = (__old).wrapping_add(1); num_links = __nv; __old };
                }
            } else {
                if (((((*((*(link_info)).adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*((*(link_info)).adapter)).device_mode) == ((((3 as i32)) as u32))))) {
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        { let __old = num_links; let __nv = (__old).wrapping_add(1); num_links = __nv; __old };
                    }
                }
            }
        }
    }
    (*(count)) = num_links;
}

// source line 956
unsafe extern "C" fn put_wifi_rate_stat(mut stats: *mut wifi_rate_stat, mut vendor_event: *mut sk_buff) -> bool {
    if (((((((((((((((((((((nla_put_u8(vendor_event, (38 as i32), ((wifi_rate_info::__bf_get_preamble((((&raw mut (*(stats)).rate)) as *const wifi_rate_info))) as u8))) != 0) || ((nla_put_u8(vendor_event, (39 as i32), ((wifi_rate_info::__bf_get_nss((((&raw mut (*(stats)).rate)) as *const wifi_rate_info))) as u8))) != 0))) || ((nla_put_u8(vendor_event, (40 as i32), ((wifi_rate_info::__bf_get_bw((((&raw mut (*(stats)).rate)) as *const wifi_rate_info))) as u8))) != 0))) || ((nla_put_u8(vendor_event, (41 as i32), ((wifi_rate_info::__bf_get_rate_or_mcs_index((((&raw mut (*(stats)).rate)) as *const wifi_rate_info))) as u8))) != 0))) || ((nla_put_u32(vendor_event, (42 as i32), ((*(stats)).rate).bitrate)) != 0))) || ((nla_put_u32(vendor_event, (43 as i32), (*(stats)).tx_mpdu)) != 0))) || ((nla_put_u32(vendor_event, (44 as i32), (*(stats)).rx_mpdu)) != 0))) || ((nla_put_u32(vendor_event, (45 as i32), (*(stats)).mpdu_lost)) != 0))) || ((nla_put_u32(vendor_event, (46 as i32), (*(stats)).retries)) != 0))) || ((nla_put_u32(vendor_event, (47 as i32), (*(stats)).retries_short)) != 0))) || ((nla_put_u32(vendor_event, (48 as i32), (*(stats)).retries_long)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"put_wifi_rate_stat\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1006
unsafe extern "C" fn put_wifi_peer_rates(mut stats: *mut wifi_peer_info, mut vendor_event: *mut sk_buff) -> bool {
    let mut i: u32 = 0 as u32;
    let mut rate_stat: *mut wifi_rate_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_rate_stat);
    let mut nest_id: i32 = 0 as i32;
    let mut info: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut rates: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    if (!(((*(stats)).num_rate) != 0)) {
        return ((1 as i32)) != 0;
    }
    nest_id = (69 as i32);
    info = nla_nest_start(vendor_event, nest_id);
    if (!(!(info).is_null())) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(stats)).num_rate))) { break '__kf_loop_1; }
            rates = nla_nest_start(vendor_event, ((i) as i32));
            if (!(!(rates).is_null())) {
                return ((0 as i32)) != 0;
            }
            rate_stat = (((((((&raw mut (*(stats)).rate_stats)) as *mut wifi_rate_stat)).wrapping_offset((i) as isize))) as *mut wifi_rate_stat);
            if (!(put_wifi_rate_stat(rate_stat, vendor_event))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"put_wifi_peer_rates\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            nla_nest_end(vendor_event, rates);
        }
    }
    nla_nest_end(vendor_event, info);
    return ((1 as i32)) != 0;
}

// source line 1049
unsafe extern "C" fn wlan_hdd_put_mlo_link_iface_info(mut info: *mut wlan_hdd_mlo_iface_stats_info, mut skb: *mut sk_buff) -> bool {
    if (((((nla_put_u8(skb, (92 as i32), (*(info)).link_id)) != 0) || ((nla_put_u32(skb, (49 as i32), (*(info)).radio_id)) != 0))) || ((nla_put_u32(skb, (61 as i32), (*(info)).freq)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_hdd_put_mlo_link_iface_info failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_put_mlo_link_iface_info\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1076
unsafe extern "C" fn wlan_hdd_get_connected_link_info(mut link_info: *mut wlan_hdd_link_info, mut info: *mut wlan_hdd_mlo_iface_stats_info) {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    (*(info)).link_id = (((255 as i32)) as u8);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid link_info\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_connected_link_info\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*((*(link_info)).adapter)).device_mode) == ((((2 as i32)) as u32)))) || ((((*((*(link_info)).adapter)).device_mode) == ((0 as u32))))) {
        sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
        (*(info)).link_id = ((((*(sta_ctx)).conn_info).ieee_link_id) as u8);
        (*(info)).freq = ((*(sta_ctx)).conn_info).chan_freq;
    } else {
        if (((((((*((*(link_info)).adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*((*(link_info)).adapter)).device_mode) == ((((3 as i32)) as u32)))))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
            (*(info)).link_id = ((*(ap_ctx)).sap_config).link_id;
            (*(info)).freq = ((*(ap_ctx)).sap_config).chan_freq;
        }
    }
}

// source line 1111
unsafe extern "C" fn put_wifi_peer_info(mut stats: *mut wifi_peer_info, mut vendor_event: *mut sk_buff) -> bool {
    if (((((((nla_put_u32(vendor_event, (34 as i32), wmi_to_sir_peer_type((*(stats)).r#type))) != 0) || ((nla_put(vendor_event, (35 as i32), (6 as i32), (((((((((&raw mut ((*(stats)).peer_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put_u32(vendor_event, (36 as i32), (*(stats)).capabilities)) != 0))) || ((nla_put_u32(vendor_event, (37 as i32), (*(stats)).num_rate)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"put_wifi_peer_info\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return put_wifi_peer_rates(stats, vendor_event);
}

// source line 1140
unsafe extern "C" fn put_wifi_wmm_ac_stat(mut stats: *mut wmi_wmm_ac_stats, mut vendor_event: *mut sk_buff) -> bool {
    if (((((((((((((((((((((((((((((nla_put_u32(vendor_event, (18 as i32), (*(stats)).ac_type)) != 0) || ((nla_put_u32(vendor_event, (19 as i32), (*(stats)).tx_mpdu)) != 0))) || ((nla_put_u32(vendor_event, (20 as i32), (*(stats)).rx_mpdu)) != 0))) || ((nla_put_u32(vendor_event, (21 as i32), (*(stats)).tx_mcast)) != 0))) || ((nla_put_u32(vendor_event, (22 as i32), (*(stats)).rx_mcast)) != 0))) || ((nla_put_u32(vendor_event, (23 as i32), (*(stats)).rx_ampdu)) != 0))) || ((nla_put_u32(vendor_event, (24 as i32), (*(stats)).tx_ampdu)) != 0))) || ((nla_put_u32(vendor_event, (25 as i32), (*(stats)).mpdu_lost)) != 0))) || ((nla_put_u32(vendor_event, (26 as i32), (*(stats)).retries)) != 0))) || ((nla_put_u32(vendor_event, (27 as i32), (*(stats)).retries_short)) != 0))) || ((nla_put_u32(vendor_event, (28 as i32), (*(stats)).retries_long)) != 0))) || ((nla_put_u32(vendor_event, (29 as i32), (*(stats)).contention_time_min)) != 0))) || ((nla_put_u32(vendor_event, (30 as i32), (*(stats)).contention_time_max)) != 0))) || ((nla_put_u32(vendor_event, (31 as i32), (*(stats)).contention_time_avg)) != 0))) || ((nla_put_u32(vendor_event, (32 as i32), (*(stats)).contention_num_samples)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"put_wifi_wmm_ac_stat\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1202
unsafe extern "C" fn put_wifi_interface_info(mut stats: *mut wifi_interface_info, mut vendor_event: *mut sk_buff, mut link_info: *mut wlan_hdd_link_info) -> bool {
    if (((((*((*(link_info)).adapter)).device_mode) == ((((2 as i32)) as u32)))) || ((((*((*(link_info)).adapter)).device_mode) == ((0 as u32))))) {
        if (nla_put_u32(vendor_event, (11 as i32), (((*(stats)).state) as u32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"put_wifi_interface_info\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
    }
    if (((((((((((((((((nla_put_u32(vendor_event, (9 as i32), (((*(stats)).mode) as u32))) != 0) || ((nla_put(vendor_event, (10 as i32), (6 as i32), (((((&raw mut ((*(stats)).macAddr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put_u32(vendor_event, (12 as i32), (*(stats)).roaming)) != 0))) || ((nla_put_u32(vendor_event, (13 as i32), (*(stats)).capabilities)) != 0))) || ((nla_put(vendor_event, (14 as i32), ((strlen((((((&raw mut (*(stats)).ssid)) as *mut u8)) as *const u8))) as i32), (((((&raw mut (*(stats)).ssid)) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put(vendor_event, (15 as i32), (6 as i32), (((((&raw mut ((*(stats)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put(vendor_event, (16 as i32), (3 as i32), (((((&raw mut (*(stats)).apCountryStr)) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put(vendor_event, (17 as i32), (3 as i32), (((((&raw mut (*(stats)).countryStr)) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put_u8(vendor_event, (87 as i32), (*(stats)).time_slice_duty_cycle)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"put_wifi_interface_info\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1259
unsafe extern "C" fn put_wifi_iface_stats(mut if_stat: *mut wifi_interface_stats, mut num_peers: u32, mut vendor_event: *mut sk_buff, mut link_info: *mut wlan_hdd_link_info) -> bool {
    let mut i: i32 = (0 as i32);
    let mut wmm_info: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut wmm_stats: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut average_tsf_offset: u64 = 0 as u64;
    let mut link_stats: *mut wmi_iface_link_stats = (((&raw mut (*(if_stat)).link_stats)) as *mut wmi_iface_link_stats);
    if (!(put_wifi_interface_info((((&raw mut (*(if_stat)).info)) as *mut wifi_interface_info), vendor_event, link_info))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"put_wifi_iface_stats\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    average_tsf_offset = (((*(link_stats)).avg_bcn_spread_offset_high) as u64);
    average_tsf_offset = ((((average_tsf_offset) << (((32 as i32)) as u32))) | ((((*(link_stats)).avg_bcn_spread_offset_low) as u64)));
    if (((((((((((((((((((((((((((((((((((nla_put_u32(vendor_event, (76 as i32), (((2 as i32)) as u32))) != 0) || ((nla_put_u32(vendor_event, (33 as i32), num_peers)) != 0))) || ((nla_put_u32(vendor_event, (2 as i32), (*(link_stats)).beacon_rx)) != 0))) || ((nla_put_u32(vendor_event, (3 as i32), (*(link_stats)).mgmt_rx)) != 0))) || ((nla_put_u32(vendor_event, (4 as i32), (*(link_stats)).mgmt_action_rx)) != 0))) || ((nla_put_u32(vendor_event, (5 as i32), (*(link_stats)).mgmt_action_tx)) != 0))) || ((nla_put_u32(vendor_event, (6 as i32), (*(link_stats)).rssi_mgmt)) != 0))) || ((nla_put_u32(vendor_event, (7 as i32), (*(link_stats)).rssi_data)) != 0))) || ((nla_put_u32(vendor_event, (8 as i32), (*(link_stats)).rssi_ack)) != 0))) || ((nla_put_u32(vendor_event, (73 as i32), (*(link_stats)).is_leaky_ap)) != 0))) || ((nla_put_u32(vendor_event, (74 as i32), (*(link_stats)).avg_rx_frms_leaked)) != 0))) || ((nla_put_u32(vendor_event, (75 as i32), (*(link_stats)).rx_leak_window)) != 0))) || ((nla_put_s32(vendor_event, (90 as i32), (*(link_stats)).nf_cal_val)) != 0))) || ((hdd_wlan_nla_put_u64(vendor_event, (72 as i32), average_tsf_offset)) != 0))) || ((nla_put_u32(vendor_event, (79 as i32), (*(if_stat)).rts_succ_cnt)) != 0))) || ((nla_put_u32(vendor_event, (80 as i32), (*(if_stat)).rts_fail_cnt)) != 0))) || ((nla_put_u32(vendor_event, (81 as i32), (*(if_stat)).ppdu_succ_cnt)) != 0))) || ((nla_put_u32(vendor_event, (82 as i32), (*(if_stat)).ppdu_fail_cnt)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"put_wifi_iface_stats\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    wmm_info = nla_nest_start(vendor_event, (70 as i32));
    if (!(!(wmm_info).is_null())) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            wmm_stats = nla_nest_start(vendor_event, i);
            if (!(!(wmm_stats).is_null())) {
                return ((0 as i32)) != 0;
            }
            if (!(put_wifi_wmm_ac_stat((((((((&raw mut (*(if_stat)).ac_stats)) as *mut wmi_wmm_ac_stats)).wrapping_offset((i) as isize))) as *mut wmi_wmm_ac_stats), vendor_event))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put_wifi_wmm_ac_stat Fail\0".as_ptr()) as *const u8), ((b"put_wifi_iface_stats\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            nla_nest_end(vendor_event, wmm_stats);
        }
    }
    nla_nest_end(vendor_event, wmm_info);
    if (((nla_put_u32(vendor_event, (88 as i32), ((*(if_stat)).powersave_stats).tot_tim_bcn)) != 0) || ((nla_put_u32(vendor_event, (89 as i32), ((*(if_stat)).powersave_stats).tot_err_tim_bcn)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put powersave_stat fail\0".as_ptr()) as *const u8), ((b"put_wifi_iface_stats\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1376
unsafe extern "C" fn hdd_map_device_to_ll_iface_mode(mut device_mode: i32) -> u32 {
    match ((device_mode) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_interface_info(mut link_info: *mut wlan_hdd_link_info, mut info: *mut wifi_interface_info) -> bool {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    (*(info)).mode = ((hdd_map_device_to_ll_iface_mode((((*(adapter)).device_mode) as i32))) as u8);
    mac = hdd_adapter_get_link_mac_addr(link_info);
    if (!(!(mac).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid HDD link info\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    qdf_copy_macaddr((((&raw mut (*(info)).macAddr)) as *mut qdf_mac_addr), ((mac) as *const qdf_mac_addr));
    if (((((((0 as u32)) == ((*(adapter)).device_mode))) || ((((((2 as i32)) as u32)) == ((*(adapter)).device_mode))))) || ((((((7 as i32)) as u32)) == ((*(adapter)).device_mode)))) {
        sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
        if (((((0 as u32)) == ((*(adapter)).device_mode))) && ((((((*(link_info)).vdev_id) as i32)) == ((255 as i32))))) {
            (*(info)).state = (((3 as i32)) as u8);
        } else {
            if hdd_cm_is_disconnected(link_info) {
                (*(info)).state = (0 as u8);
            } else {
                if hdd_cm_is_connecting(link_info) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Session ID %d, Connection is in progress\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                    (*(info)).state = (((2 as i32)) as u8);
                } else {
                    if hdd_cm_is_vdev_associated(link_info) {
                        if (!((((*(sta_ctx)).conn_info).is_authenticated) != 0)) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: client %pM is in the middle of WPS/EAPOL exchange.\0".as_ptr()) as *const u8), ((b"hdd_get_interface_info\0".as_ptr()) as *const u8), (((&raw mut (*(mac)).bytes)) as *mut u8));
                            (*(info)).state = (((1 as i32)) as u8);
                        } else {
                            (*(info)).state = (((3 as i32)) as u8);
                        }
                    }
                }
            }
        }
        if (((((*(info)).state) as i32)) == ((3 as i32))) {
            qdf_copy_macaddr((((&raw mut (*(info)).bssid)) as *mut qdf_mac_addr), (((((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            qdf_mem_copy((((((&raw mut (*(info)).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((((*(sta_ctx)).conn_info).ssid).SSID).ssId)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((((*(sta_ctx)).conn_info).ssid).SSID).length)) as *const u8)) as u32));
            (*((((&raw mut (*(info)).ssid)) as *mut u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut ((((*(sta_ctx)).conn_info).ssid).SSID).length)) as *const u8)) as isize)) = (0 as u8);
        }
    }
    if (((((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        config = (((&raw mut (((*(link_info)).session).ap).sap_config)) as *mut sap_config);
        qdf_copy_macaddr((((&raw mut (*(info)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(config)).self_macaddr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    }
    wlan_reg_get_cc_and_src((*((*(adapter)).hdd_ctx)).psoc, (((&raw mut (*(info)).countryStr)) as *mut u8));
    wlan_reg_get_cc_and_src((*((*(adapter)).hdd_ctx)).psoc, (((&raw mut (*(info)).apCountryStr)) as *mut u8));
    return ((1 as i32)) != 0;
}

// source line 1470
unsafe extern "C" fn hdd_cache_ll_iface_stats(mut hdd_ctx: *mut hdd_context, mut if_stat: *mut wifi_interface_stats) {
    let mut link_info: *mut wlan_hdd_link_info = hdd_get_link_info_by_vdev(hdd_ctx, (((*(if_stat)).vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid link_info. Unable to cache mlo iface stats\0".as_ptr()) as *const u8), ((b"hdd_cache_ll_iface_stats\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Copying iface stats for vdev_id[%u] into link_info\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
    (*(link_info)).ll_iface_stats = (*(if_stat));
}

// source line 1501
unsafe extern "C" fn wlan_hdd_update_wmm_ac_stats(mut link_info: *mut wlan_hdd_link_info, mut if_stat: *mut wifi_interface_stats, mut update_contention_stats: bool) {
    let mut i: i32 = 0 as i32;
    let mut hdd_ac_stats: *mut wmi_wmm_ac_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_wmm_ac_stats);
    let mut stats: *mut wmi_wmm_ac_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_wmm_ac_stats);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            hdd_ac_stats = (((((((&raw mut ((*(link_info)).ll_iface_stats).ac_stats)) as *mut wmi_wmm_ac_stats)).wrapping_offset((i) as isize))) as *mut wmi_wmm_ac_stats);
            stats = (((((((&raw mut (*(if_stat)).ac_stats)) as *mut wmi_wmm_ac_stats)).wrapping_offset((i) as isize))) as *mut wmi_wmm_ac_stats);
            (*(stats)).ac_type = (*(hdd_ac_stats)).ac_type;
            { let __lp = ((&raw mut (*(stats)).tx_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(hdd_ac_stats)).tx_mpdu); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(stats)).rx_mpdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(hdd_ac_stats)).rx_mpdu); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(stats)).tx_mcast)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(hdd_ac_stats)).tx_mcast); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(stats)).rx_mcast)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(hdd_ac_stats)).rx_mcast); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(stats)).rx_ampdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(hdd_ac_stats)).rx_ampdu); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(stats)).tx_ampdu)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(hdd_ac_stats)).tx_ampdu); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(stats)).mpdu_lost)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(hdd_ac_stats)).mpdu_lost); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(stats)).retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(hdd_ac_stats)).retries); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(stats)).retries_short)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(hdd_ac_stats)).retries_short); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(stats)).retries_long)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(hdd_ac_stats)).retries_long); *__lp = __nv; __nv };
            if (!(update_contention_stats)) {
                continue '__kf_loop_1;
            }
            (*(stats)).contention_time_min = (*(hdd_ac_stats)).contention_time_min;
            (*(stats)).contention_time_max = (*(hdd_ac_stats)).contention_time_max;
            (*(stats)).contention_time_avg = (*(hdd_ac_stats)).contention_time_avg;
            (*(stats)).contention_num_samples = (*(hdd_ac_stats)).contention_num_samples;
        }
    }
}

// source line 1541
unsafe extern "C" fn wlan_hdd_update_iface_stats_info(mut link_info: *mut wlan_hdd_link_info, mut if_stat: *mut wifi_interface_stats, mut update_stats: bool) {
    let mut hdd_stats: *mut wmi_iface_link_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_iface_link_stats);
    let mut stats: *mut wmi_iface_link_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_iface_link_stats);
    hdd_stats = (((&raw mut ((*(link_info)).ll_iface_stats).link_stats)) as *mut wmi_iface_link_stats);
    stats = (((&raw mut (*(if_stat)).link_stats)) as *mut wmi_iface_link_stats);
    if (!(update_stats)) {
        wlan_hdd_update_wmm_ac_stats(link_info, if_stat, update_stats);
        return;
    }
    (*(stats)).beacon_rx = (*(hdd_stats)).beacon_rx;
    (*(stats)).mgmt_rx = (*(hdd_stats)).mgmt_rx;
    (*(stats)).mgmt_action_rx = (*(hdd_stats)).mgmt_action_rx;
    (*(stats)).mgmt_action_tx = (*(hdd_stats)).mgmt_action_tx;
    (*(stats)).rssi_mgmt = (*(hdd_stats)).rssi_mgmt;
    (*(stats)).rssi_data = (*(hdd_stats)).rssi_data;
    (*(stats)).rssi_ack = (*(hdd_stats)).rssi_ack;
    (*(stats)).avg_bcn_spread_offset_low = (*(hdd_stats)).avg_bcn_spread_offset_low;
    (*(stats)).avg_bcn_spread_offset_high = (*(hdd_stats)).avg_bcn_spread_offset_high;
    (*(stats)).is_leaky_ap = (*(hdd_stats)).is_leaky_ap;
    (*(stats)).avg_rx_frms_leaked = (*(hdd_stats)).avg_rx_frms_leaked;
    (*(stats)).rx_leak_window = (*(hdd_stats)).rx_leak_window;
    (*(stats)).nf_cal_val = (*(hdd_stats)).nf_cal_val;
    (*(stats)).num_peers = (*(hdd_stats)).num_peers;
    (*(stats)).num_ac = (*(hdd_stats)).num_ac;
    (*(if_stat)).rts_succ_cnt = ((*(link_info)).ll_iface_stats).rts_succ_cnt;
    (*(if_stat)).rts_fail_cnt = ((*(link_info)).ll_iface_stats).rts_fail_cnt;
    (*(if_stat)).ppdu_succ_cnt = ((*(link_info)).ll_iface_stats).ppdu_succ_cnt;
    (*(if_stat)).ppdu_fail_cnt = ((*(link_info)).ll_iface_stats).ppdu_fail_cnt;
    ((*(if_stat)).powersave_stats).tot_tim_bcn = (((*(link_info)).ll_iface_stats).powersave_stats).tot_tim_bcn;
    ((*(if_stat)).powersave_stats).tot_err_tim_bcn = (((*(link_info)).ll_iface_stats).powersave_stats).tot_err_tim_bcn;
    wlan_hdd_update_wmm_ac_stats(link_info, if_stat, update_stats);
}

// source line 1594
unsafe extern "C" fn wlan_hdd_copy_mlo_peer_stats(mut adapter: *mut hdd_adapter, mut peer_stat: *mut wifi_peer_stat) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut num_rate: u8 = 0 as u8;
    let mut peer_info: *mut wifi_peer_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_peer_info);
    let mut rate_stat: *mut wifi_rate_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_rate_stat);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    if (!(!(peer_stat).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mlo peer stats\0".as_ptr()) as *const u8), ((b"wlan_hdd_copy_mlo_peer_stats\0".as_ptr()) as *const u8));
        return;
    }
    if (!(((*(peer_stat)).num_peers) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No mlo peers\0".as_ptr()) as *const u8), ((b"wlan_hdd_copy_mlo_peer_stats\0".as_ptr()) as *const u8));
        return;
    }
    peer_info = (((&raw mut (*(peer_stat)).peer_info)) as *mut wifi_peer_info);
    {
        link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old }; }
            if !((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_1; }
            sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
            ((*(link_info)).mlo_peer_info).link_id = ((((*(sta_ctx)).conn_info).ieee_link_id) as u32);
            if ((*(link_info)).mlo_peer_info).stats_cached {
                continue '__kf_loop_1;
            }
            qdf_mem_copy((((((&raw mut ((*(link_info)).mlo_peer_info).peer_mac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut ((*(sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            ((*(link_info)).mlo_peer_info).r#type = (*(peer_info)).r#type;
            ((*(link_info)).mlo_peer_info).num_rate = (((16 as i32)) as u32);
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((16 as i32)))) { break '__kf_loop_2; }
                    qdf_mem_zero((((((((((&raw mut ((*(link_info)).mlo_peer_info).rate_stats)) as *mut wifi_rate_stat)).wrapping_offset((j) as isize))) as *mut wifi_rate_stat)) as *mut core::ffi::c_void), (((32u64)) as u32));
                }
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Default values for standby link %pM\0".as_ptr()) as *const u8), (((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8));
        }
    }
    {
        i = (((1 as i32)) as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) <= ((*(peer_stat)).num_peers))) { break '__kf_loop_3; }
            link_info = hdd_get_link_info_by_bssid((*(adapter)).hdd_ctx, (((((&raw mut ((*(peer_info)).peer_macaddr).bytes)) as *mut u8)) as *const u8));
            if (!(!(link_info).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid link_info\0".as_ptr()) as *const u8), ((b"wlan_hdd_copy_mlo_peer_stats\0".as_ptr()) as *const u8));
                continue '__kf_loop_3;
            }
            num_rate = (((*(peer_info)).num_rate) as u8);
            if ((((num_rate) as i32)) > ((16 as i32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: For peer %pM got %u rate stats, expected %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_copy_mlo_peer_stats\0".as_ptr()) as *const u8), (((&raw mut ((*(peer_info)).peer_macaddr).bytes)) as *mut u8), ((num_rate) as i32), (16 as i32));
                return;
            }
            ((*(link_info)).mlo_peer_info).r#type = (*(peer_info)).r#type;
            qdf_mem_copy((((((&raw mut ((*(link_info)).mlo_peer_info).peer_mac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(peer_info)).peer_macaddr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            ((*(link_info)).mlo_peer_info).capabilities = (*(peer_info)).capabilities;
            ((*(link_info)).mlo_peer_info).num_rate = (*(peer_info)).num_rate;
            wlan_hdd_peer_info::__fld_set_power_saving((((&raw mut (*(link_info)).mlo_peer_info)) as *mut wlan_hdd_peer_info), wifi_peer_info::__fld_get_power_saving(((peer_info) as *const wifi_peer_info)));
            {
                j = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((num_rate) as i32)))) { break '__kf_loop_4; }
                    rate_stat = (((((((&raw mut (*(peer_info)).rate_stats)) as *mut wifi_rate_stat)).wrapping_offset((j) as isize))) as *mut wifi_rate_stat);
                    qdf_mem_copy((((((((((&raw mut ((*(link_info)).mlo_peer_info).rate_stats)) as *mut wifi_rate_stat)).wrapping_offset((j) as isize))) as *mut wifi_rate_stat)) as *mut core::ffi::c_void), ((rate_stat) as *const core::ffi::c_void), (((32u64)) as u32));
                }
            }
            ((*(link_info)).mlo_peer_info).stats_cached = ((1 as i32)) != 0;
            peer_info = (((((((((&raw mut (*(peer_stat)).peer_info)) as *mut wifi_peer_info)) as *mut u8)).wrapping_offset((((((i) as u64)).wrapping_mul((20u64)))) as isize)).wrapping_offset((((((num_rate) as u64)).wrapping_mul((32u64)))) as isize)) as *mut wifi_peer_info);
        }
    }
    __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Copied MLO Peer stats into link_info\0".as_ptr()) as *const u8));
}

// source line 1693
unsafe extern "C" fn wlan_hdd_put_mlo_peer_info(mut link_info: *mut wlan_hdd_link_info, mut skb: *mut sk_buff) -> bool {
    let mut rate_stat: *mut wifi_rate_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_rate_stat);
    let mut rate_nest: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut rates: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut rate_nest_id: i32 = (69 as i32);
    let mut i: u8 = 0 as u8;
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid link_info\0".as_ptr()) as *const u8), ((b"wlan_hdd_put_mlo_peer_info\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((((((nla_put_u32(skb, (34 as i32), wmi_to_sir_peer_type(((*(link_info)).mlo_peer_info).r#type))) != 0) || ((nla_put(skb, (35 as i32), (6 as i32), (((((((((&raw mut (((*(link_info)).mlo_peer_info).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put_u32(skb, (36 as i32), ((*(link_info)).mlo_peer_info).capabilities)) != 0))) || ((nla_put_u32(skb, (37 as i32), ((*(link_info)).mlo_peer_info).num_rate)) != 0))) || ((nla_put_u8(skb, (92 as i32), ((((*(link_info)).mlo_peer_info).link_id) as u8))) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put mlo peer info fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_put_mlo_peer_info\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!((((*(link_info)).mlo_peer_info).num_rate) != 0)) {
        return ((1 as i32)) != 0;
    }
    rate_nest = nla_nest_start(skb, rate_nest_id);
    if (!(!(rate_nest).is_null())) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*(link_info)).mlo_peer_info).num_rate))) { break '__kf_loop_1; }
            rates = nla_nest_start(skb, ((i) as i32));
            if (!(!(rates).is_null())) {
                return ((0 as i32)) != 0;
            }
            rate_stat = (((((((&raw mut ((*(link_info)).mlo_peer_info).rate_stats)) as *mut wifi_rate_stat)).wrapping_offset((i) as isize))) as *mut wifi_rate_stat);
            if (!(put_wifi_rate_stat(rate_stat, skb))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_put_mlo_peer_info\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            nla_nest_end(skb, rates);
        }
    }
    nla_nest_end(skb, rate_nest);
    return ((1 as i32)) != 0;
}

// source line 1756
unsafe extern "C" fn wlan_hdd_send_mlo_ll_peer_stats_to_user(mut adapter: *mut hdd_adapter) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut peers: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut peer_nest: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut info: wlan_hdd_mlo_iface_stats_info = core::mem::zeroed::<wlan_hdd_mlo_iface_stats_info>();
    let mut peer_nest_id: i32 = 0 as i32;
    let mut num_peers: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    '__lbl_exit: {
        info = { let mut __init: wlan_hdd_mlo_iface_stats_info = core::mem::zeroed();
__init.link_id = (0 as u8);
__init };
        peer_nest_id = (68 as i32);
        i = (0 as u8);
        wlan_hdd_get_mlo_links_count(adapter, (((&raw mut (num_peers))) as *mut u32));
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"WMI_MLO_LINK_STATS_PEER. Num Peers: %u\0".as_ptr()) as *const u8), num_peers);
        if (!((num_peers) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No mlo peers\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_peer_stats_to_user\0".as_ptr()) as *const u8));
            return;
        }
        skb = cfg80211_vendor_cmd_alloc_reply_skb((*((*(adapter)).hdd_ctx)).wiphy, (4096 as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_peer_stats_to_user\0".as_ptr()) as *const u8));
            return;
        }
        if (((((nla_put_u32(skb, (76 as i32), (((3 as i32)) as u32))) != 0) || ((nla_put_u32(skb, (71 as i32), (*((*(adapter)).hdd_ctx)).more_peer_data)) != 0))) || ((nla_put_u32(skb, (33 as i32), num_peers)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_peer_stats_to_user\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        peer_nest = nla_nest_start(skb, peer_nest_id);
        if (!(!(peer_nest).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_peer_stats_to_user\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        {
            link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old }; }
                if !((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_1; }
                wlan_hdd_get_connected_link_info(link_info, (((&raw mut (info))) as *mut wlan_hdd_mlo_iface_stats_info));
                if (((((info).link_id) as i32)) == ((255 as i32))) {
                    continue '__kf_loop_1;
                }
                peers = nla_nest_start(skb, ((i) as i32));
                if (!(!(peers).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_peer_stats_to_user\0".as_ptr()) as *const u8));
                    break '__lbl_exit;
                }
                if (!(wlan_hdd_put_mlo_peer_info(link_info, skb))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put_wifi_peer_info fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_peer_stats_to_user\0".as_ptr()) as *const u8));
                    break '__lbl_exit;
                }
                nla_nest_end(skb, peers);
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            }
        }
        nla_nest_end(skb, peer_nest);
        cfg80211_vendor_cmd_reply(skb);
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Sent %u MLO Peer stats to User Space\0".as_ptr()) as *const u8), ((i) as i32));
        return;
    } // label: exit
    kfree_skb(skb);
}

// source line 2046
unsafe extern "C" fn wlan_hdd_send_mlo_ll_iface_stats_to_user(mut adapter: *mut hdd_adapter) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut num_links: u32 = 0 as u32;
    let mut per_link_peers: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut rssi: i8 = 0 as i8;
    let mut cumulative_if_stat: wifi_interface_stats = core::mem::zeroed::<wifi_interface_stats>();
    let mut info: wlan_hdd_mlo_iface_stats_info = core::mem::zeroed::<wlan_hdd_mlo_iface_stats_info>();
    let mut stats: *mut wifi_interface_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_interface_stats);
    let mut iface_info: *mut wifi_interface_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_interface_info);
    let mut update_stats: bool = false;
    let mut status: u32 = 0 as u32;
    let mut ml_iface_nest: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut ml_iface_links: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut netdev_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut rssi_data: i8 = 0 as i8;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_err: {
        hdd_ctx = (*(adapter)).hdd_ctx;
        i = (0 as u8);
        rssi = ((((128 as i32)).wrapping_neg()) as i8);
        cumulative_if_stat = { let mut __init: wifi_interface_stats = core::mem::zeroed();
__init };
        info = { let mut __init: wlan_hdd_mlo_iface_stats_info = core::mem::zeroed();
__init.link_id = (0 as u8);
__init };
        if (!(wlan_hdd_is_mlo_connection((*(adapter)).deflink))) {
            return;
        }
        if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_send_mlo_ll_iface_stats_to_user\0".as_ptr()) as *const u8))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hdd context\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_iface_stats_to_user\0".as_ptr()) as *const u8));
            return;
        }
        skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, (4096 as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_iface_stats_to_user\0".as_ptr()) as *const u8));
            return;
        }
        wlan_hdd_get_mlo_links_count(adapter, (((&raw mut (num_links))) as *mut u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"WMI_MLO_LINK_STATS_IFACE Data. Num_links = %u\0".as_ptr()) as *const u8), num_links);
        {
            link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old }; }
                if !((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_1; }
                wlan_hdd_get_connected_link_info(link_info, (((&raw mut (info))) as *mut wlan_hdd_mlo_iface_stats_info));
                if (((((info).link_id) as i32)) == ((255 as i32))) {
                    continue '__kf_loop_1;
                }
                rssi_data = (((((*(link_info)).ll_iface_stats).link_stats).rssi_data) as i8);
                if (((((((*((*(link_info)).adapter)).device_mode) == ((((3 as i32)) as u32)))) || ((((*((*(link_info)).adapter)).device_mode) == ((((1 as i32)) as u32)))))) && (((((rssi) as i32)) <= (((rssi_data) as i32))))) {
                    rssi = rssi_data;
                    update_stats = ((1 as i32)) != 0;
                    if (!(hdd_get_interface_info(link_info, (((&raw mut (cumulative_if_stat).info)) as *mut wifi_interface_info)))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get iface info for link %u\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_iface_stats_to_user\0".as_ptr()) as *const u8), (((info).link_id) as i32));
                        break '__lbl_err;
                    }
                } else {
                    if ((((((rssi_data) as i32)) != ((0 as i32)))) && (((((rssi) as i32)) <= (((rssi_data) as i32))))) {
                        rssi = rssi_data;
                        update_stats = ((1 as i32)) != 0;
                        if (!(hdd_get_interface_info(link_info, (((&raw mut (cumulative_if_stat).info)) as *mut wifi_interface_info)))) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get iface info for link %u\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_iface_stats_to_user\0".as_ptr()) as *const u8), (((info).link_id) as i32));
                            break '__lbl_err;
                        }
                    } else {
                        update_stats = ((0 as i32)) != 0;
                    }
                }
                iface_info = (((&raw mut ((*(link_info)).ll_iface_stats).info)) as *mut wifi_interface_info);
                if (!(hdd_get_interface_info(link_info, iface_info))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get iface info failed for link %u\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_iface_stats_to_user\0".as_ptr()) as *const u8), (((info).link_id) as i32));
                    break '__lbl_err;
                }
                wlan_hdd_update_iface_stats_info(link_info, (((&raw mut (cumulative_if_stat))) as *mut wifi_interface_stats), update_stats);
            }
        }
        netdev_addr = hdd_adapter_get_netdev_mac_addr(adapter);
        qdf_copy_macaddr((((&raw mut ((cumulative_if_stat).info).macAddr)) as *mut qdf_mac_addr), ((netdev_addr) as *const qdf_mac_addr));
        status = wlan_hdd_get_bss_peer_mld_mac((*(adapter)).deflink, (((&raw mut ((cumulative_if_stat).info).bssid)) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_iface_stats: failed to get bss peer_mld_mac\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_iface_stats_to_user\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        }
        if (!(put_wifi_iface_stats((((&raw mut (cumulative_if_stat))) as *mut wifi_interface_stats), num_links, skb, (*(adapter)).deflink))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put_wifi_iface_stats fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_iface_stats_to_user\0".as_ptr()) as *const u8));
            break '__lbl_err;
        }
        ml_iface_nest = nla_nest_start(skb, (93 as i32));
        if (!(!(ml_iface_nest).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Nesting mlo iface stats info failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_iface_stats_to_user\0".as_ptr()) as *const u8));
            break '__lbl_err;
        }
        {
            link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old }; }
                if !((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_2; }
                wlan_hdd_get_connected_link_info(link_info, (((&raw mut (info))) as *mut wlan_hdd_mlo_iface_stats_info));
                if (((((info).link_id) as i32)) == ((255 as i32))) {
                    continue '__kf_loop_2;
                }
                ml_iface_links = nla_nest_start(skb, ((i) as i32));
                if (!(!(ml_iface_links).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: per link mlo iface stats failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_iface_stats_to_user\0".as_ptr()) as *const u8));
                    break '__lbl_err;
                }
                stats = (((&raw mut (*(link_info)).ll_iface_stats)) as *mut wifi_interface_stats);
                per_link_peers = ((*(stats)).link_stats).num_peers;
                if (!(wlan_hdd_put_mlo_link_iface_info((((&raw mut (info))) as *mut wlan_hdd_mlo_iface_stats_info), skb))) {
                    break '__lbl_err;
                }
                if (!(put_wifi_iface_stats(stats, per_link_peers, skb, link_info))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put iface stats failed for link[%u]\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_mlo_ll_iface_stats_to_user\0".as_ptr()) as *const u8), (((info).link_id) as i32));
                    break '__lbl_err;
                }
                nla_nest_end(skb, ml_iface_links);
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            }
        }
        nla_nest_end(skb, ml_iface_nest);
        cfg80211_vendor_cmd_reply(skb);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Sent mlo interface stats to userspace\0".as_ptr()) as *const u8));
        return;
    } // label: err
    kfree_skb(skb);
}

// source line 2221
unsafe extern "C" fn hdd_link_layer_process_peer_stats(mut adapter: *mut hdd_adapter, mut more_data: u32, mut peer_stat: *mut wifi_peer_stat) {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut peer_info: *mut wifi_peer_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_peer_info);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut i: i32 = 0 as i32;
    let mut nestid: i32 = 0 as i32;
    let mut peers: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut num_rate: i32 = 0 as i32;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_link_layer_process_peer_stats\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    if (((((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32)))))) && ((((wlan_hdd_is_mlo_connection((*(adapter)).deflink)) as i32)) != 0)) {
        wlan_hdd_copy_mlo_peer_stats(adapter, peer_stat);
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"LL_STATS_PEER_ALL : num_peers %u, more data = %u\0".as_ptr()) as *const u8), (*(peer_stat)).num_peers, more_data);
    skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, (4096 as i32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_link_layer_process_peer_stats\0".as_ptr()) as *const u8));
        return;
    }
    if (((((nla_put_u32(skb, (76 as i32), (((3 as i32)) as u32))) != 0) || ((nla_put_u32(skb, (71 as i32), more_data)) != 0))) || ((nla_put_u32(skb, (33 as i32), (*(peer_stat)).num_peers)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_link_layer_process_peer_stats\0".as_ptr()) as *const u8));
        kfree_skb(skb);
        return;
    }
    peer_info = (((((((&raw mut (*(peer_stat)).peer_info)) as *mut wifi_peer_info)) as *mut u8)) as *mut wifi_peer_info);
    if ((*(peer_stat)).num_peers) != 0 {
        let mut peer_nest: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
        nestid = (68 as i32);
        peer_nest = nla_nest_start(skb, nestid);
        if (!(!(peer_nest).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_link_layer_process_peer_stats\0".as_ptr()) as *const u8));
            kfree_skb(skb);
            return;
        }
        {
            i = (1 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) <= ((*(peer_stat)).num_peers))) { break '__kf_loop_1; }
                peers = nla_nest_start(skb, i);
                if (!(!(peers).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_link_layer_process_peer_stats\0".as_ptr()) as *const u8));
                    kfree_skb(skb);
                    return;
                }
                num_rate = (((*(peer_info)).num_rate) as i32);
                if (!(put_wifi_peer_info(peer_info, skb))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put_wifi_peer_info fail\0".as_ptr()) as *const u8), ((b"hdd_link_layer_process_peer_stats\0".as_ptr()) as *const u8));
                    kfree_skb(skb);
                    return;
                }
                peer_info = (((((((((&raw mut (*(peer_stat)).peer_info)) as *mut wifi_peer_info)) as *mut u8)).wrapping_offset((((((i) as u64)).wrapping_mul((20u64)))) as isize)).wrapping_offset((((((num_rate) as u64)).wrapping_mul((32u64)))) as isize)) as *mut wifi_peer_info);
                nla_nest_end(skb, peers);
            }
        }
        nla_nest_end(skb, peer_nest);
    }
    cfg80211_vendor_cmd_reply(skb);
}

// source line 2331
unsafe extern "C" fn hdd_link_layer_process_iface_stats(mut link_info: *mut wlan_hdd_link_info, mut if_stat: *mut wifi_interface_stats, mut num_peers: u32) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    if wlan_hdd_is_mlo_connection(link_info) {
        hdd_cache_ll_iface_stats(hdd_ctx, if_stat);
        return;
    }
    skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, (4096 as i32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_link_layer_process_iface_stats\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"WMI_LINK_STATS_IFACE Data\0".as_ptr()) as *const u8));
    if (!(hdd_get_interface_info(link_info, (((&raw mut (*(if_stat)).info)) as *mut wifi_interface_info)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_get_interface_info get fail\0".as_ptr()) as *const u8), ((b"hdd_link_layer_process_iface_stats\0".as_ptr()) as *const u8));
        kfree_skb(skb);
        return;
    }
    if (!(put_wifi_iface_stats(if_stat, num_peers, skb, link_info))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put_wifi_iface_stats fail\0".as_ptr()) as *const u8), ((b"hdd_link_layer_process_iface_stats\0".as_ptr()) as *const u8));
        kfree_skb(skb);
        return;
    }
    cfg80211_vendor_cmd_reply(skb);
}

// source line 2390
unsafe extern "C" fn put_channel_stats_chload(mut vendor_event: *mut sk_buff, mut channel_stats: *mut wifi_channel_stats) -> bool {
    let mut txrx_time: u64 = 0 as u64;
    let mut chload: u32 = 0 as u32;
    if (!(((*(channel_stats)).on_time) != 0)) {
        return ((1 as i32)) != 0;
    }
    txrx_time = (((((((*(channel_stats)).tx_time).wrapping_add((*(channel_stats)).rx_time))).wrapping_mul((((100 as i32)) as u32)))) as u64);
    chload = ((qdf_do_div(txrx_time, (*(channel_stats)).on_time)) as u32);
    if (nla_put_u8(vendor_event, (86 as i32), ((chload) as u8))) != 0 {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 2418
unsafe extern "C" fn hdd_llstats_radio_fill_channels(mut adapter: *mut hdd_adapter, mut radiostat: *mut wifi_radio_stats, mut vendor_event: *mut sk_buff) -> i32 {
    let mut channel_stats: *mut wifi_channel_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_channel_stats);
    let mut chlist: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut chinfo: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: i32 = 0 as i32;
    chlist = nla_nest_start(vendor_event, (67 as i32));
    if (!(!(chlist).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed, %u\0".as_ptr()) as *const u8), ((b"hdd_llstats_radio_fill_channels\0".as_ptr()) as *const u8), (*(radiostat)).num_channels);
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(radiostat)).num_channels))) { break '__kf_loop_1; }
            channel_stats = ((((((*(radiostat)).channels) as *mut u8)).wrapping_offset((((((i) as u64)).wrapping_mul((32u64)))) as isize)) as *mut wifi_channel_stats);
            chinfo = nla_nest_start(vendor_event, i);
            if (!(!(chinfo).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed, chan number %u\0".as_ptr()) as *const u8), ((b"hdd_llstats_radio_fill_channels\0".as_ptr()) as *const u8), (*(radiostat)).num_channels);
                return ((22 as i32)).wrapping_neg();
            }
            if (((((((((((nla_put_u32(vendor_event, (60 as i32), ((*(channel_stats)).channel).width)) != 0) || ((nla_put_u32(vendor_event, (61 as i32), ((*(channel_stats)).channel).center_freq)) != 0))) || ((nla_put_u32(vendor_event, (62 as i32), ((*(channel_stats)).channel).center_freq0)) != 0))) || ((nla_put_u32(vendor_event, (63 as i32), ((*(channel_stats)).channel).center_freq1)) != 0))) || ((nla_put_u32(vendor_event, (64 as i32), (*(channel_stats)).on_time)) != 0))) || ((nla_put_u32(vendor_event, (65 as i32), (*(channel_stats)).cca_busy_time)) != 0)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put failed for channel info (%u, %d, %u)\0".as_ptr()) as *const u8), ((b"hdd_llstats_radio_fill_channels\0".as_ptr()) as *const u8), (*(radiostat)).num_channels, i, ((*(channel_stats)).channel).center_freq);
                return ((22 as i32)).wrapping_neg();
            }
            if ((!((*(adapter)).hdd_ctx).is_null()) && (((((*((*(adapter)).hdd_ctx)).ll_stats_per_chan_rx_tx_time) as i32)) != 0)) {
                if (((nla_put_u32(vendor_event, (84 as i32), (*(channel_stats)).tx_time)) != 0) || ((nla_put_u32(vendor_event, (85 as i32), (*(channel_stats)).rx_time)) != 0)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put failed for tx time (%u, %d)\0".as_ptr()) as *const u8), ((b"hdd_llstats_radio_fill_channels\0".as_ptr()) as *const u8), (*(radiostat)).num_channels, i);
                    return ((22 as i32)).wrapping_neg();
                }
                if (!(put_channel_stats_chload(vendor_event, channel_stats))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put failed for chload (%u, %d)\0".as_ptr()) as *const u8), ((b"hdd_llstats_radio_fill_channels\0".as_ptr()) as *const u8), (*(radiostat)).num_channels, i);
                    return ((22 as i32)).wrapping_neg();
                }
            }
            nla_nest_end(vendor_event, chinfo);
        }
    }
    nla_nest_end(vendor_event, chlist);
    return (0 as i32);
}

// source line 2506
unsafe extern "C" fn hdd_llstats_free_radio_stats(mut radiostat: *mut wifi_radio_stats) {
    if ((((*(radiostat)).total_num_tx_power_levels) != 0) && (!((*(radiostat)).tx_time_per_power_level).is_null())) {
        __qdf_mem_free((((*(radiostat)).tx_time_per_power_level) as *mut core::ffi::c_void));
        (*(radiostat)).tx_time_per_power_level = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    }
    if ((((*(radiostat)).num_channels) != 0) && (!((*(radiostat)).channels).is_null())) {
        __qdf_mem_free((((*(radiostat)).channels) as *mut core::ffi::c_void));
        (*(radiostat)).channels = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_channel_stats);
    }
}

// source line 2528
unsafe extern "C" fn hdd_llstats_post_radio_stats(mut adapter: *mut hdd_adapter, mut more_data: u32, mut radiostat: *mut wifi_radio_stats, mut num_radio: u32) {
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    '__lbl_failure: {
        hdd_ctx = (*(adapter)).hdd_ctx;
        vendor_event = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, (4096 as i32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_llstats_post_radio_stats\0".as_ptr()) as *const u8));
            hdd_llstats_free_radio_stats(radiostat);
            return;
        }
        if (((((((((((((((((((((((((((((nla_put_u32(vendor_event, (76 as i32), (((1 as i32)) as u32))) != 0) || ((nla_put_u32(vendor_event, (71 as i32), more_data)) != 0))) || ((nla_put_u32(vendor_event, (66 as i32), num_radio)) != 0))) || ((nla_put_u32(vendor_event, (49 as i32), (*(radiostat)).radio)) != 0))) || ((nla_put_u32(vendor_event, (50 as i32), (*(radiostat)).on_time)) != 0))) || ((nla_put_u32(vendor_event, (51 as i32), (*(radiostat)).tx_time)) != 0))) || ((nla_put_u32(vendor_event, (52 as i32), (*(radiostat)).rx_time)) != 0))) || ((nla_put_u32(vendor_event, (53 as i32), (*(radiostat)).on_time_scan)) != 0))) || ((nla_put_u32(vendor_event, (54 as i32), (*(radiostat)).on_time_nbd)) != 0))) || ((nla_put_u32(vendor_event, (55 as i32), (*(radiostat)).on_time_gscan)) != 0))) || ((nla_put_u32(vendor_event, (56 as i32), (*(radiostat)).on_time_roam_scan)) != 0))) || ((nla_put_u32(vendor_event, (57 as i32), (*(radiostat)).on_time_pno_scan)) != 0))) || ((nla_put_u32(vendor_event, (58 as i32), (*(radiostat)).on_time_hs20)) != 0))) || ((nla_put_u32(vendor_event, (77 as i32), (*(radiostat)).total_num_tx_power_levels)) != 0))) || ((nla_put_u32(vendor_event, (59 as i32), (*(radiostat)).num_channels)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_llstats_post_radio_stats\0".as_ptr()) as *const u8));
            hdd_llstats_free_radio_stats(radiostat);
            break '__lbl_failure;
        }
        if ((*(radiostat)).total_num_tx_power_levels) != 0 {
            ret = nla_put(vendor_event, (78 as i32), (((((4u64)).wrapping_mul((((*(radiostat)).total_num_tx_power_levels) as u64)))) as i32), (((*(radiostat)).tx_time_per_power_level) as *const core::ffi::c_void));
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put fail\0".as_ptr()) as *const u8), ((b"hdd_llstats_post_radio_stats\0".as_ptr()) as *const u8));
                break '__lbl_failure;
            }
        }
        if ((*(radiostat)).num_channels) != 0 {
            ret = hdd_llstats_radio_fill_channels(adapter, radiostat, vendor_event);
            if (ret) != 0 {
                break '__lbl_failure;
            }
        }
        cfg80211_vendor_cmd_reply(vendor_event);
        hdd_llstats_free_radio_stats(radiostat);
        return;
    } // label: failure
    kfree_skb(vendor_event);
    hdd_llstats_free_radio_stats(radiostat);
}

// source line 2650
unsafe extern "C" fn hdd_link_layer_process_radio_stats(mut adapter: *mut hdd_adapter, mut more_data: u32, mut radio_stat: *mut wifi_radio_stats, mut num_radio: u32) {
    let mut i: i32 = 0 as i32;
    let mut nr: i32 = 0 as i32;
    let mut radio_stat_save: *mut wifi_radio_stats = radio_stat;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_radio))) { break '__kf_loop_1; }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"LL_STATS_RADIO radio: %u on_time: %u tx_time: %u rx_time: %u on_time_scan: %u on_time_nbd: %u on_time_gscan: %u on_time_roam_scan: %u on_time_pno_scan: %u  on_time_hs20: %u num_channels: %u total_num_tx_pwr_levels: %u on_time_host_scan: %u, on_time_lpi_scan: %u\0".as_ptr()) as *const u8), (*(radio_stat)).radio, (*(radio_stat)).on_time, (*(radio_stat)).tx_time, (*(radio_stat)).rx_time, (*(radio_stat)).on_time_scan, (*(radio_stat)).on_time_nbd, (*(radio_stat)).on_time_gscan, (*(radio_stat)).on_time_roam_scan, (*(radio_stat)).on_time_pno_scan, (*(radio_stat)).on_time_hs20, (*(radio_stat)).num_channels, (*(radio_stat)).total_num_tx_power_levels, (*(radio_stat)).on_time_host_scan, (*(radio_stat)).on_time_lpi_scan);
            { let __old = radio_stat; let __nv = (__old).wrapping_offset(1); radio_stat = __nv; __old };
        }
    }
    radio_stat = radio_stat_save;
    {
        nr = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = nr; let __nv = (__old).wrapping_add(1); nr = __nv; __old }; }
            if !(((((nr) as u32)) < (num_radio))) { break '__kf_loop_2; }
            hdd_llstats_post_radio_stats(adapter, more_data, radio_stat, num_radio);
            { let __old = radio_stat; let __nv = (__old).wrapping_offset(1); radio_stat = __nv; __old };
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 2698
unsafe extern "C" fn hdd_process_ll_stats(mut results: *mut tSirLLStatsResults, mut request: *mut osif_request) {
    let mut r#priv: *mut hdd_ll_stats_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ll_stats_priv);
    let mut stats: *mut hdd_ll_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ll_stats);
    let mut stat_size: u64 = 0 as u64;
    let mut rs_results: *mut wifi_radio_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_radio_stats);
    let mut stat_result: *mut wifi_radio_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_radio_stats);
    let mut channel_size: u64 = 0 as u64;
    let mut pwr_lvl_size: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut peer_stat: *mut wifi_peer_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_peer_stat);
    let mut peer_info: *mut wifi_peer_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_peer_info);
    let mut num_rate: u64 = 0 as u64;
    let mut peers: u64 = 0 as u64;
    let mut rates: u64 = 0 as u64;
    let mut i__1: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                r#priv = ((osif_request_priv(request)) as *mut hdd_ll_stats_priv);
                stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ll_stats);
                stat_size = (0 as u64);
                qdf_spin_lock((((&raw mut (*(r#priv)).ll_stats_lock)) as *mut qdf_spinlock), ((b"hdd_process_ll_stats\0".as_ptr()) as *const u8));
                if (!(((((*(r#priv)).request_bitmap) & ((*(results)).paramId))) != 0)) {
                    qdf_spin_unlock((((&raw mut (*(r#priv)).ll_stats_lock)) as *mut qdf_spinlock));
                    return;
                }
                if ((((*(results)).paramId) & ((((1 as i32)) as u32)))) != 0 {
                    channel_size = (0 as u64);
                    pwr_lvl_size = (0 as u64);
                    if (!(((*(results)).num_radio) != 0)) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    stats = ((__qdf_mem_malloc((40u64), ((b"hdd_process_ll_stats\0".as_ptr()) as *const u8), (((2720 as i32)) as u32))) as *mut hdd_ll_stats);
                    if (!(!(stats).is_null())) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    stat_size = (((80u64)).wrapping_mul((((*(results)).num_radio) as u64)));
                    (*(stats)).result_param_id = (((1 as i32)) as u32);
                    stat_result = ((__qdf_mem_malloc(stat_size, ((b"hdd_process_ll_stats\0".as_ptr()) as *const u8), (((2727 as i32)) as u32))) as *mut wifi_radio_stats);
                    if (!(!(stat_result).is_null())) {
                        __qdf_mem_free(((stats) as *mut core::ffi::c_void));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    (*(stats)).result = ((stat_result) as *mut core::ffi::c_void);
                    rs_results = (((((&raw mut (*(results)).results)) as *mut u8)) as *mut wifi_radio_stats);
                    qdf_mem_copy((*(stats)).result, (((((&raw mut (*(results)).results)) as *mut u8)) as *const core::ffi::c_void), ((stat_size) as u32));
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(results)).num_radio))) { break '__kf_loop_1; }
                            channel_size = (((((*(rs_results)).num_channels) as u64)).wrapping_mul((32u64)));
                            pwr_lvl_size = (((4u64)).wrapping_mul((((*(rs_results)).total_num_tx_power_levels) as u64)));
                            if ((((*(rs_results)).total_num_tx_power_levels) != 0) && (!((*(rs_results)).tx_time_per_power_level).is_null())) {
                                (*(stat_result)).tx_time_per_power_level = ((__qdf_mem_malloc(pwr_lvl_size, ((b"hdd_process_ll_stats\0".as_ptr()) as *const u8), (((2744 as i32)) as u32))) as *mut u32);
                                if (!(!((*(stat_result)).tx_time_per_power_level).is_null())) {
                                    '__kf_loop_2: while (({ let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }) > ((0 as i32))) {
                                        { let __old = stat_result; let __nv = (__old).wrapping_offset(-1); stat_result = __nv; __old };
                                        __qdf_mem_free((((*(stat_result)).tx_time_per_power_level) as *mut core::ffi::c_void));
                                        __qdf_mem_free((((*(stat_result)).channels) as *mut core::ffi::c_void));
                                    }
                                    __qdf_mem_free(((stat_result) as *mut core::ffi::c_void));
                                    __qdf_mem_free(((stats) as *mut core::ffi::c_void));
                                    __kforge_lbl = 1; continue '__kforge_sm;
                                }
                                qdf_mem_copy((((*(stat_result)).tx_time_per_power_level) as *mut core::ffi::c_void), (((*(rs_results)).tx_time_per_power_level) as *const core::ffi::c_void), ((pwr_lvl_size) as u32));
                            }
                            if (channel_size) != 0 {
                                (*(stat_result)).channels = ((__qdf_mem_malloc(channel_size, ((b"hdd_process_ll_stats\0".as_ptr()) as *const u8), (((2763 as i32)) as u32))) as *mut wifi_channel_stats);
                                if (!(!((*(stat_result)).channels).is_null())) {
                                    __qdf_mem_free((((*(stat_result)).tx_time_per_power_level) as *mut core::ffi::c_void));
                                    '__kf_loop_3: while (({ let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }) > ((0 as i32))) {
                                        { let __old = stat_result; let __nv = (__old).wrapping_offset(-1); stat_result = __nv; __old };
                                        __qdf_mem_free((((*(stat_result)).tx_time_per_power_level) as *mut core::ffi::c_void));
                                        __qdf_mem_free((((*(stat_result)).channels) as *mut core::ffi::c_void));
                                    }
                                    __qdf_mem_free((*(stats)).result);
                                    __qdf_mem_free(((stats) as *mut core::ffi::c_void));
                                    __kforge_lbl = 1; continue '__kforge_sm;
                                }
                                qdf_mem_copy((((*(stat_result)).channels) as *mut core::ffi::c_void), (((*(rs_results)).channels) as *const core::ffi::c_void), ((channel_size) as u32));
                            }
                            { let __old = rs_results; let __nv = (__old).wrapping_offset(1); rs_results = __nv; __old };
                            { let __old = stat_result; let __nv = (__old).wrapping_offset(1); stat_result = __nv; __old };
                        }
                    }
                    ((*(stats)).stats_nradio_npeer).no_of_radios = (*(results)).num_radio;
                    (*(stats)).more_data = (*(results)).moreResultToFollow;
                    if (!(((*(results)).moreResultToFollow) != 0)) {
                        { let __lp = ((&raw mut (*(r#priv)).request_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(stats)).result_param_id)))); *__lp = __nv; __nv };
                    }
                } else {
                    if ((((*(results)).paramId) & ((((2 as i32)) as u32)))) != 0 {
                        stats = ((__qdf_mem_malloc((40u64), ((b"hdd_process_ll_stats\0".as_ptr()) as *const u8), (((2790 as i32)) as u32))) as *mut hdd_ll_stats);
                        if (!(!(stats).is_null())) {
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        (*(stats)).result_param_id = (((2 as i32)) as u32);
                        ((*(stats)).stats_nradio_npeer).no_of_peers = tSirLLStatsResults::__fld_get_num_peers(((results) as *const tSirLLStatsResults));
                        (*(stats)).result = __qdf_mem_malloc((648u64), ((b"hdd_process_ll_stats\0".as_ptr()) as *const u8), (((2797 as i32)) as u32));
                        if (!(!((*(stats)).result).is_null())) {
                            __qdf_mem_free(((stats) as *mut core::ffi::c_void));
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        qdf_mem_copy((*(stats)).result, (((((&raw mut (*(results)).results)) as *mut u8)) as *const core::ffi::c_void), (((648u64)) as u32));
                        if (!((tSirLLStatsResults::__fld_get_num_peers(((results) as *const tSirLLStatsResults))) != 0)) {
                            { let __lp = ((&raw mut (*(r#priv)).request_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u32))); *__lp = __nv; __nv };
                        }
                        { let __lp = ((&raw mut (*(r#priv)).request_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(stats)).result_param_id)))); *__lp = __nv; __nv };
                        if (*(r#priv)).is_mlo_req {
                            { let __lp = ((&raw mut (*(r#priv)).mlo_vdev_id_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << (((((*(results)).ifaceId) as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
                        }
                    } else {
                        if ((((*(results)).paramId) & ((((4 as i32)) as u32)))) != 0 {
                            peer_stat = (((((&raw mut (*(results)).results)) as *mut u8)) as *mut wifi_peer_stat);
                            peer_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_peer_info);
                            num_rate = (0 as u64);
                            stats = ((__qdf_mem_malloc((40u64), ((b"hdd_process_ll_stats\0".as_ptr()) as *const u8), (((2825 as i32)) as u32))) as *mut hdd_ll_stats);
                            if (!(!(stats).is_null())) {
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                            peer_info = (((&raw mut (*(peer_stat)).peer_info)) as *mut wifi_peer_info);
                            {
                                i__1 = (1 as i32);
                                let mut __kf_first_4: bool = true;
                                '__kf_loop_4: loop {
                                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i__1; let __nv = (__old).wrapping_add(1); i__1 = __nv; __old }; }
                                    if !(((((i__1) as u32)) <= ((*(peer_stat)).num_peers))) { break '__kf_loop_4; }
                                    { let __old = num_rate; let __nv = __old.wrapping_add((((*(peer_info)).num_rate) as u64)); num_rate = __nv; __nv };
                                    peer_info = ((((((peer_info) as *mut u8)).wrapping_offset(((20u64)) as isize)).wrapping_offset(((((((*(peer_info)).num_rate) as u64)).wrapping_mul((32u64)))) as isize)) as *mut wifi_peer_info);
                                }
                            }
                            peers = (((20u64)).wrapping_mul((((*(peer_stat)).num_peers) as u64)));
                            rates = (((32u64)).wrapping_mul(num_rate));
                            stat_size = (((((4u64)).wrapping_add(peers))).wrapping_add(rates));
                            (*(stats)).result_param_id = (((4 as i32)) as u32);
                            (*(stats)).result = __qdf_mem_malloc(stat_size, ((b"hdd_process_ll_stats\0".as_ptr()) as *const u8), (((2843 as i32)) as u32));
                            if (!(!((*(stats)).result).is_null())) {
                                __qdf_mem_free(((stats) as *mut core::ffi::c_void));
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                            qdf_mem_copy((*(stats)).result, (((((&raw mut (*(results)).results)) as *mut u8)) as *const core::ffi::c_void), ((stat_size) as u32));
                            (*(stats)).more_data = (*(results)).moreResultToFollow;
                            if (!(((*(results)).moreResultToFollow) != 0)) {
                                { let __lp = ((&raw mut (*(r#priv)).request_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((*(stats)).result_param_id)))); *__lp = __nv; __nv };
                            }
                        } else {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: INVALID LL_STATS_NOTIFY RESPONSE\0".as_ptr()) as *const u8), ((b"hdd_process_ll_stats\0".as_ptr()) as *const u8));
                        }
                    }
                }
                if !(stats).is_null() {
                    qdf_list_insert_back((((&raw mut (*(r#priv)).ll_stats_q)) as *mut qdf_list_s), (((&raw mut (*(stats)).ll_stats_node)) as *mut list_head));
                }
                if (!((!(((*(r#priv)).request_bitmap) != 0)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if ((((((*(r#priv)).is_mlo_req) as i32)) != 0) && (((*(r#priv)).mlo_vdev_id_bitmap) != 0)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: exit
            1 => {
                qdf_spin_unlock((((&raw mut (*(r#priv)).ll_stats_lock)) as *mut qdf_spinlock));
                sme_radio_tx_mem_free();
                osif_request_complete(request);
                return;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: out
            3 => {
                qdf_spin_unlock((((&raw mut (*(r#priv)).ll_stats_lock)) as *mut qdf_spinlock));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 2878
unsafe extern "C" fn hdd_debugfs_process_ll_stats(mut link_info: *mut wlan_hdd_link_info, mut results: *mut tSirLLStatsResults, mut request: *mut osif_request) {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut r#priv: *mut hdd_ll_stats_priv = ((osif_request_priv(request)) as *mut hdd_ll_stats_priv);
    if ((((*(results)).paramId) & ((((1 as i32)) as u32)))) != 0 {
        hdd_debugfs_process_radio_stats(adapter, (*(results)).moreResultToFollow, (((((&raw mut (*(results)).results)) as *mut u8)) as *mut core::ffi::c_void), (*(results)).num_radio);
        if (!(((*(results)).moreResultToFollow) != 0)) {
            { let __lp = ((&raw mut (*(r#priv)).request_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
        }
    } else {
        if ((((*(results)).paramId) & ((((2 as i32)) as u32)))) != 0 {
            hdd_debugfs_process_iface_stats(link_info, (((((&raw mut (*(results)).results)) as *mut u8)) as *mut core::ffi::c_void), tSirLLStatsResults::__fld_get_num_peers(((results) as *const tSirLLStatsResults)));
            if (!((tSirLLStatsResults::__fld_get_num_peers(((results) as *const tSirLLStatsResults))) != 0)) {
                { let __lp = ((&raw mut (*(r#priv)).request_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u32))); *__lp = __nv; __nv };
            }
            { let __lp = ((&raw mut (*(r#priv)).request_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
            if (*(r#priv)).is_mlo_req {
                { let __lp = ((&raw mut (*(r#priv)).mlo_vdev_id_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << (((((*(results)).ifaceId) as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
            }
        } else {
            if ((((*(results)).paramId) & ((((4 as i32)) as u32)))) != 0 {
                hdd_debugfs_process_peer_stats(adapter, (((((&raw mut (*(results)).results)) as *mut u8)) as *mut core::ffi::c_void));
                if (!(((*(results)).moreResultToFollow) != 0)) {
                    { let __lp = ((&raw mut (*(r#priv)).request_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u32))); *__lp = __nv; __nv };
                }
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: INVALID LL_STATS_NOTIFY RESPONSE\0".as_ptr()) as *const u8), ((b"hdd_debugfs_process_ll_stats\0".as_ptr()) as *const u8));
            }
        }
    }
    if (!(((*(r#priv)).request_bitmap) != 0)) {
        if ((((((*(r#priv)).is_mlo_req) as i32)) != 0) && (((*(r#priv)).mlo_vdev_id_bitmap) != 0)) {
            return;
        }
        sme_radio_tx_mem_free();
        osif_request_complete(request);
    }
}

// source line 2934
unsafe extern "C" fn wlan_hdd_update_ll_stats_request_bitmap(mut hdd_ctx: *mut hdd_context, mut request: *mut osif_request, mut results: *mut tSirLLStatsResults) {
    let mut r#priv: *mut hdd_ll_stats_priv = ((osif_request_priv(request)) as *mut hdd_ll_stats_priv);
    let mut is_mlo_link: bool = false;
    if (!(wlan_vdev_mlme_get_is_mlo_vdev((*(hdd_ctx)).psoc, (*(r#priv)).vdev_id))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Can't update req_bitmap for non MLO case\0".as_ptr()) as *const u8));
        return;
    }
    is_mlo_link = wlan_vdev_mlme_get_is_mlo_link((*(hdd_ctx)).psoc, (*(results)).ifaceId);
    if (((((is_mlo_link) as i32)) != 0) && ((((*(results)).paramId) == ((((2 as i32)) as u32))))) {
        if (!(((((*(r#priv)).request_bitmap) & ((*(results)).paramId))) != 0)) {
            { let __lp = ((&raw mut (*(r#priv)).request_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((*(results)).paramId)); *__lp = __nv; __nv };
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"MLO_LL_STATS set request_bitmap = 0x%x\0".as_ptr()) as *const u8), (*(r#priv)).request_bitmap);
    }
}

// source line 2959
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_link_layer_stats_callback(mut hdd_handle: *mut opaque_hdd_handle, mut indication_type: i32, mut results: *mut tSirLLStatsResults, mut cookie: *mut core::ffi::c_void) {
    let mut hdd_ctx: *mut hdd_context = hdd_handle_to_context(hdd_handle);
    let mut r#priv: *mut hdd_ll_stats_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ll_stats_priv);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut status: i32 = 0 as i32;
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_link_layer_stats_callback\0".as_ptr()) as *const u8));
    if (status) != 0 {
        return;
    }
    match ((indication_type) as i128) {
        4338 => '__kf_sw_1: {
            {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"LL_STATS RESP paramID = 0x%x, ifaceId = %u, respId= %u , moreResultToFollow = %u, num radio = %u result = %pK\0".as_ptr()) as *const u8), (*(results)).paramId, (((*(results)).ifaceId) as i32), (*(results)).rspId, (*(results)).moreResultToFollow, (*(results)).num_radio, (((&raw mut (*(results)).results)) as *mut u8));
                request = osif_request_get(cookie);
                if (!(!(request).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_link_layer_stats_callback\0".as_ptr()) as *const u8));
                    return;
                }
                r#priv = ((osif_request_priv(request)) as *mut hdd_ll_stats_priv);
                if (((*(r#priv)).request_id) != ((*(results)).rspId)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request id %d response id %d request bitmap 0x%x response bitmap 0x%x\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_link_layer_stats_callback\0".as_ptr()) as *const u8), (*(r#priv)).request_id, (*(results)).rspId, (*(r#priv)).request_bitmap, (*(results)).paramId);
                    osif_request_put(request);
                    return;
                }
                link_info = hdd_get_link_info_by_vdev(hdd_ctx, (((*(results)).ifaceId) as u32));
                if (!(!(link_info).is_null())) {
                    __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"invalid vdev_id %d sent by FW\0".as_ptr()) as *const u8), (((*(results)).ifaceId) as i32));
                    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (((*(r#priv)).vdev_id) as u32));
                    if (!(!(link_info).is_null())) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_link_layer_stats_callback\0".as_ptr()) as *const u8), (((*(r#priv)).vdev_id) as i32));
                        osif_request_put(request);
                        return;
                    }
                }
                wlan_hdd_update_ll_stats_request_bitmap(hdd_ctx, request, results);
                if (((((*(results)).rspId) as u64)) == ((4294967295 as u64))) {
                    hdd_debugfs_process_ll_stats(link_info, results, request);
                } else {
                    hdd_process_ll_stats(results, request);
                }
                osif_request_put(request);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: invalid event type %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_link_layer_stats_callback\0".as_ptr()) as *const u8), indication_type);
            break '__kf_sw_1;
        },
    }
}

// source line 3031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_lost_link_info_cb(mut hdd_handle: *mut opaque_hdd_handle, mut lost_link_info: *mut sir_lost_link_info) {
    let mut hdd_ctx: *mut hdd_context = hdd_handle_to_context(hdd_handle);
    let mut status: i32 = 0 as i32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_lost_link_info_cb\0".as_ptr()) as *const u8));
    if (status) != 0 {
        return;
    }
    if (!(!(lost_link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: lost_link_info is NULL\0".as_ptr()) as *const u8), ((b"hdd_lost_link_info_cb\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(lost_link_info)).rssi) == ((0 as i32))) {
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Invalid rssi on disconnect sent by FW\0".as_ptr()) as *const u8));
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (*(lost_link_info)).vdev_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev\0".as_ptr()) as *const u8), ((b"hdd_lost_link_info_cb\0".as_ptr()) as *const u8));
        return;
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    (*(link_info)).rssi_on_disconnect = (*(lost_link_info)).rssi;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"rssi on disconnect %d\0".as_ptr()) as *const u8), (*(link_info)).rssi_on_disconnect);
    ((*(sta_ctx)).cache_conn_info).signal = (((*(lost_link_info)).rssi) as i8);
}

// source line 3085
unsafe extern "C" fn __wlan_hdd_cfg80211_ll_stats_set(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut tb_vendor: [*mut nlattr; 3] = core::mem::zeroed::<[*mut nlattr; 3]>();
    let mut req: tSirLLStatsSetReq = core::mem::zeroed::<tSirLLStatsSetReq>();
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_set\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_ll_stats_set\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (status)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (__hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_ll_stats_set\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((((*(adapter)).device_mode) != ((0 as u32)))) && ((((*(adapter)).device_mode) != ((((1 as i32)) as u32)))))) && ((((*(adapter)).device_mode) != ((((2 as i32)) as u32)))))) && ((((*(adapter)).device_mode) != ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Cannot set LL_STATS for device mode %d\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb_vendor))) as *mut *mut nlattr), (2 as i32), ((((data) as *mut nlattr)) as *const nlattr), data_len, (((&raw const (qca_wlan_vendor_ll_set_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: maximum attribute not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_set\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MPDU size Not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_set\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Stats Gathering Not Present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_set\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (req).reqId = (((1 as i32)) as u32);
    (req).mpduSizeThreshold = nla_get_u32((((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    (req).aggressiveStatisticsGathering = nla_get_u32((((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    (req).staId = (*((*(adapter)).deflink)).vdev_id;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"LL_STATS_SET reqId = %d, staId = %d, mpduSizeThreshold = %d, Statistics Gathering = %d\0".as_ptr()) as *const u8), (req).reqId, (((req).staId) as i32), (req).mpduSizeThreshold, (req).aggressiveStatisticsGathering);
    if (((0 as u32)) != (sme_ll_stats_set_req((*(hdd_ctx)).mac_handle, (((&raw mut (req))) as *mut tSirLLStatsSetReq)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_ll_stats_set_req Failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_set\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(adapter)).is_link_layer_stats_set = ((1 as i32)) != 0;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 3178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_ll_stats_set(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_ll_stats_set\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_ll_stats_set(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_ll_stats_set\0".as_ptr()) as *const u8));
    return errno;
}

// source line 3213
unsafe extern "C" fn wlan_hdd_handle_ll_stats(mut link_info: *mut wlan_hdd_link_info, mut stats: *mut hdd_ll_stats, mut ret: i32) {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    match (((*(stats)).result_param_id) as i128) {
        1 => '__kf_sw_1: {
            {
                let mut radio_stat: *mut wifi_radio_stats = (((*(stats)).result) as *mut wifi_radio_stats);
                let mut i: i32 = 0 as i32;
                let mut num_radio: i32 = ((((*(stats)).stats_nradio_npeer).no_of_radios) as i32);
                if ((ret) == (((110 as i32)).wrapping_neg())) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (num_radio))) { break '__kf_loop_2; }
                            if ((*(radio_stat)).num_channels) != 0 {
                                __qdf_mem_free((((*(radio_stat)).channels) as *mut core::ffi::c_void));
                            }
                            if ((*(radio_stat)).total_num_tx_power_levels) != 0 {
                                __qdf_mem_free((((*(radio_stat)).tx_time_per_power_level) as *mut core::ffi::c_void));
                            }
                            { let __old = radio_stat; let __nv = (__old).wrapping_offset(1); radio_stat = __nv; __old };
                        }
                    }
                    return;
                }
                hdd_link_layer_process_radio_stats(adapter, (*(stats)).more_data, radio_stat, ((num_radio) as u32));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            hdd_link_layer_process_iface_stats(link_info, (((*(stats)).result) as *mut wifi_interface_stats), ((*(stats)).stats_nradio_npeer).no_of_peers);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            hdd_link_layer_process_peer_stats(adapter, (*(stats)).more_data, (((*(stats)).result) as *mut wifi_peer_stat));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: not requested event\0".as_ptr()) as *const u8), ((b"wlan_hdd_handle_ll_stats\0".as_ptr()) as *const u8));
        },
    }
}

// source line 3255
unsafe extern "C" fn wlan_hdd_dealloc_ll_stats(mut r#priv: *mut core::ffi::c_void) {
    let mut ll_stats_priv: *mut hdd_ll_stats_priv = ((r#priv) as *mut hdd_ll_stats_priv);
    let mut stats: *mut hdd_ll_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ll_stats);
    let mut status: u32 = 0 as u32;
    let mut ll_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(ll_stats_priv).is_null())) {
        return;
    }
    qdf_spin_lock((((&raw mut (*(ll_stats_priv)).ll_stats_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_dealloc_ll_stats\0".as_ptr()) as *const u8));
    status = qdf_list_remove_front((((&raw mut (*(ll_stats_priv)).ll_stats_q)) as *mut qdf_list_s), (((&raw mut (ll_node))) as *mut *mut list_head));
    qdf_spin_unlock((((&raw mut (*(ll_stats_priv)).ll_stats_lock)) as *mut qdf_spinlock));
    '__kf_loop_1: while (((0 as u32)) == (status)) {
        stats = { {
}
(((((((ll_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_ll_stats) };
        if (((*(stats)).result_param_id) == ((((1 as i32)) as u32))) {
            let mut radio_stat: *mut wifi_radio_stats = (((*(stats)).result) as *mut wifi_radio_stats);
            let mut i: i32 = 0 as i32;
            let mut num_radio: i32 = ((((*(stats)).stats_nradio_npeer).no_of_radios) as i32);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_radio))) { break '__kf_loop_2; }
                    if ((*(radio_stat)).num_channels) != 0 {
                        __qdf_mem_free((((*(radio_stat)).channels) as *mut core::ffi::c_void));
                    }
                    if ((*(radio_stat)).total_num_tx_power_levels) != 0 {
                        __qdf_mem_free((((*(radio_stat)).tx_time_per_power_level) as *mut core::ffi::c_void));
                    }
                    { let __old = radio_stat; let __nv = (__old).wrapping_offset(1); radio_stat = __nv; __old };
                }
            }
        }
        __qdf_mem_free((*(stats)).result);
        __qdf_mem_free(((stats) as *mut core::ffi::c_void));
        qdf_spin_lock((((&raw mut (*(ll_stats_priv)).ll_stats_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_dealloc_ll_stats\0".as_ptr()) as *const u8));
        status = qdf_list_remove_front((((&raw mut (*(ll_stats_priv)).ll_stats_q)) as *mut qdf_list_s), (((&raw mut (ll_node))) as *mut *mut list_head));
        qdf_spin_unlock((((&raw mut (*(ll_stats_priv)).ll_stats_lock)) as *mut qdf_spinlock));
    }
    qdf_list_destroy((((&raw mut (*(ll_stats_priv)).ll_stats_q)) as *mut qdf_list_s));
}

// source line 3298
unsafe extern "C" fn wlan_hdd_set_ll_stats_request_pending(mut adapter: *mut hdd_adapter) -> u32 {
    if (qdf_atomic_read((((&raw mut (*(adapter)).is_ll_stats_req_pending)) as *mut atomic_t))) != 0 {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Previous ll_stats request is in progress\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    qdf_atomic_set((((&raw mut (*(adapter)).is_ll_stats_req_pending)) as *mut atomic_t), (1 as i32));
    return (0 as u32);
}

// source line 3318
unsafe extern "C" fn cache_station_stats_cb(mut ev: *mut stats_event, mut cookie: *mut core::ffi::c_void) {
    let mut adapter: *mut hdd_adapter = ((cookie) as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut vdev_id: u8 = 0 as u8;
    let mut dbgid: u32 = (((58 as i32)) as u32);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (((((((!(!((*(ev)).vdev_summary_stats).is_null()))) || ((!(!((*(ev)).vdev_chain_rssi).is_null()))))) || ((!(!((*(ev)).peer_adv_stats).is_null()))))) || ((!(!((*(ev)).pdev_stats).is_null())))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid stats\0".as_ptr()) as *const u8));
        return;
    }
    vdev_id = (*((*(ev)).vdev_summary_stats)).vdev_id;
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"cache_station_stats_cb\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"cache_station_stats_cb\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            {
                { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                    if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_2; }
                    if (((((*(link_info)).vdev_id) as i32)) != (((vdev_id) as i32))) {
                        continue '__kf_loop_2;
                    }
                    copy_station_stats_to_adapter(link_info, ev);
                    wlan_hdd_get_peer_rx_rate_stats(link_info);
                    hdd_adapter_dev_put_debug(adapter, dbgid);
                    if !(next_adapter).is_null() {
                        hdd_adapter_dev_put_debug(next_adapter, dbgid);
                    }
                    return;
                }
            }
            hdd_adapter_dev_put_debug(adapter, dbgid);
        }
    }
}

// source line 3355
unsafe extern "C" fn wlan_hdd_get_mlo_vdev_params(mut adapter: *mut hdd_adapter, mut req_info: *mut request_info, mut req: *mut tSirLLStatsGetReq) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (*((*(adapter)).hdd_ctx)).psoc;
    let mut info: *mut mlo_stats_vdev_params = (((&raw mut (*(req_info)).ml_vdev_info)) as *mut mlo_stats_vdev_params);
    let mut i: i32 = 0 as i32;
    let mut bmap: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    (*(req)).is_mlo_req = wlan_vdev_mlme_get_is_mlo_vdev(psoc, (*((*(adapter)).deflink)).vdev_id);
    status = mlo_get_mlstats_vdev_params(psoc, info, (*((*(adapter)).deflink)).vdev_id);
    if (((0 as u32)) != (status)) {
        return status;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(info)).ml_vdev_count) as i32)))) { break '__kf_loop_1; }
            { let __old = bmap; let __nv = (__old | ((((((1 as i32)) << (((((*((((&raw mut (*(info)).ml_vdev_id)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u32))) as u32))); bmap = __nv; __nv };
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((((&raw mut (*(info)).ml_vdev_id)) as *mut u8)).wrapping_offset((i) as isize)), (((81 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_mlo_vdev_params\0".as_ptr()) as *const u8), (((*((((&raw mut (*(info)).ml_vdev_id)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                return (((4 as i32)) as u32);
            }
            peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((81 as i32)) as u32));
            if (!(!(peer).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_mlo_vdev_params\0".as_ptr()) as *const u8));
                __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_get_mlo_vdev_params\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            qdf_mem_copy((((((((((((((&raw mut (*(req_info)).ml_peer_mac_addr)) as *mut [u8; 6])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer)).macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            wlan_objmgr_peer_release_ref(peer, (((81 as i32)) as u32));
            __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_get_mlo_vdev_params\0".as_ptr()) as *const u8));
        }
    }
    (*(req)).mlo_vdev_id_bitmap = bmap;
    return (0 as u32);
}

// source line 3413
unsafe extern "C" fn wlan_hdd_set_station_stats_request_pending(mut link_info: *mut wlan_hdd_link_info, mut req: *mut tSirLLStatsGetReq) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut info: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut psoc: *mut wlan_objmgr_psoc = (*((*(adapter)).hdd_ctx)).psoc;
    let mut is_mlo_vdev: bool = ((0 as i32)) != 0;
    let mut status: u32 = (((4 as i32)) as u32);
    if (!((*((*(adapter)).hdd_ctx)).is_get_station_clubbed_in_ll_stats_req)) {
        return status;
    }
    if ucfg_mc_cp_stats_is_req_pending(psoc, (((1 as i32)) as u32)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Station stats request pending\0".as_ptr()) as *const u8));
        return status;
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((81 as i32)) as u32), ((b"wlan_hdd_set_station_stats_request_pending\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return status;
    }
    (info).cookie = ((adapter) as *mut core::ffi::c_void);
    ((info).u).get_station_stats_cb = Some(cache_station_stats_cb);
    (info).vdev_id = (((*(link_info)).vdev_id) as u32);
    is_mlo_vdev = wlan_vdev_mlme_get_is_mlo_vdev(psoc, (*(link_info)).vdev_id);
    if is_mlo_vdev {
        status = wlan_hdd_get_mlo_vdev_params(adapter, (((&raw mut (info))) as *mut request_info), req);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get vdev params for mlo stats\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_station_stats_request_pending\0".as_ptr()) as *const u8));
            __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_set_station_stats_request_pending\0".as_ptr()) as *const u8));
            return status;
        }
    }
    (info).pdev_id = ((wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev))) as u32);
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((81 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_station_stats_request_pending\0".as_ptr()) as *const u8));
        __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_set_station_stats_request_pending\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (info).peer_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer)).macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    wlan_objmgr_peer_release_ref(peer, (((81 as i32)) as u32));
    status = ucfg_mc_cp_stats_set_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (info))) as *mut request_info));
    __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_set_station_stats_request_pending\0".as_ptr()) as *const u8));
    return status;
}

// source line 3471
unsafe extern "C" fn wlan_hdd_reset_station_stats_request_pending(mut psoc: *mut wlan_objmgr_psoc, mut adapter: *mut hdd_adapter) {
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut pending: bool = ((0 as i32)) != 0;
    if (!((*((*(adapter)).hdd_ctx)).is_get_station_clubbed_in_ll_stats_req)) {
        return;
    }
    status = ucfg_mc_cp_stats_get_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_reset_station_stats_request_pending\0".as_ptr()) as *const u8));
        return;
    }
    ucfg_mc_cp_stats_reset_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info), (((&raw mut (pending))) as *mut bool));
}

// source line 3492
unsafe extern "C" fn wlan_hdd_stats_request_needed(mut adapter: *mut hdd_adapter) -> u32 {
    if (((*(adapter)).device_mode) != ((0 as u32))) {
        return (0 as u32);
    }
    if (!(!((*((*(adapter)).hdd_ctx)).config).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hdd config\0".as_ptr()) as *const u8), ((b"wlan_hdd_stats_request_needed\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (*((*(adapter)).hdd_ctx)).is_get_station_clubbed_in_ll_stats_req {
        let mut stats_cached_duration: u32 = ((qdf_system_ticks_to_msecs(qdf_system_ticks())).wrapping_sub((*(adapter)).sta_stats_cached_timestamp));
        if (((qdf_atomic_read((((&raw mut (*(adapter)).is_ll_stats_req_pending)) as *mut atomic_t))) != 0) || (((stats_cached_duration) <= ((*((*((*(adapter)).hdd_ctx)).config)).sta_stats_cache_expiry_time)))) {
            return (((6 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 3537
unsafe extern "C" fn wlan_hdd_send_mlo_ll_stats_to_user(mut adapter: *mut hdd_adapter) {
    if (!(wlan_hdd_is_mlo_connection((*(adapter)).deflink))) {
        return;
    }
    wlan_hdd_send_mlo_ll_iface_stats_to_user(adapter);
    wlan_hdd_send_mlo_ll_peer_stats_to_user(adapter);
}

// source line 3546
unsafe extern "C" fn wlan_hdd_send_ll_stats_req(mut link_info: *mut wlan_hdd_link_info, mut req: *mut tSirLLStatsGetReq) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut r#priv: *mut hdd_ll_stats_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ll_stats_priv);
    let mut stats: *mut hdd_ll_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ll_stats);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut ll_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    let mut vdev_req_status: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((56u64)) as u32);
__init.timeout_ms = (((3300 as i32)) as u32);
__init.dealloc = Some(wlan_hdd_dealloc_ll_stats);
__init } };
    '__lbl_exit: {
        ret = (0 as i32);
        stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ll_stats);
        adapter = (*(link_info)).adapter;
        hdd_ctx = (*(adapter)).hdd_ctx;
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(adapter)).dev)).name)) as *mut u8));
        status = wlan_hdd_set_ll_stats_request_pending(adapter);
        if (((0 as u32)) != (status)) {
            return qdf_status_to_os_return(status);
        }
        vdev_req_status = wlan_hdd_set_station_stats_request_pending(link_info, req);
        if (((0 as u32)) != (vdev_req_status)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Requesting LL_STATS only\0".as_ptr()) as *const u8));
            (*(req)).is_unified_ll_stats = ((0 as i32)) != 0;
        } else {
            (*(req)).is_unified_ll_stats = ((1 as i32)) != 0;
        }
        sme_radio_tx_mem_free();
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request Allocation Failure\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_ll_stats_req\0".as_ptr()) as *const u8));
            if (((0 as u32)) == (vdev_req_status)) {
                wlan_hdd_reset_station_stats_request_pending((*(hdd_ctx)).psoc, adapter);
            }
            return ((12 as i32)).wrapping_neg();
        }
        cookie = osif_request_cookie(request);
        r#priv = ((osif_request_priv(request)) as *mut hdd_ll_stats_priv);
        (*(r#priv)).request_id = (*(req)).reqId;
        (*(r#priv)).request_bitmap = (*(req)).paramIdMask;
        (*(r#priv)).vdev_id = (*(link_info)).vdev_id;
        (*(r#priv)).is_mlo_req = wlan_vdev_mlme_get_is_mlo_vdev((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
        if (*(r#priv)).is_mlo_req {
            (*(r#priv)).mlo_vdev_id_bitmap = (*(req)).mlo_vdev_id_bitmap;
        }
        qdf_spinlock_create((((&raw mut (*(r#priv)).ll_stats_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_send_ll_stats_req\0".as_ptr()) as *const u8), (3614 as i32));
        qdf_list_create((((&raw mut (*(r#priv)).ll_stats_q)) as *mut qdf_list_s), (((5 as i32)) as u32));
        status = sme_ll_stats_get_req((*(hdd_ctx)).mac_handle, req, cookie);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_ll_stats_get_req Failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_ll_stats_req\0".as_ptr()) as *const u8));
            ret = qdf_status_to_os_return(status);
            break '__lbl_exit;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            { let __lp = ((&raw mut (*(adapter)).ll_stats_failure_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out request id %d request bitmap 0x%x ll_stats failure count %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_ll_stats_req\0".as_ptr()) as *const u8), (*(r#priv)).request_id, (*(r#priv)).request_bitmap, (((*(adapter)).ll_stats_failure_count) as i32));
            qdf_spin_lock((((&raw mut (*(r#priv)).ll_stats_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_send_ll_stats_req\0".as_ptr()) as *const u8));
            (*(r#priv)).request_bitmap = (0 as u32);
            qdf_spin_unlock((((&raw mut (*(r#priv)).ll_stats_lock)) as *mut qdf_spinlock));
            sme_radio_tx_mem_free();
            ret = ((110 as i32)).wrapping_neg();
        } else {
            if (((0 as u32)) == (vdev_req_status)) {
                hdd_update_station_stats_cached_timestamp(adapter);
                hdd_update_link_state_cached_timestamp(adapter);
            }
            (*(adapter)).ll_stats_failure_count = (0 as u8);
        }
        qdf_spin_lock((((&raw mut (*(r#priv)).ll_stats_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_send_ll_stats_req\0".as_ptr()) as *const u8));
        status = qdf_list_remove_front((((&raw mut (*(r#priv)).ll_stats_q)) as *mut qdf_list_s), (((&raw mut (ll_node))) as *mut *mut list_head));
        qdf_spin_unlock((((&raw mut (*(r#priv)).ll_stats_lock)) as *mut qdf_spinlock));
        '__kf_loop_1: while (((0 as u32)) == (status)) {
            stats = { {
}
(((((((ll_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_ll_stats) };
            wlan_hdd_handle_ll_stats(link_info, stats, ret);
            __qdf_mem_free((*(stats)).result);
            __qdf_mem_free(((stats) as *mut core::ffi::c_void));
            qdf_spin_lock((((&raw mut (*(r#priv)).ll_stats_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_send_ll_stats_req\0".as_ptr()) as *const u8));
            status = qdf_list_remove_front((((&raw mut (*(r#priv)).ll_stats_q)) as *mut qdf_list_s), (((&raw mut (ll_node))) as *mut *mut list_head));
            qdf_spin_unlock((((&raw mut (*(r#priv)).ll_stats_lock)) as *mut qdf_spinlock));
        }
        qdf_list_destroy((((&raw mut (*(r#priv)).ll_stats_q)) as *mut qdf_list_s));
        if (((!((ret) != 0))) && ((((((*(req)).reqId) as u64)) != ((4294967295 as u64))))) {
            wlan_hdd_send_mlo_ll_stats_to_user(adapter);
        }
    } // label: exit
    qdf_atomic_set((((&raw mut (*(adapter)).is_ll_stats_req_pending)) as *mut atomic_t), (0 as i32));
    if (((0 as u32)) == (vdev_req_status)) {
        wlan_hdd_reset_station_stats_request_pending((*(hdd_ctx)).psoc, adapter);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    osif_request_put(request);
    if (((((*(adapter)).ll_stats_failure_count) as i32)) >= ((5 as i32))) {
        __cds_trigger_recovery((((27 as i32)) as u32), ((b"wlan_hdd_send_ll_stats_req\0".as_ptr()) as *const u8), (((3673 as i32)) as u32));
        (*(adapter)).ll_stats_failure_count = (0 as u8);
    }
    return ret;
    0 as i32
}

// source line 3680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_ll_stats_get(mut link_info: *mut wlan_hdd_link_info, mut req_id: u32, mut req_mask: u32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut get_req: tSirLLStatsGetReq = { let mut __init: tSirLLStatsGetReq = core::mem::zeroed();
__init.reqId = (0 as u32);
__init };
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"wlan_hdd_ll_stats_get\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((1 as i32)).wrapping_neg();
    }
    if hdd_cm_is_vdev_roaming(link_info) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Roaming in progress, cannot process the request\0".as_ptr()) as *const u8), ((b"wlan_hdd_ll_stats_get\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((16 as i32)).wrapping_neg();
    }
    if (!((*(adapter)).is_link_layer_stats_set)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: LL_STATs not set\0".as_ptr()) as *const u8), ((b"wlan_hdd_ll_stats_get\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(adapter)).dev)).name)) as *mut u8));
    (get_req).reqId = req_id;
    (get_req).paramIdMask = req_mask;
    (get_req).staId = (*(link_info)).vdev_id;
    rtnl_lock();
    errno = wlan_hdd_send_ll_stats_req(link_info, (((&raw mut (get_req))) as *mut tSirLLStatsGetReq));
    rtnl_unlock();
    if (errno) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Send LL stats req failed, id:%u, mask:%d, session:%d\0".as_ptr()) as *const u8), ((b"wlan_hdd_ll_stats_get\0".as_ptr()) as *const u8), req_id, req_mask, (((*(link_info)).vdev_id) as i32));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return errno;
}

// source line 3730
unsafe extern "C" fn __wlan_hdd_cfg80211_ll_stats_get(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut tb_vendor: [*mut nlattr; 3] = core::mem::zeroed::<[*mut nlattr; 3]>();
    let mut LinkLayerStatsGetReq: tSirLLStatsGetReq = core::mem::zeroed::<tSirLLStatsGetReq>();
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (*(adapter)).deflink;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_get\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_ll_stats_get\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (ret)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(adapter)).device_mode) == ((((7 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"device mode: %d not supported\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(adapter)).is_link_layer_stats_set)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"is_link_layer_stats_set: %d\0".as_ptr()) as *const u8), (((*(adapter)).is_link_layer_stats_set) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    if hdd_cm_is_vdev_roaming(link_info) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Roaming in progress, cannot process the request\0".as_ptr()) as *const u8));
        return ((16 as i32)).wrapping_neg();
    }
    if wlan_hdd_is_link_switch_in_progress(link_info) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Link Switch in progress, can't process the request\0".as_ptr()) as *const u8));
        return ((16 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb_vendor))) as *mut *mut nlattr), (2 as i32), ((((data) as *mut nlattr)) as *const nlattr), data_len, (((&raw const (qca_wlan_vendor_ll_get_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: max attribute not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_get\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request Id Not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_get\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Req Mask Not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_get\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (LinkLayerStatsGetReq).reqId = nla_get_u32((((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    (LinkLayerStatsGetReq).paramIdMask = nla_get_u32((((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    (LinkLayerStatsGetReq).staId = (*(link_info)).vdev_id;
    if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"__wlan_hdd_cfg80211_ll_stats_get\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_hdd_send_ll_stats_req(link_info, (((&raw mut (LinkLayerStatsGetReq))) as *mut tSirLLStatsGetReq));
    if (((0 as i32)) != (ret)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send LL stats request (id:%u)\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_get\0".as_ptr()) as *const u8), (LinkLayerStatsGetReq).reqId);
        return ret;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 3826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_ll_stats_get(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = 0 as i32;
    '__lbl_end: {
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        errno = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_ll_stats_get\0".as_ptr()) as *const u8));
        if (((0 as i32)) != (errno)) {
            return ((22 as i32)).wrapping_neg();
        }
        errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_ll_stats_get\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            return errno;
        }
        errno = wlan_hdd_qmi_get_sync_resume();
        if (errno) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qmi sync resume failed: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_ll_stats_get\0".as_ptr()) as *const u8), errno);
            break '__lbl_end;
        }
        errno = __wlan_hdd_cfg80211_ll_stats_get(wiphy, wdev, data, data_len);
        wlan_hdd_qmi_put_suspend();
    } // label: end
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_ll_stats_get\0".as_ptr()) as *const u8));
    return errno;
    0 as i32
}

// source line 3878
unsafe extern "C" fn __wlan_hdd_cfg80211_ll_stats_clear(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut tb_vendor: [*mut nlattr; 5] = core::mem::zeroed::<[*mut nlattr; 5]>();
    let mut LinkLayerStatsClearReq: tSirLLStatsClearReq = core::mem::zeroed::<tSirLLStatsClearReq>();
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut statsClearReqMask: u32 = 0 as u32;
    let mut stopReq: u8 = 0 as u8;
    let mut errno: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_clear\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_ll_stats_clear\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(adapter)).is_link_layer_stats_set)) {
        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: is_link_layer_stats_set : %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_clear\0".as_ptr()) as *const u8), (((*(adapter)).is_link_layer_stats_set) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb_vendor))) as *mut *mut nlattr), (4 as i32), ((((data) as *mut nlattr)) as *const nlattr), data_len, (((&raw const (qca_wlan_vendor_ll_clr_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STATS_CLR_MAX is not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_clear\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null()))) || ((!(!((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in LL_STATS CLR CONFIG PARA\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_clear\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    statsClearReqMask = { let __lp = ((&raw mut (LinkLayerStatsClearReq).statsClearReqMask)) as *mut u32; let __v: u32 = nla_get_u32((((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr)); *__lp = __v; __v };
    stopReq = { let __lp = ((&raw mut (LinkLayerStatsClearReq).stopReq)) as *mut u8; let __v: u8 = nla_get_u8((((*((((&raw mut (tb_vendor))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr)); *__lp = __v; __v };
    (LinkLayerStatsClearReq).reqId = (((1 as i32)) as u32);
    (LinkLayerStatsClearReq).staId = (*((*(adapter)).deflink)).vdev_id;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"LL_STATS_CLEAR reqId = %d, staId = %d, statsClearReqMask = 0x%X, stopReq = %d\0".as_ptr()) as *const u8), (LinkLayerStatsClearReq).reqId, (((LinkLayerStatsClearReq).staId) as i32), (LinkLayerStatsClearReq).statsClearReqMask, (((LinkLayerStatsClearReq).stopReq) as i32));
    status = sme_ll_stats_clear_req((*(hdd_ctx)).mac_handle, (((&raw mut (LinkLayerStatsClearReq))) as *mut tSirLLStatsClearReq));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: stats clear request failed, %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_clear\0".as_ptr()) as *const u8), status);
        return ((22 as i32)).wrapping_neg();
    }
    skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (((40 as u64)) as i32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: skb allocation failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_clear\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    if (((nla_put_u32(skb, (3 as i32), statsClearReqMask)) != 0) || ((nla_put_u32(skb, (4 as i32), ((stopReq) as u32))) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LL_STATS_CLR put fail\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_clear\0".as_ptr()) as *const u8));
        kfree_skb(skb);
        return ((22 as i32)).wrapping_neg();
    }
    if ((((stopReq) as i32)) == ((1 as i32))) {
        (*(adapter)).is_link_layer_stats_set = ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return cfg80211_vendor_cmd_reply(skb);
}

// source line 3999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_ll_stats_clear(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_ll_stats_clear\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_ll_stats_clear(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_ll_stats_clear\0".as_ptr()) as *const u8));
    return errno;
}

// source line 4025
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_clear_link_layer_stats(mut adapter: *mut hdd_adapter) {
    let mut link_layer_stats_clear_req: tSirLLStatsClearReq = core::mem::zeroed::<tSirLLStatsClearReq>();
    let mut mac_handle: *mut opaque_mac_handle = (*((*(adapter)).hdd_ctx)).mac_handle;
    (link_layer_stats_clear_req).statsClearReqMask = (((448 as i32)) as u32);
    (link_layer_stats_clear_req).stopReq = (0 as u8);
    (link_layer_stats_clear_req).reqId = (((1 as i32)) as u32);
    (link_layer_stats_clear_req).staId = (*((*(adapter)).deflink)).vdev_id;
    sme_ll_stats_clear_req(mac_handle, (((&raw mut (link_layer_stats_clear_req))) as *mut tSirLLStatsClearReq));
}

// source line 4046
#[inline(always)]
unsafe extern "C" fn hdd_populate_per_peer_ps_info(mut wifi_peer_info: *mut wifi_peer_info, mut vendor_event: *mut sk_buff) -> i32 {
    if (!(!(wifi_peer_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pointer to peer info.\0".as_ptr()) as *const u8), ((b"hdd_populate_per_peer_ps_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((nla_put_u32(vendor_event, (7 as i32), wifi_peer_info::__fld_get_power_saving(((wifi_peer_info) as *const wifi_peer_info)))) != 0) || ((nla_put(vendor_event, (8 as i32), (6 as i32), (((((&raw mut (*(wifi_peer_info)).peer_macaddr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void))) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail.\0".as_ptr()) as *const u8), ((b"hdd_populate_per_peer_ps_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4073
unsafe extern "C" fn hdd_populate_wifi_peer_ps_info(mut data: *mut wifi_peer_stat, mut vendor_event: *mut sk_buff) -> i32 {
    let mut peer_num: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut wifi_peer_info: *mut wifi_peer_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_peer_info);
    let mut peer_info: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut peers: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    if (!(!(data).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pointer to Wifi peer stat.\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_peer_ps_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    peer_num = (*(data)).num_peers;
    if ((peer_num) == ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer number is zero.\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_peer_ps_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put_u32(vendor_event, (17 as i32), peer_num)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_peer_ps_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    peer_info = nla_nest_start(vendor_event, (3 as i32));
    if (!(!(peer_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_peer_ps_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (peer_num))) { break '__kf_loop_1; }
            wifi_peer_info = (((((((&raw mut (*(data)).peer_info)) as *mut wifi_peer_info)).wrapping_offset((i) as isize))) as *mut wifi_peer_info);
            peers = nla_nest_start(vendor_event, ((i) as i32));
            if (!(!(peers).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_peer_ps_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (hdd_populate_per_peer_ps_info(wifi_peer_info, vendor_event)) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            nla_nest_end(vendor_event, peers);
        }
    }
    nla_nest_end(vendor_event, peer_info);
    return (0 as i32);
}

// source line 4132
#[inline(always)]
unsafe extern "C" fn hdd_populate_tx_failure_info(mut tx_fail: *mut sir_wifi_iface_tx_fail, mut skb: *mut sk_buff) -> i32 {
    let mut status: i32 = (0 as i32);
    if (((!(!(tx_fail).is_null()))) || ((!(!(skb).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((nla_put_u32(skb, (4 as i32), (((*(tx_fail)).tid) as u32))) != 0) || ((nla_put_u32(skb, (5 as i32), (((*(tx_fail)).msdu_num) as u32))) != 0))) || ((nla_put_u32(skb, (6 as i32), (*(tx_fail)).status)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_tx_failure_info\0".as_ptr()) as *const u8));
        status = ((22 as i32)).wrapping_neg();
    }
    return status;
}

// source line 4161
unsafe extern "C" fn hdd_populate_wifi_channel_cca_info(mut cca: *mut sir_wifi_chan_cca_stats, mut vendor_event: *mut sk_buff) -> i32 {
    if (!(!(cca).is_null())) {
        return (0 as i32);
    }
    if (((((((((((((((((nla_put_u32(vendor_event, (54 as i32), (*(cca)).idle_time)) != 0) || ((nla_put_u32(vendor_event, (55 as i32), (*(cca)).tx_time)) != 0))) || ((nla_put_u32(vendor_event, (61 as i32), (*(cca)).rx_in_bss_time)) != 0))) || ((nla_put_u32(vendor_event, (62 as i32), (*(cca)).rx_out_bss_time)) != 0))) || ((nla_put_u32(vendor_event, (57 as i32), (*(cca)).rx_busy_time)) != 0))) || ((nla_put_u32(vendor_event, (58 as i32), (*(cca)).rx_in_bad_cond_time)) != 0))) || ((nla_put_u32(vendor_event, (59 as i32), (*(cca)).tx_in_bad_cond_time)) != 0))) || ((nla_put_u32(vendor_event, (60 as i32), (*(cca)).wlan_not_avail_time)) != 0))) || ((nla_put_u32(vendor_event, (11 as i32), (*(cca)).vdev_id)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_channel_cca_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4209
unsafe extern "C" fn hdd_populate_wifi_signal_info(mut peer_signal: *mut sir_wifi_peer_signal_stats, mut skb: *mut sk_buff) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut chain_count: u32 = 0 as u32;
    let mut chains: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut att: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    if (!(!(peer_signal).is_null())) {
        return (0 as i32);
    }
    chain_count = (if (((*(peer_signal)).num_chain) < ((((8 as i32)) as u32))) { (*(peer_signal)).num_chain } else { (((8 as i32)) as u32) });
    if (nla_put_u32(skb, (63 as i32), chain_count)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_signal_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    att = nla_nest_start(skb, (64 as i32));
    if (!(!(att).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_signal_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (chain_count))) { break '__kf_loop_1; }
            chains = nla_nest_start(skb, ((i) as i32));
            if (!(!(chains).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_signal_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"SNR=%d, NF=%d, Rx=%d, Tx=%d\0".as_ptr()) as *const u8), (*((((&raw mut (*(peer_signal)).per_ant_snr)) as *mut i32)).wrapping_offset((i) as isize)), (*((((&raw mut (*(peer_signal)).nf)) as *mut i32)).wrapping_offset((i) as isize)), (*((((&raw mut (*(peer_signal)).per_ant_rx_mpdus)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (*(peer_signal)).per_ant_tx_mpdus)) as *mut u32)).wrapping_offset((i) as isize)));
            if (((((((nla_put_u32(skb, (65 as i32), (((*((((&raw mut (*(peer_signal)).per_ant_snr)) as *mut i32)).wrapping_offset((i) as isize))) as u32))) != 0) || ((nla_put_u32(skb, (66 as i32), (((*((((&raw mut (*(peer_signal)).nf)) as *mut i32)).wrapping_offset((i) as isize))) as u32))) != 0))) || ((nla_put_u32(skb, (38 as i32), (*((((&raw mut (*(peer_signal)).per_ant_rx_mpdus)) as *mut u32)).wrapping_offset((i) as isize)))) != 0))) || ((nla_put_u32(skb, (22 as i32), (*((((&raw mut (*(peer_signal)).per_ant_tx_mpdus)) as *mut u32)).wrapping_offset((i) as isize)))) != 0)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_signal_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            nla_nest_end(skb, chains);
        }
    }
    nla_nest_end(skb, att);
    return (0 as i32);
}

// source line 4278
unsafe extern "C" fn hdd_populate_wifi_wmm_ac_tx_info(mut tx_stats: *mut sir_wifi_tx, mut skb: *mut sk_buff) -> i32 {
    let mut agg_size: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut succ_mcs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut fail_mcs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut delay: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_put_attr_fail: {
        if (!(!(tx_stats).is_null())) {
            return (0 as i32);
        }
        agg_size = (*(tx_stats)).mpdu_aggr_size;
        succ_mcs = (*(tx_stats)).success_mcs;
        fail_mcs = (*(tx_stats)).fail_mcs;
        delay = (*(tx_stats)).delay;
        if (((((((((((((((((((((((nla_put_u32(skb, (21 as i32), (*(tx_stats)).msdus)) != 0) || ((nla_put_u32(skb, (22 as i32), (*(tx_stats)).mpdus)) != 0))) || ((nla_put_u32(skb, (23 as i32), (*(tx_stats)).ppdus)) != 0))) || ((nla_put_u32(skb, (24 as i32), (*(tx_stats)).bytes)) != 0))) || ((nla_put_u32(skb, (25 as i32), (*(tx_stats)).drops)) != 0))) || ((nla_put_u32(skb, (26 as i32), (*(tx_stats)).drop_bytes)) != 0))) || ((nla_put_u32(skb, (27 as i32), (*(tx_stats)).retries)) != 0))) || ((nla_put_u32(skb, (28 as i32), (*(tx_stats)).failed)) != 0))) || ((nla_put_u32(skb, (30 as i32), (*(tx_stats)).aggr_len)) != 0))) || ((nla_put_u32(skb, (31 as i32), (*(tx_stats)).success_mcs_len)) != 0))) || ((nla_put_u32(skb, (32 as i32), (*(tx_stats)).fail_mcs_len)) != 0))) || ((nla_put_u32(skb, (36 as i32), (*(tx_stats)).delay_len)) != 0)) {
            break '__lbl_put_attr_fail;
        }
        if !(agg_size).is_null() {
            if (nla_put(skb, (33 as i32), (((*(tx_stats)).aggr_len) as i32), ((agg_size) as *const core::ffi::c_void))) != 0 {
                break '__lbl_put_attr_fail;
            }
        }
        if !(succ_mcs).is_null() {
            if (nla_put(skb, (34 as i32), (((*(tx_stats)).success_mcs_len) as i32), ((succ_mcs) as *const core::ffi::c_void))) != 0 {
                break '__lbl_put_attr_fail;
            }
        }
        if !(fail_mcs).is_null() {
            if (nla_put(skb, (35 as i32), (((*(tx_stats)).fail_mcs_len) as i32), ((fail_mcs) as *const core::ffi::c_void))) != 0 {
                break '__lbl_put_attr_fail;
            }
        }
        if !(delay).is_null() {
            if (nla_put(skb, (37 as i32), (((*(tx_stats)).delay_len) as i32), ((delay) as *const core::ffi::c_void))) != 0 {
                break '__lbl_put_attr_fail;
            }
        }
        return (0 as i32);
    } // label: put_attr_fail
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_wmm_ac_tx_info\0".as_ptr()) as *const u8));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 4365
unsafe extern "C" fn hdd_populate_wifi_wmm_ac_rx_info(mut rx_stats: *mut sir_wifi_rx, mut skb: *mut sk_buff) -> i32 {
    let mut mcs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut aggr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_put_attr_fail: {
        if (!(!(rx_stats).is_null())) {
            return (0 as i32);
        }
        aggr = (*(rx_stats)).mpdu_aggr;
        mcs = (*(rx_stats)).mcs;
        if (((((((((((((((((((nla_put_u32(skb, (38 as i32), (*(rx_stats)).mpdus)) != 0) || ((nla_put_u32(skb, (39 as i32), (*(rx_stats)).bytes)) != 0))) || ((nla_put_u32(skb, (40 as i32), (*(rx_stats)).ppdus)) != 0))) || ((nla_put_u32(skb, (41 as i32), (*(rx_stats)).ppdu_bytes)) != 0))) || ((nla_put_u32(skb, (42 as i32), (*(rx_stats)).mpdu_lost)) != 0))) || ((nla_put_u32(skb, (43 as i32), (*(rx_stats)).mpdu_retry)) != 0))) || ((nla_put_u32(skb, (44 as i32), (*(rx_stats)).mpdu_dup)) != 0))) || ((nla_put_u32(skb, (45 as i32), (*(rx_stats)).mpdu_discard)) != 0))) || ((nla_put_u32(skb, (46 as i32), (*(rx_stats)).aggr_len)) != 0))) || ((nla_put_u32(skb, (47 as i32), (*(rx_stats)).mcs_len)) != 0)) {
            break '__lbl_put_attr_fail;
        }
        if !(aggr).is_null() {
            if (nla_put(skb, (49 as i32), (((*(rx_stats)).aggr_len) as i32), ((aggr) as *const core::ffi::c_void))) != 0 {
                break '__lbl_put_attr_fail;
            }
        }
        if !(mcs).is_null() {
            if (nla_put(skb, (48 as i32), (((*(rx_stats)).mcs_len) as i32), ((mcs) as *const core::ffi::c_void))) != 0 {
                break '__lbl_put_attr_fail;
            }
        }
        return (0 as i32);
    } // label: put_attr_fail
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_wmm_ac_rx_info\0".as_ptr()) as *const u8));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 4433
unsafe extern "C" fn hdd_populate_wifi_wmm_ac_info(mut ac_stats: *mut sir_wifi_ll_ext_wmm_ac_stats, mut skb: *mut sk_buff) -> i32 {
    let mut wmm: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    '__lbl_put_attr_fail: {
        '__lbl_nest_start_fail: {
            wmm = nla_nest_start(skb, (((*(ac_stats)).r#type) as i32));
            if (!(!(wmm).is_null())) {
                break '__lbl_nest_start_fail;
            }
            if (((hdd_populate_wifi_wmm_ac_tx_info((*(ac_stats)).tx_stats, skb)) != 0) || ((hdd_populate_wifi_wmm_ac_rx_info((*(ac_stats)).rx_stats, skb)) != 0)) {
                break '__lbl_put_attr_fail;
            }
            nla_nest_end(skb, wmm);
            return (0 as i32);
        } // label: nest_start_fail
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_wmm_ac_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    } // label: put_attr_fail
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_wmm_ac_info\0".as_ptr()) as *const u8));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 4466
unsafe extern "C" fn hdd_populate_wifi_ll_ext_peer_info(mut peers: *mut sir_wifi_ll_ext_peer_stats, mut skb: *mut sk_buff) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut wmm_ac: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    if (((((((((((((((nla_put_u32(skb, (12 as i32), (*(peers)).peer_id)) != 0) || ((nla_put_u32(skb, (11 as i32), (*(peers)).vdev_id)) != 0))) || ((nla_put_u32(skb, (50 as i32), (*(peers)).sta_ps_inds)) != 0))) || ((nla_put_u32(skb, (51 as i32), (*(peers)).sta_ps_durs)) != 0))) || ((nla_put_u32(skb, (52 as i32), (*(peers)).rx_probe_reqs)) != 0))) || ((nla_put_u32(skb, (53 as i32), (*(peers)).rx_oth_mgmts)) != 0))) || ((nla_put(skb, (8 as i32), (6 as i32), (((((&raw mut (*(peers)).mac_address)) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((hdd_populate_wifi_signal_info((((&raw mut (*(peers)).peer_signal_stats)) as *mut sir_wifi_peer_signal_stats), skb)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put peer signal attr failed\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_ll_ext_peer_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmm_ac = nla_nest_start(skb, (6 as i32));
    if (!(!(wmm_ac).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_ll_ext_peer_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (hdd_populate_wifi_wmm_ac_info((((((((&raw mut (*(peers)).ac_stats)) as *mut sir_wifi_ll_ext_wmm_ac_stats)).wrapping_offset((i) as isize))) as *mut sir_wifi_ll_ext_wmm_ac_stats), skb)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put WMM AC attr failed\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_ll_ext_peer_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    nla_nest_end(skb, wmm_ac);
    return (0 as i32);
}

// source line 4523
unsafe extern "C" fn hdd_populate_wifi_ll_ext_stats(mut stats: *mut sir_wifi_ll_ext_stats, mut skb: *mut sk_buff) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut peer: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut peer_info: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut channels: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut channel_info: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    '__lbl_put_attr_fail: {
        if (((((((((((((nla_put_u32(skb, (10 as i32), (*(stats)).trigger_cond_id)) != 0) || ((nla_put_u32(skb, (15 as i32), (*(stats)).cca_chgd_bitmap)) != 0))) || ((nla_put_u32(skb, (16 as i32), (*(stats)).sig_chgd_bitmap)) != 0))) || ((nla_put_u32(skb, (13 as i32), (*(stats)).tx_chgd_bitmap)) != 0))) || ((nla_put_u32(skb, (14 as i32), (*(stats)).rx_chgd_bitmap)) != 0))) || ((nla_put_u32(skb, (18 as i32), (((*(stats)).channel_num) as u32))) != 0))) || ((nla_put_u32(skb, (17 as i32), (((*(stats)).peer_num) as u32))) != 0)) {
            break '__lbl_put_attr_fail;
        }
        channels = nla_nest_start(skb, (19 as i32));
        if (!(!(channels).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_ll_ext_stats\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(stats)).channel_num) as u32)))) { break '__kf_loop_1; }
                channel_info = nla_nest_start(skb, ((i) as i32));
                if (!(!(channel_info).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_ll_ext_stats\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                if (hdd_populate_wifi_channel_cca_info((((((*(stats)).cca).wrapping_offset((i) as isize))) as *mut sir_wifi_chan_cca_stats), skb)) != 0 {
                    break '__lbl_put_attr_fail;
                }
                nla_nest_end(skb, channel_info);
            }
        }
        nla_nest_end(skb, channels);
        peer_info = nla_nest_start(skb, (20 as i32));
        if (!(!(peer_info).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_ll_ext_stats\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(stats)).peer_num) as u32)))) { break '__kf_loop_2; }
                peer = nla_nest_start(skb, ((i) as i32));
                if (!(!(peer).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_ll_ext_stats\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                if (hdd_populate_wifi_ll_ext_peer_info((((((*(stats)).peer_stats).wrapping_offset((i) as isize))) as *mut sir_wifi_ll_ext_peer_stats), skb)) != 0 {
                    break '__lbl_put_attr_fail;
                }
                nla_nest_end(skb, peer);
            }
        }
        nla_nest_end(skb, peer_info);
        return (0 as i32);
    } // label: put_attr_fail
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_wifi_ll_ext_stats\0".as_ptr()) as *const u8));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 4612
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_link_layer_stats_ext_callback(mut ctx: *mut opaque_hdd_handle, mut rsp: *mut tSirLLStatsResults) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut param_id: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut peer_stats: *mut wifi_peer_stat = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_peer_stat);
    let mut results: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut status: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(rsp).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid result.\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_link_layer_stats_ext_callback\0".as_ptr()) as *const u8));
        return;
    }
    hdd_ctx = hdd_handle_to_context(ctx);
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_link_layer_stats_ext_callback\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (status)) {
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (((*(rsp)).ifaceId) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id %d does not exist with host.\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_link_layer_stats_ext_callback\0".as_ptr()) as *const u8), (((*(rsp)).ifaceId) as i32));
        return;
    }
    index = (((9 as i32)) as u32);
    skb = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), (4112 as i32), ((index) as i32), (3264 as u32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed.\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_link_layer_stats_ext_callback\0".as_ptr()) as *const u8));
        return;
    }
    results = (((&raw mut (*(rsp)).results)) as *mut u8);
    param_id = (*(rsp)).paramId;
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: LL_STATS RESP paramID = 0x%x, ifaceId = %u, result = %pK\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_link_layer_stats_ext_callback\0".as_ptr()) as *const u8), (*(rsp)).paramId, (((*(rsp)).ifaceId) as i32), (((&raw mut (*(rsp)).results)) as *mut u8));
    if (((param_id) & ((((256 as i32)) as u32)))) != 0 {
        peer_stats = ((results) as *mut wifi_peer_stat);
        status = hdd_populate_wifi_peer_ps_info(peer_stats, skb);
    } else {
        if (((param_id) & ((((512 as i32)) as u32)))) != 0 {
            let mut tx_fail: *mut sir_wifi_iface_tx_fail = ((results) as *mut sir_wifi_iface_tx_fail);
            status = hdd_populate_tx_failure_info(tx_fail, skb);
        } else {
            if (((param_id) & ((((1024 as i32)) as u32)))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MAC counters stats\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_link_layer_stats_ext_callback\0".as_ptr()) as *const u8));
                status = hdd_populate_wifi_ll_ext_stats((((((&raw mut (*(rsp)).results)) as *mut u8)) as *mut sir_wifi_ll_ext_stats), skb);
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Unknown link layer stats\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_link_layer_stats_ext_callback\0".as_ptr()) as *const u8));
                status = ((22 as i32)).wrapping_neg();
            }
        }
    }
    if ((status) == ((0 as i32))) {
        cfg80211_vendor_event(skb, (3264 as u32));
    } else {
        kfree_skb(skb);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 4899
unsafe extern "C" fn __wlan_hdd_cfg80211_ll_stats_ext_set_param(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    let mut period: u32 = 0 as u32;
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut thresh: sir_ll_ext_stats_threshold = core::mem::zeroed::<sir_ll_ext_stats_threshold>();
    let mut tb: [*mut nlattr; 69] = core::mem::zeroed::<[*mut nlattr; 69]>();
    '__lbl_set_period: {
        '__lbl_set_thresh: {
            dev = (*(wdev)).netdev;
            adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
            hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
            thresh = { let mut __init: sir_ll_ext_stats_threshold = core::mem::zeroed();
__init.period = (0 as u32);
__init };
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
            if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
                qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: command not allowed in ftm mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_ext_set_param\0".as_ptr()) as *const u8));
                return ((1 as i32)).wrapping_neg();
            }
            errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_ll_stats_ext_set_param\0".as_ptr()) as *const u8));
            if (errno) != 0 {
                return ((1 as i32)).wrapping_neg();
            }
            if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (68 as i32), ((((data) as *mut nlattr)) as *const nlattr), data_len, (((&raw const (qca_wlan_vendor_ll_ext_policy))) as *const nla_policy))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: maximum attribute not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_ext_set_param\0".as_ptr()) as *const u8));
                return ((1 as i32)).wrapping_neg();
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null() {
                period = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
                if ((((period) != ((0 as u32)))) && (((period) < ((((10 as i32)) as u32))))) {
                    period = (((10 as i32)) as u32);
                }
                break '__lbl_set_period;
            }
            if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
                (thresh).global = (0 as u32);
                qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: global thresh is not set\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_ext_set_param\0".as_ptr()) as *const u8));
            } else {
                (thresh).global_threshold = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
                (thresh).global = (((1 as i32)) as u32);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"globle thresh is %d\0".as_ptr()) as *const u8), (thresh).global_threshold);
            }
            if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((9 as i32)) as isize))).is_null())) {
                (thresh).global = (0 as u32);
                qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: global thresh is not enabled\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_ext_set_param\0".as_ptr()) as *const u8));
            } else {
                (thresh).global = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((9 as i32)) as isize))) as *const nlattr));
                __qdf_trace_noop((((51 as i32)) as u32), ((b"global is %d\0".as_ptr()) as *const u8), (thresh).global);
            }
            (thresh).enable_bitmap = (0 as u32);
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((13 as i32)) as isize))).is_null() {
                (thresh).tx_bitmap = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((13 as i32)) as isize))) as *const nlattr));
                (thresh).enable_bitmap = (((1 as i32)) as u32);
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((14 as i32)) as isize))).is_null() {
                (thresh).rx_bitmap = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((14 as i32)) as isize))) as *const nlattr));
                (thresh).enable_bitmap = (((1 as i32)) as u32);
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((15 as i32)) as isize))).is_null() {
                (thresh).cca_bitmap = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((15 as i32)) as isize))) as *const nlattr));
                (thresh).enable_bitmap = (((1 as i32)) as u32);
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((16 as i32)) as isize))).is_null() {
                (thresh).signal_bitmap = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((16 as i32)) as isize))) as *const nlattr));
                (thresh).enable_bitmap = (((1 as i32)) as u32);
            }
            if (((!(((thresh).global) != 0))) && ((!(((thresh).enable_bitmap) != 0)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: threshold will be disabled.\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_ext_set_param\0".as_ptr()) as *const u8));
                (thresh).enable = (0 as u32);
                break '__lbl_set_thresh;
            } else {
                (thresh).enable = (((1 as i32)) as u32);
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((21 as i32)) as isize))).is_null() {
                ((thresh).tx).msdu = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((21 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((22 as i32)) as isize))).is_null() {
                ((thresh).tx).mpdu = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((22 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((23 as i32)) as isize))).is_null() {
                ((thresh).tx).ppdu = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((23 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((24 as i32)) as isize))).is_null() {
                ((thresh).tx).bytes = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((24 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((25 as i32)) as isize))).is_null() {
                ((thresh).tx).msdu_drop = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((25 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((26 as i32)) as isize))).is_null() {
                ((thresh).tx).byte_drop = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((26 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((27 as i32)) as isize))).is_null() {
                ((thresh).tx).mpdu_retry = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((27 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((28 as i32)) as isize))).is_null() {
                ((thresh).tx).mpdu_fail = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((28 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((29 as i32)) as isize))).is_null() {
                ((thresh).tx).ppdu_fail = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((29 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((33 as i32)) as isize))).is_null() {
                ((thresh).tx).aggregation = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((33 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((34 as i32)) as isize))).is_null() {
                ((thresh).tx).succ_mcs = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((34 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((35 as i32)) as isize))).is_null() {
                ((thresh).tx).fail_mcs = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((35 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((37 as i32)) as isize))).is_null() {
                ((thresh).tx).delay = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((37 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((38 as i32)) as isize))).is_null() {
                ((thresh).rx).mpdu = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((38 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((39 as i32)) as isize))).is_null() {
                ((thresh).rx).bytes = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((39 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((40 as i32)) as isize))).is_null() {
                ((thresh).rx).ppdu = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((40 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((41 as i32)) as isize))).is_null() {
                ((thresh).rx).ppdu_bytes = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((41 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((42 as i32)) as isize))).is_null() {
                ((thresh).rx).mpdu_lost = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((42 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((43 as i32)) as isize))).is_null() {
                ((thresh).rx).mpdu_retry = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((43 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((44 as i32)) as isize))).is_null() {
                ((thresh).rx).mpdu_dup = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((44 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((45 as i32)) as isize))).is_null() {
                ((thresh).rx).mpdu_discard = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((45 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((49 as i32)) as isize))).is_null() {
                ((thresh).rx).aggregation = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((49 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((48 as i32)) as isize))).is_null() {
                ((thresh).rx).mcs = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((48 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((50 as i32)) as isize))).is_null() {
                ((thresh).rx).ps_inds = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((50 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((51 as i32)) as isize))).is_null() {
                ((thresh).rx).ps_durs = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((51 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((52 as i32)) as isize))).is_null() {
                ((thresh).rx).probe_reqs = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((52 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((53 as i32)) as isize))).is_null() {
                ((thresh).rx).other_mgmt = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((53 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((54 as i32)) as isize))).is_null() {
                ((thresh).cca).idle_time = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((54 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((55 as i32)) as isize))).is_null() {
                ((thresh).cca).tx_time = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((55 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((61 as i32)) as isize))).is_null() {
                ((thresh).cca).rx_in_bss_time = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((61 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((62 as i32)) as isize))).is_null() {
                ((thresh).cca).rx_out_bss_time = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((62 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((57 as i32)) as isize))).is_null() {
                ((thresh).cca).rx_busy_time = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((57 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((58 as i32)) as isize))).is_null() {
                ((thresh).cca).rx_in_bad_cond_time = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((58 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((59 as i32)) as isize))).is_null() {
                ((thresh).cca).tx_in_bad_cond_time = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((59 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((60 as i32)) as isize))).is_null() {
                ((thresh).cca).wlan_not_avail_time = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((60 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((65 as i32)) as isize))).is_null() {
                ((thresh).signal).snr = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((65 as i32)) as isize))) as *const nlattr));
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((66 as i32)) as isize))).is_null() {
                ((thresh).signal).nf = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((66 as i32)) as isize))) as *const nlattr));
            }
        } // label: set_thresh
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: send thresh settings to target\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_ext_set_param\0".as_ptr()) as *const u8));
        status = sme_ll_stats_set_thresh((*(hdd_ctx)).mac_handle, (((&raw mut (thresh))) as *mut sir_ll_ext_stats_threshold));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_ll_stats_set_thresh failed.\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_ext_set_param\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        return (0 as i32);
    } // label: set_period
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: send period to target\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_ext_set_param\0".as_ptr()) as *const u8));
    errno = wma_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (131 as i32), period, (2 as i32));
    if (errno) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_cli_set_command set_period failed.\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_stats_ext_set_param\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
    0 as i32
}

// source line 5215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_ll_stats_ext_set_param(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_ll_stats_ext_set_param\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_ll_stats_ext_set_param(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_ll_stats_ext_set_param\0".as_ptr()) as *const u8));
    return errno;
}

// source line 5253
unsafe extern "C" fn __wlan_hdd_cfg80211_connected_chan_stats_request(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut is_vdev_connected: bool = false;
    let mut mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    is_vdev_connected = hdd_cm_is_vdev_connected((*(adapter)).deflink);
    mode = (*(adapter)).device_mode;
    if ((((mode) != ((0 as u32)))) || ((!(is_vdev_connected)))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d: reject chan stats req, mode:%d, conn:%d\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32), mode, ((is_vdev_connected) as i32));
        return ((1 as i32)).wrapping_neg();
    }
    status = ucfg_mlme_connected_chan_stats_request((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id);
    return qdf_status_to_os_return(status);
}

// source line 5279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_connected_chan_stats_req(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_connected_chan_stats_req\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_connected_chan_stats_request(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_connected_chan_stats_req\0".as_ptr()) as *const u8));
    return errno;
}

// source line 5310
unsafe extern "C" fn __wlan_hdd_cfg80211_stats_ext_request(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut stats_ext_req: sStatsExtRequestReq = core::mem::zeroed::<sStatsExtRequestReq>();
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut ret_val: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"__wlan_hdd_cfg80211_stats_ext_request\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    let mut txrx_req: cdp_txrx_stats_req = { let mut __init: cdp_txrx_stats_req = core::mem::zeroed();
__init.stats = (0 as u32);
__init };
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    ret_val = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_stats_ext_request\0".as_ptr()) as *const u8));
    if (ret_val) != 0 {
        return ret_val;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stats_ext_request\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_stats_ext_request\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    (txrx_req).stats = (((2 as i32)) as u32);
    (txrx_req).mac_id = (0 as u8);
    status = ((cdp_txrx_stats_request(soc, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (txrx_req))) as *mut cdp_txrx_stats_req))) as u32);
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get hw stats: %u\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stats_ext_request\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        ret_val = ((22 as i32)).wrapping_neg();
    }
    (stats_ext_req).request_data_len = ((data_len) as u32);
    (stats_ext_req).request_data = ((((data) as *mut core::ffi::c_void)) as *mut u8);
    status = cdp_request_rx_hw_stats(soc, (*((*(adapter)).deflink)).vdev_id);
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get hw stats: %u\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stats_ext_request\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        ret_val = ((22 as i32)).wrapping_neg();
    }
    status = sme_stats_ext_request((*((*(adapter)).deflink)).vdev_id, (((&raw mut (stats_ext_req))) as *mut sStatsExtRequestReq));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get fw stats: %u\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stats_ext_request\0".as_ptr()) as *const u8), status);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        ret_val = ((22 as i32)).wrapping_neg();
    }
    return ret_val;
}

// source line 5380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_stats_ext_request(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_stats_ext_request\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_stats_ext_request(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_stats_ext_request\0".as_ptr()) as *const u8));
    return errno;
}

// source line 5400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_stats_ext_callback(mut hdd_handle: *mut opaque_hdd_handle, mut data: *mut stats_ext_event) {
    let mut hdd_ctx: *mut hdd_context = hdd_handle_to_context(hdd_handle);
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: i32 = 0 as i32;
    let mut ret_val: i32 = 0 as i32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut index: u32 = (((2 as i32)) as u32);
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_stats_ext_callback\0".as_ptr()) as *const u8));
    if (status) != 0 {
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (*(data)).vdev_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id %d does not exist with host\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_stats_ext_callback\0".as_ptr()) as *const u8), (*(data)).vdev_id);
        return;
    }
    vendor_event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), (((((((((((*(data)).event_data_len) as u64)).wrapping_add((4u64)))).wrapping_add((((((16 as u64)) as i32)) as u64)))).wrapping_add((((((16 as u64)) as i32)) as u64)))) as i32), ((index) as i32), (3264 as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_stats_ext_callback\0".as_ptr()) as *const u8));
        return;
    }
    ret_val = nla_put_u32(vendor_event, (4 as i32), (((*((*((*(link_info)).adapter)).dev)).ifindex) as u32));
    if (ret_val) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR_IFINDEX put fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_stats_ext_callback\0".as_ptr()) as *const u8));
        kfree_skb(vendor_event);
        return;
    }
    ret_val = nla_put(vendor_event, (3 as i32), (((*(data)).event_data_len) as i32), (((((&raw mut (*(data)).event_data)) as *mut u8)) as *const core::ffi::c_void));
    if (ret_val) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR_STATS_EXT put fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_stats_ext_callback\0".as_ptr()) as *const u8));
        kfree_skb(vendor_event);
        return;
    }
    cfg80211_vendor_event(vendor_event, (3264 as u32));
}

// source line 5456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_stats_ext2_callback(mut hdd_handle: *mut opaque_hdd_handle, mut pmsg: *mut sir_sme_rx_aggr_hole_ind) {
    let mut hdd_ctx: *mut hdd_context = hdd_handle_to_context(hdd_handle);
    let mut status: i32 = 0 as i32;
    let mut data_size: u32 = 0 as u32;
    let mut hole_info_size: u32 = 0 as u32;
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut index: u32 = (((2 as i32)) as u32);
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_stats_ext2_callback\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (status)) {
        return;
    }
    if (!(!(pmsg).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg received here is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_stats_ext2_callback\0".as_ptr()) as *const u8));
        return;
    }
    hole_info_size = (((((((*(pmsg)).hole_cnt) as u64)).wrapping_mul((4u64)))) as u32);
    data_size = (((((4u64)).wrapping_add(((hole_info_size) as u64)))) as u32);
    vendor_event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((((((data_size).wrapping_add((((((16 as u64)) as i32)) as u32)))).wrapping_add((((((16 as u64)) as i32)) as u32)))) as i32), ((index) as i32), (3264 as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vendor_event_alloc failed for STATS_EXT2\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_stats_ext2_callback\0".as_ptr()) as *const u8));
        return;
    }
    if (nla_put_u32(vendor_event, (34 as i32), (*(pmsg)).hole_cnt)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s put fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_stats_ext2_callback\0".as_ptr()) as *const u8), ((b"QCA_WLAN_VENDOR_ATTR_RX_AGGREGATION_STATS_HOLES_NUM\0".as_ptr()) as *mut u8));
        kfree_skb(vendor_event);
        return;
    }
    if (nla_put(vendor_event, (35 as i32), ((hole_info_size) as i32), (((((((&raw mut (*(pmsg)).hole_info_array)) as *mut u32)) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s put fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_stats_ext2_callback\0".as_ptr()) as *const u8), ((b"QCA_WLAN_VENDOR_ATTR_RX_AGGREGATION_STATS_HOLES_INFO\0".as_ptr()) as *mut u8));
        kfree_skb(vendor_event);
        return;
    }
    cfg80211_vendor_event(vendor_event, (3264 as u32));
}

// source line 5555
unsafe extern "C" fn hdd_get_roam_rt_stats_event_len(mut roam_stats: *mut roam_stats_event, mut idx: u8) -> u32 {
    let mut len: u32 = (0 as u32);
    let mut i: u8 = (0 as u8);
    let mut num_cand: u8 = (0 as u8);
    if ((*((((&raw mut (*(roam_stats)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((idx) as isize))).present {
        { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    }
    if (((*(roam_stats)).roam_event_param).roam_invoke_fail_reason) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    }
    if (((*(roam_stats)).roam_event_param).roam_scan_state) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    }
    if ((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).present {
        if (((((((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).num_chan) as i32)) != 0) && (((((((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).r#type) as i32)) == ((0 as i32))))) {
            {
                i = (0 as u8);
                '__kf_loop_1: while ((((i) as i32)) < (((((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).num_chan) as i32))) {
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                }
            }
        }
        { let __old = len; let __nv = __old.wrapping_add(((((nla_total_size((((4u64)) as i32))).wrapping_mul(((i) as i32)))) as u32)); len = __nv; __nv };
        if (((((((*((((&raw mut (*(roam_stats)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).present) as i32)) != 0) && ((((*((((&raw mut (*(roam_stats)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).fail_reason) != 0)) {
            { let __old = num_cand; let __nv = (__old).wrapping_add(1); num_cand = __nv; __old };
        } else {
            if ((*((((&raw mut (*(roam_stats)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((idx) as isize))).present {
                {
                    i = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).num_ap) as i32)))) { break '__kf_loop_2; }
                        if ((((((*((((&raw mut ((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).r#type) as i32)) == ((2 as i32))) {
                            { let __old = num_cand; let __nv = (__old).wrapping_add(1); num_cand = __nv; __old };
                        }
                    }
                }
            }
        }
        { let __old = len; let __nv = __old.wrapping_add((((((4 as u64)) as i32)) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((((nla_total_size((6 as i32))).wrapping_mul(((num_cand) as i32)))) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((((nla_total_size((((4u64)) as i32))).wrapping_mul(((num_cand) as i32)))) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((((nla_total_size((((4u64)) as i32))).wrapping_mul(((num_cand) as i32)))) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((((nla_total_size((((4u64)) as i32))).wrapping_mul(((num_cand) as i32)))) as u32)); len = __nv; __nv };
    }
    if (len) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    }
    return len;
}

// source line 5637
unsafe extern "C" fn roam_rt_stats_fill_scan_freq(mut vendor_event: *mut sk_buff, mut idx: u8, mut roam_stats: *mut roam_stats_event) {
    let mut nl_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: u8 = 0 as u8;
    nl_attr = nla_nest_start(vendor_event, (8 as i32));
    if (!(!(nl_attr).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla nest start fail\0".as_ptr()) as *const u8), ((b"roam_rt_stats_fill_scan_freq\0".as_ptr()) as *const u8));
        kfree_skb(vendor_event);
        return;
    }
    if (((((((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).num_chan) as i32)) != 0) && (((((((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).r#type) as i32)) == ((0 as i32))))) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).num_chan) as i32)))) { break '__kf_loop_1; }
                if (nla_put_u32(vendor_event, ((i) as i32), (((*((((&raw mut ((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).chan_freq)) as *mut u16)).wrapping_offset((i) as isize))) as u32))) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to put freq at index %d\0".as_ptr()) as *const u8), ((b"roam_rt_stats_fill_scan_freq\0".as_ptr()) as *const u8), ((i) as i32));
                    kfree_skb(vendor_event);
                    return;
                }
            }
        }
    }
    nla_nest_end(vendor_event, nl_attr);
}

// source line 5673
unsafe extern "C" fn roam_rt_stats_fill_cand_info(mut vendor_event: *mut sk_buff, mut idx: u8, mut roam_stats: *mut roam_stats_event) {
    let mut nl_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nl_array: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut cand_ap: roam_ap = { let mut __init: roam_ap = core::mem::zeroed();
__init.num_cand = (0 as u32);
__init };
    let mut i: u8 = 0 as u8;
    let mut num_cand: u8 = (0 as u8);
    if (((((((((*((((&raw mut (*(roam_stats)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).present) as i32)) != 0) && ((((*((((&raw mut (*(roam_stats)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).fail_reason) != 0))) && (((((*((((&raw mut (*(roam_stats)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).fail_reason) != ((((255 as i32)) as u32))))) {
        { let __old = num_cand; let __nv = (__old).wrapping_add(1); num_cand = __nv; __old };
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).num_ap) as i32)))) { break '__kf_loop_1; }
                if ((((((((*((((&raw mut ((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).r#type) as i32)) == ((0 as i32)))) && ((((qdf_is_macaddr_equal((((((&raw mut ((*((((&raw mut (*(roam_stats)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).fail_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut ((*((((&raw mut ((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
                    qdf_copy_macaddr((((&raw mut (cand_ap).bssid)) as *mut qdf_mac_addr), (((((&raw mut ((*((((&raw mut ((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                    (cand_ap).rssi = ((((*((((&raw mut ((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).rssi) as i8);
                    (cand_ap).freq = ((*((((&raw mut ((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).freq;
                }
            }
        }
    } else {
        if ((*((((&raw mut (*(roam_stats)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((idx) as isize))).present {
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).num_ap) as i32)))) { break '__kf_loop_2; }
                    if ((((((*((((&raw mut ((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).r#type) as i32)) == ((2 as i32))) {
                        { let __old = num_cand; let __nv = (__old).wrapping_add(1); num_cand = __nv; __old };
                        qdf_copy_macaddr((((&raw mut (cand_ap).bssid)) as *mut qdf_mac_addr), (((((&raw mut ((*((((&raw mut ((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                        (cand_ap).rssi = ((((*((((&raw mut ((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).rssi) as i8);
                        (cand_ap).freq = ((*((((&raw mut ((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((i) as isize))).freq;
                    }
                }
            }
        }
    }
    nl_array = nla_nest_start(vendor_event, (6 as i32));
    if (!(!(nl_array).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nl array nest start fail\0".as_ptr()) as *const u8), ((b"roam_rt_stats_fill_cand_info\0".as_ptr()) as *const u8));
        kfree_skb(vendor_event);
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_cand) as i32)))) { break '__kf_loop_3; }
            nl_attr = nla_nest_start(vendor_event, ((i) as i32));
            if (!(!(nl_attr).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nl attr nest start fail\0".as_ptr()) as *const u8), ((b"roam_rt_stats_fill_cand_info\0".as_ptr()) as *const u8));
                kfree_skb(vendor_event);
                return;
            }
            if (nla_put(vendor_event, (1 as i32), (((6u64)) as i32), (((((&raw mut ((cand_ap).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s put fail\0".as_ptr()) as *const u8), ((b"roam_rt_stats_fill_cand_info\0".as_ptr()) as *const u8), ((b"ROAM_EVENTS_CANDIDATE_INFO_BSSID\0".as_ptr()) as *mut u8));
                kfree_skb(vendor_event);
                return;
            }
            if (nla_put_s32(vendor_event, (2 as i32), (((cand_ap).rssi) as i32))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s put fail\0".as_ptr()) as *const u8), ((b"roam_rt_stats_fill_cand_info\0".as_ptr()) as *const u8), ((b"ROAM_EVENTS_CANDIDATE_INFO_RSSI\0".as_ptr()) as *mut u8));
                kfree_skb(vendor_event);
                return;
            }
            if (nla_put_u32(vendor_event, (3 as i32), (((cand_ap).freq) as u32))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s put fail\0".as_ptr()) as *const u8), ((b"roam_rt_stats_fill_cand_info\0".as_ptr()) as *const u8), ((b"ROAM_EVENTS_CANDIDATE_INFO_FREQ\0".as_ptr()) as *mut u8));
                kfree_skb(vendor_event);
                return;
            }
            if (((((((*((((&raw mut (*(roam_stats)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).present) as i32)) != 0) && ((((*((((&raw mut (*(roam_stats)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).fail_reason) != 0)) {
                if (nla_put_u32(vendor_event, (4 as i32), ((*((((&raw mut (*(roam_stats)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).fail_reason)) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s put fail\0".as_ptr()) as *const u8), ((b"roam_rt_stats_fill_cand_info\0".as_ptr()) as *const u8), ((b"ROAM_EVENTS_CANDIDATE_FAIL_REASON\0".as_ptr()) as *mut u8));
                    kfree_skb(vendor_event);
                    return;
                }
            }
            nla_nest_end(vendor_event, nl_attr);
        }
    }
    nla_nest_end(vendor_event, nl_array);
}

// source line 5758
unsafe extern "C" fn wlan_hdd_cfg80211_typical_roam_events_callback(mut link_info: *mut wlan_hdd_link_info, mut roam_stats: *mut roam_stats_event, mut idx: u8) {
    let mut data_size: u32 = 0 as u32;
    let mut roam_event_type: u32 = (0 as u32);
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_cfg80211_typical_roam_events_callback\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_typical_roam_events_callback\0".as_ptr()) as *const u8))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hdd_ctx\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_typical_roam_events_callback\0".as_ptr()) as *const u8));
        return;
    }
    data_size = hdd_get_roam_rt_stats_event_len(roam_stats, idx);
    if (!((data_size) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No data requested\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_typical_roam_events_callback\0".as_ptr()) as *const u8));
        return;
    }
    { let __old = data_size; let __nv = __old.wrapping_add((((((16 as u64)) as i32)) as u32)); data_size = __nv; __nv };
    vendor_event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (((&raw mut (*((*(link_info)).adapter)).wdev)) as *mut wireless_dev), ((data_size) as i32), (51 as i32), (3264 as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vendor_event_alloc failed for ROAM_EVENTS_STATS\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_typical_roam_events_callback\0".as_ptr()) as *const u8));
        return;
    }
    if (((((((*((((&raw mut (*(roam_stats)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).present) as i32)) != 0) && ((((((*((((&raw mut (*(roam_stats)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((idx) as isize))).present) as i32)) != 0)) {
        roam_rt_stats_fill_scan_freq(vendor_event, idx, roam_stats);
        roam_rt_stats_fill_cand_info(vendor_event, idx, roam_stats);
    }
    if (((*(roam_stats)).roam_event_param).roam_scan_state) != 0 {
        { let __old = roam_event_type; let __nv = (__old | ((((8 as i32)) as u32))); roam_event_type = __nv; __nv };
        if (nla_put_u8(vendor_event, (7 as i32), ((((*(roam_stats)).roam_event_param).roam_scan_state) as u8))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s put fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_typical_roam_events_callback\0".as_ptr()) as *const u8), ((b"VENDOR_ATTR_ROAM_EVENTS_ROAM_SCAN_STATE\0".as_ptr()) as *mut u8));
            kfree_skb(vendor_event);
            return;
        }
        ((*(roam_stats)).roam_event_param).roam_scan_state = (0 as u32);
    }
    if ((*((((&raw mut (*(roam_stats)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((idx) as isize))).present {
        { let __old = roam_event_type; let __nv = (__old | ((((1 as i32)) as u32))); roam_event_type = __nv; __nv };
        if (nla_put_u32(vendor_event, (4 as i32), ((*((((&raw mut (*(roam_stats)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((idx) as isize))).trigger_reason)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s put fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_typical_roam_events_callback\0".as_ptr()) as *const u8), ((b"VENDOR_ATTR_ROAM_EVENTS_TRIGGER_REASON\0".as_ptr()) as *mut u8));
            kfree_skb(vendor_event);
            return;
        }
    }
    if (((*(roam_stats)).roam_event_param).roam_invoke_fail_reason) != 0 {
        { let __old = roam_event_type; let __nv = (__old | ((((4 as i32)) as u32))); roam_event_type = __nv; __nv };
        if (nla_put_u32(vendor_event, (5 as i32), ((*(roam_stats)).roam_event_param).roam_invoke_fail_reason)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s put fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_typical_roam_events_callback\0".as_ptr()) as *const u8), ((b"VENDOR_ATTR_ROAM_EVENTS_INVOKE_FAIL_REASON\0".as_ptr()) as *mut u8));
            kfree_skb(vendor_event);
            return;
        }
        ((*(roam_stats)).roam_event_param).roam_invoke_fail_reason = (0 as u32);
    }
    if (((((((*((((&raw mut (*(roam_stats)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).present) as i32)) != 0) && ((((*((((&raw mut (*(roam_stats)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).fail_reason) != 0)) {
        { let __old = roam_event_type; let __nv = (__old | ((((2 as i32)) as u32))); roam_event_type = __nv; __nv };
    }
    if (nla_put_u32(vendor_event, (3 as i32), roam_event_type)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s put fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_typical_roam_events_callback\0".as_ptr()) as *const u8), ((b"QCA_WLAN_VENDOR_ATTR_ROAM_EVENTS_TYPE\0".as_ptr()) as *mut u8));
        kfree_skb(vendor_event);
        return;
    }
    cfg80211_vendor_event(vendor_event, (3264 as u32));
}

// source line 5864
unsafe extern "C" fn wlan_hdd_fill_per_link_summary_stats(mut stats: *mut tagCsrSummaryStatsInfo, mut info: *mut station_info, mut link_info: *mut wlan_hdd_link_info) {
    let mut i: u8 = 0 as u8;
    let mut orig_cnt: u32 = 0 as u32;
    let mut orig_fail_cnt: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut peer_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut peer_stats: *mut cdp_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    '__lbl_exit: {
        hdd_ctx = (*((*(link_info)).adapter)).hdd_ctx;
        if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_fill_per_link_summary_stats\0".as_ptr()) as *const u8))) != 0 {
            return;
        }
        if (!(wlan_hdd_is_per_link_stats_supported(hdd_ctx))) {
            return;
        }
        peer_stats = ((__qdf_mem_malloc((4032u64), ((b"wlan_hdd_fill_per_link_summary_stats\0".as_ptr()) as *const u8), (((5883 as i32)) as u32))) as *mut cdp_peer_stats);
        if (!(!(peer_stats).is_null())) {
            return;
        }
        soc = ((__cds_get_context((((71 as i32)) as u32), ((b"wlan_hdd_fill_per_link_summary_stats\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
        peer_mac = (((&raw mut (((((*(link_info)).session).station).conn_info).bssid).bytes)) as *mut u8);
        status = ucfg_dp_get_per_link_peer_stats(soc, (*(link_info)).vdev_id, peer_mac, peer_stats, (((3 as i32)) as u32), (((1 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get per link peer stats for the peer: %pM\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_per_link_summary_stats\0".as_ptr()) as *const u8), peer_mac);
            break '__lbl_exit;
        }
        (*(info)).tx_retries = (0 as u32);
        (*(info)).tx_failed = (0 as u32);
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
                { let __lp = ((&raw mut (*(info)).tx_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(stats)).multiple_retry_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(info)).tx_failed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(stats)).fail_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            }
        }
        orig_cnt = (*(info)).tx_retries;
        orig_fail_cnt = (*(info)).tx_failed;
        (*(info)).tx_retries = ((*(peer_stats)).tx).retries_mpdu;
        { let __lp = ((&raw mut (*(info)).tx_failed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*(peer_stats)).tx).mpdu_success_with_retries); *__lp = __nv; __nv };
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"for peer: %pMtx retries adjust from %d to %d\0".as_ptr()) as *const u8), peer_mac, orig_cnt, (*(info)).tx_retries);
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"for peer: %pMtx failed adjust from %d to %d\0".as_ptr()) as *const u8), peer_mac, orig_fail_cnt, (*(info)).tx_failed);
    } // label: exit
    __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
}

// source line 5928
unsafe extern "C" fn wlan_hdd_fill_summary_stats(mut stats: *mut tagCsrSummaryStatsInfo, mut info: *mut station_info, mut vdev_id: u8) {
    let mut i: i32 = 0 as i32;
    let mut dp_stats: cds_vdev_dp_stats = core::mem::zeroed::<cds_vdev_dp_stats>();
    let mut orig_cnt: u32 = 0 as u32;
    let mut orig_fail_cnt: u32 = 0 as u32;
    (*(info)).rx_packets = (*(stats)).rx_frm_cnt;
    (*(info)).tx_packets = (0 as u32);
    (*(info)).tx_retries = (0 as u32);
    (*(info)).tx_failed = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            { let __lp = ((&raw mut (*(info)).tx_packets)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(stats)).tx_frm_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(info)).tx_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(stats)).multiple_retry_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(info)).tx_failed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(stats)).fail_cnt)) as *mut u32)).wrapping_offset((i) as isize))); *__lp = __nv; __nv };
        }
    }
    if cds_dp_get_vdev_stats(vdev_id, (((&raw mut (dp_stats))) as *mut cds_vdev_dp_stats)) {
        orig_cnt = (*(info)).tx_retries;
        orig_fail_cnt = (*(info)).tx_failed;
        (*(info)).tx_retries = (dp_stats).tx_retries_mpdu;
        { let __lp = ((&raw mut (*(info)).tx_failed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((dp_stats).tx_mpdu_success_with_retries); *__lp = __nv; __nv };
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"vdev %d tx retries adjust from %d to %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), orig_cnt, (*(info)).tx_retries);
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"tx failed adjust from %d to %d\0".as_ptr()) as *const u8), orig_fail_cnt, (*(info)).tx_failed);
    }
    { let __lp = ((&raw mut (*(info)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((7168 as u64))); *__lp = __nv; __nv };
}

// source line 5975
unsafe extern "C" fn wlan_hdd_get_sap_stats(mut link_info: *mut wlan_hdd_link_info, mut info: *mut station_info) -> i32 {
    let mut ret: i32 = wlan_hdd_get_station_stats(link_info);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get SAP stats; status:%d\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_sap_stats\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    wlan_hdd_fill_summary_stats((((&raw mut ((*(link_info)).hdd_stats).summary_stat)) as *mut tagCsrSummaryStatsInfo), info, (*(link_info)).vdev_id);
    return (0 as i32);
}

// source line 6001
unsafe extern "C" fn hdd_get_max_rate_legacy(mut stainfo: *mut hdd_station_info, mut rssidx: u8) -> u32 {
    let mut maxrate: u32 = (0 as u32);
    let mut maxidx: i32 = (12 as i32);
    let mut i: i32 = 0 as i32;
    if (((((((*(stainfo)).max_supp_idx) as i32)) != ((255 as i32)))) && (((maxidx) < ((((*(stainfo)).max_supp_idx) as i32))))) {
        maxidx = (((*(stainfo)).max_supp_idx) as i32);
    }
    if (((((((*(stainfo)).max_ext_idx) as i32)) != ((255 as i32)))) && (((maxidx) < ((((*(stainfo)).max_ext_idx) as i32))))) {
        maxidx = (((*(stainfo)).max_ext_idx) as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((14 as u64)))) { break '__kf_loop_1; }
            if ((((((*((((&raw const (supported_data_rate))) as *const index_data_rate_type)).wrapping_offset((i) as isize))).beacon_rate_index) as i32)) == (maxidx)) {
                maxrate = (((*((((&raw const ((*((((&raw const (supported_data_rate))) as *const index_data_rate_type)).wrapping_offset((i) as isize))).supported_rate)) as *const u16)).wrapping_offset((rssidx) as isize))) as u32);
            }
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"maxrate %d\0".as_ptr()) as *const u8), maxrate);
    return maxrate;
}

// source line 6044
unsafe extern "C" fn hdd_get_max_rate_ht(mut stainfo: *mut hdd_station_info, mut stats: *mut hdd_fw_txrx_stats, mut rate_flags: u32, mut nss: u8, mut maxrate: *mut u32, mut max_mcs_idx: *mut u8, mut report_max: bool) {
    let mut supported_mcs_rate: *mut index_data_rate_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut index_data_rate_type);
    let mut tmprate: u32 = 0 as u32;
    let mut flag: u8 = (0 as u8);
    let mut mcsidx: u8 = 0 as u8;
    let mut rssi: i8 = (*(stats)).rssi;
    let mut mode: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((rate_flags) & ((((4 as i32)) as u32)))) != 0 {
        mode = (1 as i32);
    } else {
        mode = (0 as i32);
    }
    if (((rate_flags) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = flag; let __nv = (__old | ((((1 as i32)) as u8))); flag = __nv; __nv };
    }
    if (((rate_flags) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = flag; let __nv = (__old | ((((2 as i32)) as u8))); flag = __nv; __nv };
    }
    supported_mcs_rate = (((if ((((nss) as i32)) == ((1 as i32))) { (((&raw const (supported_mcs_rate_nss1))) as *mut [index_data_rate_type; 8]) } else { (((&raw const (supported_mcs_rate_nss2))) as *mut [index_data_rate_type; 8]) })) as *mut index_data_rate_type);
    if (((((*(stainfo)).max_mcs_idx) as i32)) == ((255 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid max_mcs_idx\0".as_ptr()) as *const u8), ((b"hdd_get_max_rate_ht\0".as_ptr()) as *const u8));
        mcsidx = ((*(stats)).tx_rate).mcs;
    } else {
        mcsidx = (*(stainfo)).max_mcs_idx;
    }
    if (!(report_max)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < ((7 as i32)))) && (((i) < (((mcsidx) as i32)))))) { break '__kf_loop_1; }
                if ((((rssi) as i32)) <= ((*((((((((&raw mut (rssi_mcs_tbl))) as *mut [i32; 14])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset((i) as isize)))) {
                    mcsidx = ((i) as u8);
                    break '__kf_loop_1;
                }
            }
        }
        if ((((((mcsidx) as i32)) < (((((*(stats)).tx_rate).mcs) as i32)))) && (((((((*(stats)).tx_rate).mcs) as i32)) <= ((7 as i32))))) {
            mcsidx = ((*(stats)).tx_rate).mcs;
        }
    }
    if ((((mcsidx) as i32)) > ((7 as i32))) {
        mcsidx = (((7 as i32)) as u8);
    }
    tmprate = (((*((((&raw mut ((*(supported_mcs_rate).wrapping_offset((mcsidx) as isize))).supported_rate)) as *mut u16)).wrapping_offset((flag) as isize))) as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"tmprate %d mcsidx %d\0".as_ptr()) as *const u8), tmprate, ((mcsidx) as i32));
    (*(maxrate)) = tmprate;
    (*(max_mcs_idx)) = mcsidx;
}

// source line 6117
unsafe extern "C" fn hdd_get_max_rate_vht(mut stainfo: *mut hdd_station_info, mut stats: *mut hdd_fw_txrx_stats, mut rate_flags: u32, mut nss: u8, mut maxrate: *mut u32, mut max_mcs_idx: *mut u8, mut report_max: bool) {
    let mut supported_vht_mcs_rate: *mut index_vht_data_rate_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut index_vht_data_rate_type);
    let mut tmprate: u32 = (0 as u32);
    let mut vht_max_mcs: u32 = 0 as u32;
    let mut flag: u8 = (0 as u8);
    let mut mcsidx: u8 = (((255 as i32)) as u8);
    let mut rssi: i8 = (*(stats)).rssi;
    let mut mode: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    supported_vht_mcs_rate = (((if ((((nss) as i32)) == ((1 as i32))) { (((&raw const (supported_vht_mcs_rate_nss1))) as *mut [index_vht_data_rate_type; 12]) } else { (((&raw const (supported_vht_mcs_rate_nss2))) as *mut [index_vht_data_rate_type; 12]) })) as *mut index_vht_data_rate_type);
    if (((rate_flags) & ((((128 as i32)) as u32)))) != 0 {
        mode = (2 as i32);
    } else {
        if (((rate_flags) & ((((64 as i32)) as u32)))) != 0 {
            mode = (1 as i32);
        } else {
            mode = (0 as i32);
        }
    }
    if (((rate_flags) & ((((224 as i32)) as u32)))) != 0 {
        vht_max_mcs = (((((((*(stainfo)).tx_mcs_map) as i32)) & ((3 as i32)))) as u32);
        if (((rate_flags) & ((((8 as i32)) as u32)))) != 0 {
            { let __old = flag; let __nv = (__old | ((((1 as i32)) as u8))); flag = __nv; __nv };
        }
        if ((vht_max_mcs) == ((0 as u32))) {
            mcsidx = (((7 as i32)) as u8);
        } else {
            if ((vht_max_mcs) == ((((1 as i32)) as u32))) {
                mcsidx = (((8 as i32)) as u8);
            } else {
                if ((vht_max_mcs) == ((((2 as i32)) as u32))) {
                    if (((((rate_flags) & ((((32 as i32)) as u32)))) != 0) && (((((((nss) as i32)) != ((3 as i32)))) && (((((nss) as i32)) != ((6 as i32))))))) {
                        mcsidx = (((8 as i32)) as u8);
                    } else {
                        mcsidx = (((9 as i32)) as u8);
                    }
                } else {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vht_max_mcs\0".as_ptr()) as *const u8), ((b"hdd_get_max_rate_vht\0".as_ptr()) as *const u8));
                    mcsidx = ((*(stats)).tx_rate).mcs;
                }
            }
        }
        if (!(report_max)) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) <= (((mcsidx) as i32)))) && (((i) < ((14 as i32)))))) { break '__kf_loop_1; }
                    if ((((rssi) as i32)) <= ((*((((((((&raw mut (rssi_mcs_tbl))) as *mut [i32; 14])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset((i) as isize)))) {
                        mcsidx = ((i) as u8);
                        break '__kf_loop_1;
                    }
                }
            }
            if ((((mcsidx) as i32)) < (((((*(stats)).tx_rate).mcs) as i32))) {
                mcsidx = ((*(stats)).tx_rate).mcs;
            }
        }
        if (((rate_flags) & ((((128 as i32)) as u32)))) != 0 {
            tmprate = (((*((((&raw mut ((*(supported_vht_mcs_rate).wrapping_offset((mcsidx) as isize))).supported_VHT80_rate)) as *mut u16)).wrapping_offset((flag) as isize))) as u32);
        } else {
            if (((rate_flags) & ((((64 as i32)) as u32)))) != 0 {
                tmprate = (((*((((&raw mut ((*(supported_vht_mcs_rate).wrapping_offset((mcsidx) as isize))).supported_VHT40_rate)) as *mut u16)).wrapping_offset((flag) as isize))) as u32);
            } else {
                if (((rate_flags) & ((((32 as i32)) as u32)))) != 0 {
                    tmprate = (((*((((&raw mut ((*(supported_vht_mcs_rate).wrapping_offset((mcsidx) as isize))).supported_VHT20_rate)) as *mut u16)).wrapping_offset((flag) as isize))) as u32);
                }
            }
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"tmprate %d mcsidx %d\0".as_ptr()) as *const u8), tmprate, ((mcsidx) as i32));
    (*(maxrate)) = tmprate;
    (*(max_mcs_idx)) = mcsidx;
}

// source line 6204
unsafe extern "C" fn hdd_fill_eht_bw_mcs(mut rate_info: *mut rate_info, mut rate_flags: u32, mut mcsidx: u8, mut nss: u8, mut rate_info_flag: u8) -> bool {
    if ((((rate_info_flag) as i32)) == ((128 as i32))) {
        (*(rate_info)).nss = nss;
        (*(rate_info)).mcs = mcsidx;
        { let __lp = ((&raw mut (*(rate_info)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u16))); *__lp = __nv; __nv };
        if (((rate_flags) & ((((131072 as i32)) as u32)))) != 0 {
            (*(rate_info)).bw = (((7 as i32)) as u8);
        } else {
            if (((rate_flags) & ((((65536 as i32)) as u32)))) != 0 {
                (*(rate_info)).bw = (((5 as i32)) as u8);
            } else {
                if (((rate_flags) & ((((32768 as i32)) as u32)))) != 0 {
                    (*(rate_info)).bw = (((4 as i32)) as u8);
                } else {
                    if (((rate_flags) & ((((16384 as i32)) as u32)))) != 0 {
                        (*(rate_info)).bw = (((3 as i32)) as u8);
                    } else {
                        if (((rate_flags) & ((((8192 as i32)) as u32)))) != 0 {
                            (*(rate_info)).bw = (0 as u8);
                        }
                    }
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 6252
unsafe extern "C" fn hdd_fill_bw_mcs(mut rate_info: *mut rate_info, mut rate_flags: u32, mut mcsidx: u8, mut nss: u8, mut rate_info_flag: u8) {
    if hdd_fill_eht_bw_mcs(rate_info, rate_flags, mcsidx, nss, rate_info_flag) {
        return;
    }
    if ((((rate_info_flag) as i32)) == ((16 as i32))) {
        (*(rate_info)).nss = nss;
        (*(rate_info)).mcs = mcsidx;
        { let __lp = ((&raw mut (*(rate_info)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u16))); *__lp = __nv; __nv };
        if (((rate_flags) & ((((2048 as i32)) as u32)))) != 0 {
            (*(rate_info)).bw = (((5 as i32)) as u8);
        } else {
            if (((rate_flags) & ((((1024 as i32)) as u32)))) != 0 {
                (*(rate_info)).bw = (((4 as i32)) as u8);
            } else {
                if (((rate_flags) & ((((512 as i32)) as u32)))) != 0 {
                    (*(rate_info)).bw = (((3 as i32)) as u8);
                } else {
                    if (((rate_flags) & ((((256 as i32)) as u32)))) != 0 {
                        (*(rate_info)).bw = (0 as u8);
                    }
                }
            }
        }
    } else {
        if ((((rate_info_flag) as i32)) == ((2 as i32))) {
            (*(rate_info)).nss = nss;
            (*(rate_info)).mcs = mcsidx;
            { let __lp = ((&raw mut (*(rate_info)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u16))); *__lp = __nv; __nv };
            if (((rate_flags) & ((((4096 as i32)) as u32)))) != 0 {
                (*(rate_info)).bw = (((5 as i32)) as u8);
            } else {
                if (((rate_flags) & ((((128 as i32)) as u32)))) != 0 {
                    (*(rate_info)).bw = (((4 as i32)) as u8);
                } else {
                    if (((rate_flags) & ((((64 as i32)) as u32)))) != 0 {
                        (*(rate_info)).bw = (((3 as i32)) as u8);
                    } else {
                        if (((rate_flags) & ((((32 as i32)) as u32)))) != 0 {
                            (*(rate_info)).bw = (0 as u8);
                        }
                    }
                }
            }
        } else {
            (*(rate_info)).mcs = ((((((((nss) as i32)).wrapping_sub((1 as i32)))) << (((3 as i32)) as u32))) as u8);
            { let __lp = ((&raw mut (*(rate_info)).mcs)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((mcsidx) as i32)) as u8))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(rate_info)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
            if (((rate_flags) & ((((4 as i32)) as u32)))) != 0 {
                (*(rate_info)).bw = (((3 as i32)) as u8);
            }
        }
    }
}

// source line 6334
unsafe extern "C" fn hdd_fill_sinfo_eht_rate_info(mut rate_info: *mut rate_info, mut rate_flags: u32, mut mcsidx: u8, mut nss: u8) {
    if (((rate_flags) & ((((253952 as i32)) as u32)))) != 0 {
        hdd_fill_bw_mcs(rate_info, rate_flags, mcsidx, nss, (((128 as i32)) as u8));
    }
}

// source line 6355
unsafe extern "C" fn hdd_is_eht_flag_set(mut rate_info: *mut rate_info) -> bool {
    return ((((((*(rate_info)).flags) as i32)) & ((128 as i32)))) != 0;
}

// source line 6387
unsafe extern "C" fn hdd_fill_sinfo_rate_info(mut sinfo: *mut station_info, mut rate_flags: u32, mut mcsidx: u8, mut nss: u8, mut rate: u32, mut is_tx: bool, mut gi: u32) {
    let mut rate_info: *mut rate_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rate_info);
    if is_tx {
        rate_info = (((&raw mut (*(sinfo)).txrate)) as *mut rate_info);
    } else {
        rate_info = (((&raw mut (*(sinfo)).rxrate)) as *mut rate_info);
    }
    if (((rate_flags) & ((((1 as i32)) as u32)))) != 0 {
        (*(rate_info)).legacy = ((rate) as u16);
    } else {
        hdd_fill_sinfo_eht_rate_info(rate_info, rate_flags, mcsidx, nss);
        if (((rate_flags) & ((((3840 as i32)) as u32)))) != 0 {
            hdd_fill_bw_mcs(rate_info, rate_flags, mcsidx, nss, (((16 as i32)) as u8));
            (*(rate_info)).he_gi = hdd_map_he_gi_to_os(gi);
        }
        if (((rate_flags) & ((((4320 as i32)) as u32)))) != 0 {
            hdd_fill_bw_mcs(rate_info, rate_flags, mcsidx, nss, (((2 as i32)) as u8));
        }
        if (((rate_flags) & ((((6 as i32)) as u32)))) != 0 {
            hdd_fill_bw_mcs(rate_info, rate_flags, mcsidx, nss, (((1 as i32)) as u8));
        }
        if (((rate_flags) & ((((8 as i32)) as u32)))) != 0 {
            if (((((!(((((((*(rate_info)).flags) as i32)) & ((2 as i32)))) != 0))) && ((!(((((((*(rate_info)).flags) as i32)) & ((16 as i32)))) != 0))))) && ((!(hdd_is_eht_flag_set(rate_info))))) {
                { let __lp = ((&raw mut (*(rate_info)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
            }
            { let __lp = ((&raw mut (*(rate_info)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u16))); *__lp = __nv; __nv };
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"flag %x mcs %d legacy %d nss %d\0".as_ptr()) as *const u8), (((*(rate_info)).flags) as i32), (((*(rate_info)).mcs) as i32), (((*(rate_info)).legacy) as i32), (((*(rate_info)).nss) as i32));
    if is_tx {
        { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((256 as u64))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((16384 as u64))); *__lp = __nv; __nv };
    }
}

// source line 6461
unsafe extern "C" fn hdd_fill_sta_flags(mut sinfo: *mut station_info, mut stainfo: *mut hdd_station_info) {
    core::ptr::write_unaligned(((&raw mut ((*(sinfo)).sta_flags).mask)) as *mut u32, (((3 as i32)) as u32));
    if (*(stainfo)).is_qos_enabled {
        { let __up = ((&raw mut ((*(sinfo)).sta_flags).set)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((3 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    } else {
        { let __up = ((&raw mut ((*(sinfo)).sta_flags).set)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old & ((((!((3 as i32)))) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((131072 as u64))); *__lp = __nv; __nv };
}

// source line 6483
unsafe extern "C" fn hdd_fill_per_chain_avg_signal(mut sinfo: *mut station_info, mut stainfo: *mut hdd_station_info) {
    let mut rssi_stats_valid: bool = ((0 as i32)) != 0;
    let mut i: u8 = 0 as u8;
    (*(sinfo)).signal_avg = ((((128 as i32)).wrapping_neg()) as i8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize)) = (((*((((&raw mut (*(stainfo)).peer_rssi_per_chain)) as *mut i32)).wrapping_offset((i) as isize))) as i8);
            { let __lp = ((&raw mut (*(sinfo)).chains)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((i) as i32)) as u32))) as u8))); *__lp = __nv; __nv };
            if (((((((*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize))) as i32)) > ((((*(sinfo)).signal_avg) as i32)))) && ((((((*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize))) as i32)) != ((0 as i32))))) {
                (*(sinfo)).signal_avg = (*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize));
            }
            if ((*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize))) != 0 {
                rssi_stats_valid = ((1 as i32)) != 0;
            }
        }
    }
    if rssi_stats_valid {
        { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((67108864 as u64))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((8192 as u64))); *__lp = __nv; __nv };
    }
}

// source line 6518
unsafe extern "C" fn hdd_fill_rate_info(mut psoc: *mut wlan_objmgr_psoc, mut sinfo: *mut station_info, mut stainfo: *mut hdd_station_info, mut stats: *mut hdd_fw_txrx_stats) {
    let mut rate_flags: u32 = 0 as u32;
    let mut mcsidx: u8 = (((255 as i32)) as u8);
    let mut tx_rate: u32 = 0 as u32;
    let mut rx_rate: u32 = 0 as u32;
    let mut maxrate: u32 = 0 as u32;
    let mut tmprate: u32 = 0 as u32;
    let mut rssidx: i32 = 0 as i32;
    let mut nss: i32 = (1 as i32);
    let mut link_speed_rssi_high: i32 = (0 as i32);
    let mut link_speed_rssi_mid: i32 = (0 as i32);
    let mut link_speed_rssi_low: i32 = (0 as i32);
    let mut link_speed_rssi_report: u32 = (0 as u32);
    ucfg_mlme_stats_get_cfg_values(psoc, (((&raw mut (link_speed_rssi_high))) as *mut i32), (((&raw mut (link_speed_rssi_mid))) as *mut i32), (((&raw mut (link_speed_rssi_low))) as *mut i32), (((&raw mut (link_speed_rssi_report))) as *mut u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"reportMaxLinkSpeed %d\0".as_ptr()) as *const u8), link_speed_rssi_report);
    tx_rate = { let __a: u32 = ((*(stats)).tx_rate).rate; let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    rate_flags = (*(stainfo)).rate_flags;
    if (!((((rate_flags) & ((((1 as i32)) as u32)))) != 0)) {
        nss = (((*(stainfo)).nss) as i32);
        if ucfg_mlme_stats_is_link_speed_report_actual(psoc) {
            if (((*(stats)).tx_rate).rate_flags) != 0 {
                rate_flags = ((*(stats)).tx_rate).rate_flags;
            }
            nss = ((((*(stats)).tx_rate).nss) as i32);
        }
        if ((((((*(stats)).tx_rate).mcs) as i32)) == ((255 as i32))) {
            rate_flags = (((1 as i32)) as u32);
        }
    }
    if (!(ucfg_mlme_stats_is_link_speed_report_actual(psoc))) {
        if ucfg_mlme_stats_is_link_speed_report_max(psoc) {
            rssidx = (0 as i32);
        } else {
            if ucfg_mlme_stats_is_link_speed_report_max_scaled(psoc) {
                if (((((*(stats)).rssi) as i32)) >= (link_speed_rssi_high)) {
                    rssidx = (0 as i32);
                } else {
                    if (((((*(stats)).rssi) as i32)) >= (link_speed_rssi_mid)) {
                        rssidx = (1 as i32);
                    } else {
                        if (((((*(stats)).rssi) as i32)) >= (link_speed_rssi_low)) {
                            rssidx = (2 as i32);
                        } else {
                            rssidx = (3 as i32);
                        }
                    }
                }
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid value for reportMaxLinkSpeed: %u\0".as_ptr()) as *const u8), ((b"hdd_fill_rate_info\0".as_ptr()) as *const u8), link_speed_rssi_report);
                rssidx = (0 as i32);
            }
        }
        maxrate = hdd_get_max_rate_legacy(stainfo, ((rssidx) as u8));
        if ((((rssidx) != ((3 as i32)))) && ((!((((rate_flags) & ((((1 as i32)) as u32)))) != 0)))) {
            hdd_get_max_rate_vht(stainfo, stats, rate_flags, ((nss) as u8), (((&raw mut (tmprate))) as *mut u32), (((&raw mut (mcsidx))) as *mut u8), ((rssidx) == ((0 as i32))));
            if ((((maxrate) < (tmprate))) && (((((mcsidx) as i32)) != ((255 as i32))))) {
                maxrate = tmprate;
            }
            if ((((mcsidx) as i32)) == ((255 as i32))) {
                hdd_get_max_rate_ht(stainfo, stats, rate_flags, ((nss) as u8), (((&raw mut (tmprate))) as *mut u32), (((&raw mut (mcsidx))) as *mut u8), ((rssidx) == ((0 as i32))));
            }
            if ((((maxrate) < (tmprate))) && (((((mcsidx) as i32)) != ((255 as i32))))) {
                maxrate = tmprate;
            }
        } else {
            if (!((((rate_flags) & ((((1 as i32)) as u32)))) != 0)) {
                maxrate = tx_rate;
                mcsidx = ((*(stats)).tx_rate).mcs;
            }
        }
        if ((((maxrate) < (tx_rate))) || (((maxrate) == ((0 as u32))))) {
            maxrate = tx_rate;
            if (!((((rate_flags) & ((((1 as i32)) as u32)))) != 0)) {
                mcsidx = ((*(stats)).tx_rate).mcs;
                if (((((((rate_flags) & ((((32 as i32)) as u32)))) != 0) && (((((mcsidx) as i32)) > ((8 as i32)))))) && (((((nss) != ((3 as i32)))) && (((nss) != ((6 as i32))))))) {
                    mcsidx = (((8 as i32)) as u8);
                }
            }
        }
    } else {
        maxrate = tx_rate;
        if (!((((rate_flags) & ((((1 as i32)) as u32)))) != 0)) {
            mcsidx = ((*(stats)).tx_rate).mcs;
        }
    }
    hdd_fill_sinfo_rate_info(sinfo, rate_flags, mcsidx, ((nss) as u8), maxrate, ((1 as i32)) != 0, ((*(stats)).tx_rate).gi);
    rx_rate = { let __a: u32 = ((*(stats)).rx_rate).rate; let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    rate_flags = (*(stainfo)).rate_flags;
    if (!((((rate_flags) & ((((1 as i32)) as u32)))) != 0)) {
        nss = (((*(stainfo)).nss) as i32);
        if ucfg_mlme_stats_is_link_speed_report_actual(psoc) {
            if (((*(stats)).rx_rate).rate_flags) != 0 {
                rate_flags = ((*(stats)).rx_rate).rate_flags;
            }
            nss = ((((*(stats)).rx_rate).nss) as i32);
        }
        if ((((((*(stats)).rx_rate).mcs) as i32)) == ((255 as i32))) {
            rate_flags = (((1 as i32)) as u32);
        }
    }
    if (((!(ucfg_mlme_stats_is_link_speed_report_actual(psoc)))) && (((rssidx) != ((3 as i32))))) {
        if ((((maxrate) < (rx_rate))) || (((maxrate) == ((0 as u32))))) {
            maxrate = rx_rate;
            if (!((((rate_flags) & ((((1 as i32)) as u32)))) != 0)) {
                mcsidx = ((*(stats)).rx_rate).mcs;
                if (((((((rate_flags) & ((((32 as i32)) as u32)))) != 0) && (((((mcsidx) as i32)) > ((8 as i32)))))) && (((((nss) != ((3 as i32)))) && (((nss) != ((6 as i32))))))) {
                    mcsidx = (((8 as i32)) as u8);
                }
            }
        }
    } else {
        maxrate = rx_rate;
        if (!((((rate_flags) & ((((1 as i32)) as u32)))) != 0)) {
            mcsidx = ((*(stats)).rx_rate).mcs;
        }
    }
    hdd_fill_sinfo_rate_info(sinfo, rate_flags, mcsidx, ((nss) as u8), maxrate, ((0 as i32)) != 0, ((*(stats)).rx_rate).gi);
    (*(sinfo)).expected_throughput = (*(stainfo)).max_phy_rate;
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((134217728 as u64))); *__lp = __nv; __nv };
}

// source line 6721
unsafe extern "C" fn wlan_hdd_fill_station_info(mut psoc: *mut wlan_objmgr_psoc, mut link: *mut wlan_hdd_link_info, mut sinfo: *mut station_info, mut stainfo: *mut hdd_station_info, mut stats: *mut hdd_fw_txrx_stats) {
    let mut curr_time: u64 = 0 as u64;
    let mut dur: u64 = 0 as u64;
    let mut peer_stats: *mut cdp_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
    let mut status: u32 = 0 as u32;
    if (!(!(link).is_null())) {
        return;
    }
    peer_stats = ((__qdf_mem_malloc((4032u64), ((b"wlan_hdd_fill_station_info\0".as_ptr()) as *const u8), (((6734 as i32)) as u32))) as *mut cdp_peer_stats);
    if (!(!(peer_stats).is_null())) {
        return;
    }
    status = cdp_host_get_peer_stats(((__cds_get_context((((71 as i32)) as u32), ((b"wlan_hdd_fill_station_info\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (*(link)).vdev_id, (((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut u8), peer_stats);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cdp_host_get_peer_stats failed. error: %u\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_station_info\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
        return;
    }
    (*(stainfo)).last_tx_rx_ts = (if ((((*(peer_stats)).tx).last_tx_ts) > (((*(peer_stats)).rx).last_rx_ts)) { ((*(peer_stats)).tx).last_tx_ts } else { ((*(peer_stats)).rx).last_rx_ts });
    __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
    curr_time = qdf_system_ticks();
    dur = ((curr_time).wrapping_sub((*(stainfo)).assoc_ts));
    (*(sinfo)).connected_time = { let __a: u32 = qdf_system_ticks_to_msecs(dur); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((65536 as u64))); *__lp = __nv; __nv };
    dur = ((curr_time).wrapping_sub((*(stainfo)).last_tx_rx_ts));
    (*(sinfo)).inactive_time = qdf_system_ticks_to_msecs(dur);
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((2 as u64))); *__lp = __nv; __nv };
    (*(sinfo)).signal = (*(stats)).rssi;
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((128 as u64))); *__lp = __nv; __nv };
    (*(sinfo)).tx_bytes = (*(stats)).tx_bytes;
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((16777224 as u64))); *__lp = __nv; __nv };
    (*(sinfo)).tx_packets = (*(stats)).tx_packets;
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((1024 as u64))); *__lp = __nv; __nv };
    (*(sinfo)).rx_bytes = (*(stats)).rx_bytes;
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((8388612 as u64))); *__lp = __nv; __nv };
    (*(sinfo)).rx_packets = (*(stats)).rx_packets;
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((512 as u64))); *__lp = __nv; __nv };
    (*(sinfo)).tx_failed = (*(stats)).tx_failed;
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((4096 as u64))); *__lp = __nv; __nv };
    (*(sinfo)).tx_retries = (*(stats)).tx_retries;
    hdd_fill_sta_flags(sinfo, stainfo);
    hdd_fill_per_chain_avg_signal(sinfo, stainfo);
    hdd_fill_rate_info(psoc, sinfo, stainfo, stats);
    (*(sinfo)).assoc_req_ies = ((((*(stainfo)).assoc_req_ies).ptr) as *const u8);
    (*(sinfo)).assoc_req_ies_len = ((((*(stainfo)).assoc_req_ies).len) as u64);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"dump stainfo\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"con_time %d inact_time %d tx_pkts %d rx_pkts %d\0".as_ptr()) as *const u8), (*(sinfo)).connected_time, (*(sinfo)).inactive_time, (*(sinfo)).tx_packets, (*(sinfo)).rx_packets);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"failed %d retries %d tx_bytes %lld rx_bytes %lld\0".as_ptr()) as *const u8), (*(sinfo)).tx_failed, (*(sinfo)).tx_retries, (*(sinfo)).tx_bytes, (*(sinfo)).rx_bytes);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"rssi %d tx mcs %d legacy %d nss %d flags %x\0".as_ptr()) as *const u8), (((*(sinfo)).signal) as i32), ((((*(sinfo)).txrate).mcs) as i32), ((((*(sinfo)).txrate).legacy) as i32), ((((*(sinfo)).txrate).nss) as i32), ((((*(sinfo)).txrate).flags) as i32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"rx mcs %d legacy %d nss %d flags %x\0".as_ptr()) as *const u8), ((((*(sinfo)).rxrate).mcs) as i32), ((((*(sinfo)).rxrate).legacy) as i32), ((((*(sinfo)).rxrate).nss) as i32), ((((*(sinfo)).rxrate).flags) as i32));
}

// source line 6817
unsafe extern "C" fn hdd_get_rate_flags_ht(mut rate: u32, mut nss: u8, mut mcs: u8) -> u32 {
    let mut mcs_rate: *mut index_data_rate_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut index_data_rate_type);
    let mut flags: u32 = (0 as u32);
    mcs_rate = (((if ((((nss) as i32)) == ((1 as i32))) { (((&raw const (supported_mcs_rate_nss1))) as *mut [index_data_rate_type; 8]) } else { (((&raw const (supported_mcs_rate_nss2))) as *mut [index_data_rate_type; 8]) })) as *mut index_data_rate_type);
    if ((rate) == ((((*((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_rate)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as u32))) {
        { let __old = flags; let __nv = (__old | ((((2 as i32)) as u32))); flags = __nv; __nv };
    } else {
        if ((rate) == ((((*((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_rate)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as u32))) {
            { let __old = flags; let __nv = (__old | ((((4 as i32)) as u32))); flags = __nv; __nv };
        } else {
            if ((rate) == ((((*((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_rate)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as u32))) {
                { let __old = flags; let __nv = (__old | ((((2 as i32)) as u32))); flags = __nv; __nv };
                { let __old = flags; let __nv = (__old | ((((8 as i32)) as u32))); flags = __nv; __nv };
            } else {
                if ((rate) == ((((*((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_rate)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as u32))) {
                    { let __old = flags; let __nv = (__old | ((((4 as i32)) as u32))); flags = __nv; __nv };
                    { let __old = flags; let __nv = (__old | ((((8 as i32)) as u32))); flags = __nv; __nv };
                } else {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid params rate %d nss %d mcs %d\0".as_ptr()) as *const u8), ((b"hdd_get_rate_flags_ht\0".as_ptr()) as *const u8), rate, ((nss) as i32), ((mcs) as i32));
                }
            }
        }
    }
    return flags;
}

// source line 6856
unsafe extern "C" fn hdd_get_rate_flags_vht(mut rate: u32, mut nss: u8, mut mcs: u8) -> u32 {
    let mut mcs_rate: *mut index_vht_data_rate_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut index_vht_data_rate_type);
    let mut flags: u32 = (0 as u32);
    if ((((mcs) as u64)) >= ((12 as u64))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mcs index %d\0".as_ptr()) as *const u8), ((b"hdd_get_rate_flags_vht\0".as_ptr()) as *const u8), ((mcs) as i32));
        return flags;
    }
    mcs_rate = (((if ((((nss) as i32)) == ((1 as i32))) { (((&raw const (supported_vht_mcs_rate_nss1))) as *mut [index_vht_data_rate_type; 12]) } else { (((&raw const (supported_vht_mcs_rate_nss2))) as *mut [index_vht_data_rate_type; 12]) })) as *mut index_vht_data_rate_type);
    if ((rate) == ((((*((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_VHT80_rate)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as u32))) {
        { let __old = flags; let __nv = (__old | ((((128 as i32)) as u32))); flags = __nv; __nv };
    } else {
        if ((rate) == ((((*((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_VHT80_rate)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as u32))) {
            { let __old = flags; let __nv = (__old | ((((128 as i32)) as u32))); flags = __nv; __nv };
            { let __old = flags; let __nv = (__old | ((((8 as i32)) as u32))); flags = __nv; __nv };
        } else {
            if ((rate) == ((((*((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_VHT40_rate)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as u32))) {
                { let __old = flags; let __nv = (__old | ((((64 as i32)) as u32))); flags = __nv; __nv };
            } else {
                if ((rate) == ((((*((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_VHT40_rate)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as u32))) {
                    { let __old = flags; let __nv = (__old | ((((64 as i32)) as u32))); flags = __nv; __nv };
                    { let __old = flags; let __nv = (__old | ((((8 as i32)) as u32))); flags = __nv; __nv };
                } else {
                    if ((rate) == ((((*((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_VHT20_rate)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as u32))) {
                        { let __old = flags; let __nv = (__old | ((((32 as i32)) as u32))); flags = __nv; __nv };
                    } else {
                        if ((rate) == ((((*((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_VHT20_rate)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as u32))) {
                            { let __old = flags; let __nv = (__old | ((((32 as i32)) as u32))); flags = __nv; __nv };
                            { let __old = flags; let __nv = (__old | ((((8 as i32)) as u32))); flags = __nv; __nv };
                        } else {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid params rate %d nss %d mcs %d\0".as_ptr()) as *const u8), ((b"hdd_get_rate_flags_vht\0".as_ptr()) as *const u8), rate, ((nss) as i32), ((mcs) as i32));
                        }
                    }
                }
            }
        }
    }
    return flags;
}

// source line 6908
unsafe extern "C" fn hdd_get_rate_flags_he(mut rate: u32, mut nss: u8, mut mcs: u8, mut guard_interval: *mut u32, mut dcm_enabled: *mut u8) -> u32 {
    let mut mcs_rate: *mut index_he_data_rate_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut index_he_data_rate_type);
    let mut flags: u32 = 0 as u32;
    let mut dcm_index_max: u8 = 0 as u8;
    let mut dcm: u8 = 0 as u8;
    let mut gi: u8 = 0 as u8;
    let mut gi_index_max: u8 = 0 as u8;
    let mut he_rate: u32 = 0 as u32;
    '__lbl_rate_found: {
        flags = (0 as u32);
        dcm_index_max = (((1 as i32)) as u8);
        dcm = (0 as u8);
        gi_index_max = (((3 as i32)) as u8);
        if ((((mcs) as u64)) >= ((14 as u64))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mcs index %d\0".as_ptr()) as *const u8), ((b"hdd_get_rate_flags_he\0".as_ptr()) as *const u8), ((mcs) as i32));
            return flags;
        }
        mcs_rate = (((if ((((nss) as i32)) == ((1 as i32))) { (((&raw const (supported_he_mcs_rate_nss1))) as *mut [index_he_data_rate_type; 14]) } else { (((&raw const (supported_he_mcs_rate_nss2))) as *mut [index_he_data_rate_type; 14]) })) as *mut index_he_data_rate_type);
        if ((((((((((mcs) as i32)) == ((0 as i32)))) || (((((mcs) as i32)) == ((1 as i32)))))) || (((((mcs) as i32)) == ((3 as i32)))))) || (((((mcs) as i32)) == ((4 as i32))))) {
            dcm_index_max = (((2 as i32)) as u8);
        }
        {
            dcm = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = dcm; let __nv = (__old).wrapping_add(1); dcm = __nv; __old }; }
                if !(((((dcm) as i32)) < (((dcm_index_max) as i32)))) { break '__kf_loop_1; }
                {
                    gi = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = gi; let __nv = (__old).wrapping_add(1); gi = __nv; __old }; }
                        if !(((((gi) as i32)) < (((gi_index_max) as i32)))) { break '__kf_loop_2; }
                        he_rate = (((*((((((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_HE160_rate)) as *mut [u16; 3])).wrapping_offset((dcm) as isize))) as *mut u16)).wrapping_offset((gi) as isize))) as u32);
                        if ((rate) == (he_rate)) {
                            { let __old = flags; let __nv = (__old | ((((2048 as i32)) as u32))); flags = __nv; __nv };
                            (*(guard_interval)) = (((if (((gi) as i32)) != 0 { ((((gi) as i32)).wrapping_add((1 as i32))) } else { ((gi) as i32) })) as u32);
                            break '__lbl_rate_found;
                        }
                    }
                }
                {
                    gi = (0 as u8);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = gi; let __nv = (__old).wrapping_add(1); gi = __nv; __old }; }
                        if !(((((gi) as i32)) < (((gi_index_max) as i32)))) { break '__kf_loop_3; }
                        he_rate = (((*((((((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_HE80_rate)) as *mut [u16; 3])).wrapping_offset((dcm) as isize))) as *mut u16)).wrapping_offset((gi) as isize))) as u32);
                        if ((rate) == (he_rate)) {
                            { let __old = flags; let __nv = (__old | ((((1024 as i32)) as u32))); flags = __nv; __nv };
                            (*(guard_interval)) = (((if (((gi) as i32)) != 0 { ((((gi) as i32)).wrapping_add((1 as i32))) } else { ((gi) as i32) })) as u32);
                            break '__lbl_rate_found;
                        }
                    }
                }
                {
                    gi = (0 as u8);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = gi; let __nv = (__old).wrapping_add(1); gi = __nv; __old }; }
                        if !(((((gi) as i32)) < (((gi_index_max) as i32)))) { break '__kf_loop_4; }
                        he_rate = (((*((((((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_HE40_rate)) as *mut [u16; 3])).wrapping_offset((dcm) as isize))) as *mut u16)).wrapping_offset((gi) as isize))) as u32);
                        if ((rate) == (he_rate)) {
                            { let __old = flags; let __nv = (__old | ((((512 as i32)) as u32))); flags = __nv; __nv };
                            (*(guard_interval)) = (((if (((gi) as i32)) != 0 { ((((gi) as i32)).wrapping_add((1 as i32))) } else { ((gi) as i32) })) as u32);
                            break '__lbl_rate_found;
                        }
                    }
                }
                {
                    gi = (0 as u8);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = gi; let __nv = (__old).wrapping_add(1); gi = __nv; __old }; }
                        if !(((((gi) as i32)) < (((gi_index_max) as i32)))) { break '__kf_loop_5; }
                        he_rate = (((*((((((((&raw mut ((*(mcs_rate).wrapping_offset((mcs) as isize))).supported_HE20_rate)) as *mut [u16; 3])).wrapping_offset((dcm) as isize))) as *mut u16)).wrapping_offset((gi) as isize))) as u32);
                        if ((rate) == (he_rate)) {
                            { let __old = flags; let __nv = (__old | ((((256 as i32)) as u32))); flags = __nv; __nv };
                            (*(guard_interval)) = (((if (((gi) as i32)) != 0 { ((((gi) as i32)).wrapping_add((1 as i32))) } else { ((gi) as i32) })) as u32);
                            break '__lbl_rate_found;
                        }
                    }
                }
            }
        }
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid params rate %d nss %d mcs %d\0".as_ptr()) as *const u8), ((b"hdd_get_rate_flags_he\0".as_ptr()) as *const u8), rate, ((nss) as i32), ((mcs) as i32));
        return flags;
    } // label: rate_found
    if ((((dcm) as i32)) == ((1 as i32))) {
        (*(dcm_enabled)) = (((1 as i32)) as u8);
    }
    return flags;
    0 as u32
}

// source line 6992
unsafe extern "C" fn hdd_get_rate_flags(mut rate: u32, mut mode: u8, mut nss: u8, mut mcs: u8, mut gi: *mut u32, mut dcm: *mut u8) -> u32 {
    let mut flags: u32 = (0 as u32);
    if ((((mode) as i32)) == ((2 as i32))) {
        flags = hdd_get_rate_flags_ht(rate, nss, mcs);
    } else {
        if ((((mode) as i32)) == ((3 as i32))) {
            flags = hdd_get_rate_flags_vht(rate, nss, mcs);
        } else {
            if ((((mode) as i32)) == ((4 as i32))) {
                flags = hdd_get_rate_flags_he(rate, nss, mcs, gi, dcm);
            }
        }
    }
    return flags;
}

// source line 7011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_fill_rate_info(mut txrx_stats: *mut hdd_fw_txrx_stats, mut peer_info: *mut peer_stats_info_ext_event) {
    let mut flags: u32 = 0 as u32;
    let mut rate_code: u32 = 0 as u32;
    ((*(txrx_stats)).tx_rate).rate = (*(peer_info)).tx_rate;
    rate_code = (*(peer_info)).tx_rate_code;
    ((*(txrx_stats)).tx_rate).version = ((((((rate_code) >> (((28 as i32)) as u32))) & ((((1 as i32)) as u32)))) as u8);
    ((*(txrx_stats)).tx_rate).mode = ((((((rate_code) >> (((8 as i32)) as u32))) & ((((7 as i32)) as u32)))) as u8);
    ((*(txrx_stats)).tx_rate).nss = ((((((((rate_code) >> (((5 as i32)) as u32))) & ((((7 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)))) as u8);
    ((*(txrx_stats)).tx_rate).mcs = ((((rate_code) & ((((31 as i32)) as u32)))) as u8);
    ((*(txrx_stats)).tx_rate).bw = ((((((rate_code) >> (((11 as i32)) as u32))) & ((((7 as i32)) as u32)))) as u8);
    ((*(txrx_stats)).tx_rate).gi = ((((rate_code) >> (((14 as i32)) as u32))) & ((((3 as i32)) as u32)));
    flags = hdd_get_rate_flags({ let __a: u32 = ((*(txrx_stats)).tx_rate).rate; let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, ((*(txrx_stats)).tx_rate).mode, ((*(txrx_stats)).tx_rate).nss, ((*(txrx_stats)).tx_rate).mcs, (((&raw mut ((*(txrx_stats)).tx_rate).gi)) as *mut u32), (((&raw mut ((*(txrx_stats)).tx_rate).dcm)) as *mut u8));
    ((*(txrx_stats)).tx_rate).rate_flags = flags;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"tx rate %d bw %d mode %d nss %d mcs %d flags %x ver %d\0".as_ptr()) as *const u8), ((*(txrx_stats)).tx_rate).rate, ((((*(txrx_stats)).tx_rate).bw) as i32), ((((*(txrx_stats)).tx_rate).mode) as i32), ((((*(txrx_stats)).tx_rate).nss) as i32), ((((*(txrx_stats)).tx_rate).mcs) as i32), flags, ((((*(txrx_stats)).tx_rate).version) as i32));
    ((*(txrx_stats)).rx_rate).rate = (*(peer_info)).rx_rate;
    rate_code = (*(peer_info)).rx_rate_code;
    ((*(txrx_stats)).rx_rate).mode = ((((((rate_code) >> (((8 as i32)) as u32))) & ((((7 as i32)) as u32)))) as u8);
    ((*(txrx_stats)).rx_rate).nss = ((((((((rate_code) >> (((5 as i32)) as u32))) & ((((7 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)))) as u8);
    ((*(txrx_stats)).rx_rate).mcs = ((((rate_code) & ((((31 as i32)) as u32)))) as u8);
    flags = hdd_get_rate_flags({ let __a: u32 = ((*(txrx_stats)).rx_rate).rate; let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, ((*(txrx_stats)).rx_rate).mode, ((*(txrx_stats)).rx_rate).nss, ((*(txrx_stats)).rx_rate).mcs, (((&raw mut ((*(txrx_stats)).tx_rate).gi)) as *mut u32), (((&raw mut ((*(txrx_stats)).tx_rate).dcm)) as *mut u8));
    ((*(txrx_stats)).rx_rate).rate_flags = flags;
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: rx: mode %d nss %d mcs %d rate_flags %x flags %x\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_rate_info\0".as_ptr()) as *const u8), ((((*(txrx_stats)).rx_rate).mode) as i32), ((((*(txrx_stats)).rx_rate).nss) as i32), ((((*(txrx_stats)).rx_rate).mcs) as i32), ((*(txrx_stats)).rx_rate).rate_flags, flags);
}

// source line 7084
unsafe extern "C" fn wlan_hdd_get_link_peer_stats_sap(mut adapter: *mut hdd_adapter, mut stainfo: *mut hdd_station_info, mut sinfo: *mut station_info) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut stats: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut txrx_stats: hdd_fw_txrx_stats = core::mem::zeroed::<hdd_fw_txrx_stats>();
    let mut status: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    peer = wlan_objmgr_get_peer_by_mac((*((*(adapter)).hdd_ctx)).psoc, (((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut u8), (((81 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer not found with MAC %pM\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_link_peer_stats_sap\0".as_ptr()) as *const u8), (((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev = wlan_peer_get_vdev(peer);
    if (!(!(vdev).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((81 as i32)) as u32));
        return ((22 as i32)).wrapping_neg();
    }
    stats = wlan_cfg80211_mc_cp_stats_get_peer_stats(vdev, (((((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut u8)) as *const u8), (((&raw mut (status))) as *mut i32));
    if (((status) != 0) || ((!(!(stats).is_null())))) {
        wlan_cfg80211_mc_cp_stats_free_stats_event(stats);
        wlan_objmgr_peer_release_ref(peer, (((81 as i32)) as u32));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to get peer info from fw\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_link_peer_stats_sap\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(stainfo)).peer_rssi_per_chain)) as *mut i32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*((*(stats)).peer_stats_info_ext)).peer_rssi_per_chain)) as *mut i32)).wrapping_offset((i) as isize));
        }
    }
    qdf_mem_zero((((((&raw mut (txrx_stats))) as *mut hdd_fw_txrx_stats)) as *mut core::ffi::c_void), (((88u64)) as u32));
    (txrx_stats).tx_packets = (*((*(stats)).peer_stats_info_ext)).tx_packets;
    (txrx_stats).tx_bytes = (*((*(stats)).peer_stats_info_ext)).tx_bytes;
    (txrx_stats).rx_packets = (*((*(stats)).peer_stats_info_ext)).rx_packets;
    (txrx_stats).rx_bytes = (*((*(stats)).peer_stats_info_ext)).rx_bytes;
    (txrx_stats).tx_retries = (*((*(stats)).peer_stats_info_ext)).tx_retries;
    (txrx_stats).tx_failed = (*((*(stats)).peer_stats_info_ext)).tx_failed;
    (txrx_stats).tx_succeed = (*((*(stats)).peer_stats_info_ext)).tx_succeed;
    (txrx_stats).rssi = (((*((*(stats)).peer_stats_info_ext)).rssi) as i8);
    wlan_hdd_fill_rate_info((((&raw mut (txrx_stats))) as *mut hdd_fw_txrx_stats), (*(stats)).peer_stats_info_ext);
    link = hdd_get_link_info_by_vdev(hdd_ctx, ((wlan_vdev_get_id(vdev)) as u32));
    wlan_hdd_fill_station_info((*(hdd_ctx)).psoc, link, sinfo, stainfo, (((&raw mut (txrx_stats))) as *mut hdd_fw_txrx_stats));
    wlan_cfg80211_mc_cp_stats_free_stats_event(stats);
    wlan_objmgr_peer_release_ref(peer, (((81 as i32)) as u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
}

// source line 7165
unsafe extern "C" fn wlan_hdd_update_mld_peer_sinfo(mut adapter: *mut hdd_adapter, mut hdd_sinfo: *mut wlan_hdd_station_stats_info, mut sinfo: *mut station_info) {
    if (((((*(sinfo)).signal) as i32)) > ((((*(hdd_sinfo)).signal) as i32))) {
        wlan_hdd_update_mlo_rate_info(hdd_sinfo, sinfo);
    }
    { let __lp = ((&raw mut (*(hdd_sinfo)).rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).rx_bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).tx_bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).rx_packets)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).rx_packets); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).tx_packets)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).tx_packets); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).tx_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).tx_retries); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).tx_failed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).tx_failed); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).rx_mpdu_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).rx_mpdu_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).fcs_err_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).fcs_err_count); *__lp = __nv; __nv };
}

// source line 7195
unsafe extern "C" fn wlan_hdd_get_mld_peer_stats(mut adapter: *mut hdd_adapter, mut mac: *mut qdf_mac_addr, mut sinfo: *mut station_info) -> i32 {
    let mut hdd_sinfo: wlan_hdd_station_stats_info = { let mut __init: wlan_hdd_station_stats_info = core::mem::zeroed();
__init.signal = (0 as i8);
__init };
    let mut ap_mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut mlo_peer_list: *mut wlan_mlo_peer_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_list);
    let mut link_peer: *mut wlan_mlo_link_peer_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_link_peer_entry);
    let mut i: i32 = (0 as i32);
    let mut stainfo: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    if (!(!(mac).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ap_mlo_dev_ctx = (*((*((*(adapter)).deflink)).vdev)).mlo_dev_ctx;
    if (!(!(ap_mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no ap mlo dev ctxt\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_mld_peer_stats\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ml_peer = mlo_get_mlpeer(ap_mlo_dev_ctx, ((mac) as *const qdf_mac_addr));
    if (!(!(ml_peer).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not a valid mld peer\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_mld_peer_stats\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (hdd_sinfo).signal = ((((128 as i32)).wrapping_neg()) as i8);
    mlo_peer_list = (((&raw mut (*(ap_mlo_dev_ctx)).mlo_peer_list)) as *mut wlan_mlo_peer_list);
    if (!(!(mlo_peer_list).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ml_peerlist_lock_acquire(mlo_peer_list);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            link_peer = (((((((&raw mut (*(ml_peer)).peer_list)) as *mut wlan_mlo_link_peer_entry)).wrapping_offset((i) as isize))) as *mut wlan_mlo_link_peer_entry);
            if (!(!(link_peer).is_null())) {
                continue '__kf_loop_1;
            }
            stainfo = hdd_get_sta_info_by_mac((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((((&raw mut ((*(link_peer)).link_addr).bytes)) as *mut u8)) as *const u8), (((11 as i32)) as u32), (((1 as i32)) as u32));
            if (!(!(stainfo).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Peer %pM not found\0".as_ptr()) as *const u8), (((&raw mut ((*(link_peer)).link_addr).bytes)) as *mut u8));
                continue '__kf_loop_1;
            }
            wlan_hdd_get_link_peer_stats_sap(adapter, stainfo, sinfo);
            hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((11 as i32)) as u32));
            wlan_hdd_update_mld_peer_sinfo(adapter, (((&raw mut (hdd_sinfo))) as *mut wlan_hdd_station_stats_info), sinfo);
        }
    }
    ml_peerlist_lock_release(mlo_peer_list);
    wlan_hdd_copy_hdd_stats_to_sinfo(sinfo, (((&raw mut (hdd_sinfo))) as *mut wlan_hdd_station_stats_info));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending aggregated mld peer stats\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 7281
unsafe extern "C" fn wlan_hdd_get_station_remote(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut stainfo: *mut hdd_station_info, mut mac: *const u8, mut sinfo: *mut station_info) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut status: i32 = 0 as i32;
    if (((((qdf_is_macaddr_equal((((((&raw mut (*(stainfo)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((((mac) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) && ((!(qdf_is_macaddr_equal((((((&raw mut (*(stainfo)).sta_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((((mac) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Get stats with mld level %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(stainfo)).mld_addr).bytes)) as *mut u8));
        return wlan_hdd_get_mld_peer_stats(adapter, (((&raw mut (*(stainfo)).mld_addr)) as *mut qdf_mac_addr), sinfo);
    }
    status = wlan_hdd_get_link_peer_stats_sap(adapter, stainfo, sinfo);
    return status;
}

// source line 7322
unsafe extern "C" fn wlan_hdd_fill_os_he_rateflags(mut os_rate: *mut rate_info, mut rate_flags: u32, mut dcm: u8, mut guard_interval: u32) {
    if (((rate_flags) & ((((3840 as i32)) as u32)))) != 0 {
        if (((rate_flags) & ((((2048 as i32)) as u32)))) != 0 {
            hdd_set_rate_bw(os_rate, (((5 as i32)) as u32));
        } else {
            if (((rate_flags) & ((((1024 as i32)) as u32)))) != 0 {
                hdd_set_rate_bw(os_rate, (((4 as i32)) as u32));
            } else {
                if (((rate_flags) & ((((512 as i32)) as u32)))) != 0 {
                    hdd_set_rate_bw(os_rate, (((3 as i32)) as u32));
                }
            }
        }
        { let __lp = ((&raw mut (*(os_rate)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u16))); *__lp = __nv; __nv };
        (*(os_rate)).he_gi = hdd_map_he_gi_to_os(guard_interval);
        (*(os_rate)).he_dcm = dcm;
    }
}

// source line 7365
unsafe extern "C" fn wlan_hdd_fill_os_rate_info(mut rate_flags: u32, mut legacy_rate: u16, mut os_rate: *mut rate_info, mut mcs_index: u8, mut nss: u8, mut dcm: u8, mut guard_interval: u32) {
    (*(os_rate)).nss = nss;
    if (((rate_flags) & ((((1 as i32)) as u32)))) != 0 {
        (*(os_rate)).legacy = legacy_rate;
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Reporting legacy rate %d\0".as_ptr()) as *const u8), (((*(os_rate)).legacy) as i32));
        return;
    }
    hdd_set_rate_bw(os_rate, (((2 as i32)) as u32));
    (*(os_rate)).mcs = mcs_index;
    wlan_hdd_fill_os_eht_rateflags(os_rate, rate_flags, dcm, guard_interval);
    wlan_hdd_fill_os_he_rateflags(os_rate, rate_flags, dcm, guard_interval);
    if (((rate_flags) & ((((4320 as i32)) as u32)))) != 0 {
        if (((rate_flags) & ((((4096 as i32)) as u32)))) != 0 {
            hdd_set_rate_bw(os_rate, (((5 as i32)) as u32));
        } else {
            if (((rate_flags) & ((((128 as i32)) as u32)))) != 0 {
                hdd_set_rate_bw(os_rate, (((4 as i32)) as u32));
            } else {
                if (((rate_flags) & ((((64 as i32)) as u32)))) != 0 {
                    hdd_set_rate_bw(os_rate, (((3 as i32)) as u32));
                }
            }
        }
        { let __lp = ((&raw mut (*(os_rate)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u16))); *__lp = __nv; __nv };
    }
    if (((rate_flags) & ((((6 as i32)) as u32)))) != 0 {
        if (((rate_flags) & ((((4 as i32)) as u32)))) != 0 {
            hdd_set_rate_bw(os_rate, (((3 as i32)) as u32));
        }
        { let __lp = ((&raw mut (*(os_rate)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
    }
    if (((rate_flags) & ((((8 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(os_rate)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u16))); *__lp = __nv; __nv };
    }
}

// source line 7409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_max_tx_bitrate(mut link_info: *mut wlan_hdd_link_info) {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut sinfo: station_info = core::mem::zeroed::<station_info>();
    let mut tx_rate_flags: u32 = 0 as u32;
    let mut tx_mcs_index: u8 = 0 as u8;
    let mut tx_nss: u8 = (((1 as i32)) as u8);
    let mut my_tx_rate: u16 = 0 as u16;
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    qdf_mem_zero((((((&raw mut (sinfo))) as *mut station_info)) as *mut core::ffi::c_void), (((376u64)) as u32));
    (sinfo).signal = (*(link_info)).rssi;
    tx_mcs_index = (((((*(link_info)).hdd_stats).class_a_stat).tx_mcs_index) as u8);
    my_tx_rate = (((((*(link_info)).hdd_stats).class_a_stat).tx_rate) as u16);
    tx_rate_flags = (((*(link_info)).hdd_stats).class_a_stat).tx_rx_rate_flags;
    if (!((((tx_rate_flags) & ((((1 as i32)) as u32)))) != 0)) {
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((81 as i32)) as u32), ((b"hdd_get_max_tx_bitrate\0".as_ptr()) as *const u8));
        if !(vdev).is_null() {
            tx_nss = wlan_vdev_mlme_get_nss(vdev);
            __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"hdd_get_max_tx_bitrate\0".as_ptr()) as *const u8));
        } else {
            tx_nss = (((*(link_info)).hdd_stats).class_a_stat).tx_nss;
        }
        hdd_check_and_update_nss(hdd_ctx, (((&raw mut (tx_nss))) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
        if ((((tx_mcs_index) as i32)) == ((255 as i32))) {
            tx_mcs_index = (0 as u8);
        }
    }
    if hdd_report_max_rate(link_info, (*(hdd_ctx)).mac_handle, (((&raw mut (sinfo).txrate)) as *mut rate_info), (sinfo).signal, tx_rate_flags, tx_mcs_index, my_tx_rate, tx_nss) {
        ((*(hdd_sta_ctx)).cache_conn_info).max_tx_bitrate = (sinfo).txrate;
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Reporting max tx rate flags %d mcs %d nss %d bw %d\0".as_ptr()) as *const u8), ((((sinfo).txrate).flags) as i32), ((((sinfo).txrate).mcs) as i32), ((((sinfo).txrate).nss) as i32), ((((sinfo).txrate).bw) as i32));
    }
}

// source line 7458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_report_max_rate(mut link_info: *mut wlan_hdd_link_info, mut mac_handle: *mut opaque_mac_handle, mut rate: *mut rate_info, mut signal: i8, mut rate_flags: u32, mut mcs_index: u8, mut fw_rate: u16, mut nss: u8) -> bool {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut rssidx: u8 = (0 as u8);
    let mut max_rate: u16 = (0 as u16);
    let mut vht_mcs_map: u32 = 0 as u32;
    let mut is_vht20_mcs9: bool = ((0 as i32)) != 0;
    let mut he_mcs_12_13_map: u16 = (0 as u16);
    let mut current_rate: u16 = (0 as u16);
    let mut or_leng: u64 = 0 as u64;
    let mut operational_rates: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    let mut extended_rates: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut er_leng: u64 = 0 as u64;
    let mut mcs_rates: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut mcs_len: u64 = 0 as u64;
    let mut supported_mcs_rate: *mut index_data_rate_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut index_data_rate_type);
    let mut vht_max_mcs: u32 = 0 as u32;
    let mut max_mcs_idx: u8 = (0 as u8);
    let mut max_ht_mcs_idx: u8 = 0 as u8;
    let mut rate_flag: u8 = (((1 as i32)) as u8);
    let mut mode: i32 = (0 as i32);
    let mut max_ht_idx: i32 = 0 as i32;
    let mut stat: u32 = (((16 as i32)) as u32);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut link_speed_rssi_high: i32 = (0 as i32);
    let mut link_speed_rssi_mid: i32 = (0 as i32);
    let mut link_speed_rssi_low: i32 = (0 as i32);
    let mut link_speed_rssi_report: u32 = (0 as u32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_report_max_rate\0".as_ptr()) as *const u8))) as *mut hdd_context);
    if (!(!(hdd_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    ucfg_mlme_stats_get_cfg_values((*(hdd_ctx)).psoc, (((&raw mut (link_speed_rssi_high))) as *mut i32), (((&raw mut (link_speed_rssi_mid))) as *mut i32), (((&raw mut (link_speed_rssi_low))) as *mut i32), (((&raw mut (link_speed_rssi_report))) as *mut u32));
    if ucfg_mlme_stats_is_link_speed_report_max_scaled((*(hdd_ctx)).psoc) {
        if ((((signal) as i32)) >= (link_speed_rssi_high)) {
            rssidx = (0 as u8);
        } else {
            if ((((signal) as i32)) >= (link_speed_rssi_mid)) {
                rssidx = (((1 as i32)) as u8);
            } else {
                if ((((signal) as i32)) >= (link_speed_rssi_low)) {
                    rssidx = (((2 as i32)) as u8);
                } else {
                    rssidx = (((3 as i32)) as u8);
                }
            }
        }
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((81 as i32)) as u32), ((b"hdd_report_max_rate\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get vdev\0".as_ptr()) as *const u8), ((b"hdd_report_max_rate\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    or_leng = ucfg_mlme_get_opr_rate(vdev, (((&raw mut (operational_rates))) as *mut u8), (12u64));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (or_leng))) { break '__kf_loop_1; }
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u64)) < ((14 as u64)))) { break '__kf_loop_2; }
                    if ((((((*((((&raw const (supported_data_rate))) as *const index_data_rate_type)).wrapping_offset((j) as isize))).beacon_rate_index) as i32)) == ((((((*((((&raw mut (operational_rates))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) & ((127 as i32))))) {
                        current_rate = (*((((&raw const ((*((((&raw const (supported_data_rate))) as *const index_data_rate_type)).wrapping_offset((j) as isize))).supported_rate)) as *const u16)).wrapping_offset((rssidx) as isize));
                        break '__kf_loop_2;
                    }
                }
            }
            max_rate = (((if ((((current_rate) as i32)) > (((max_rate) as i32))) { ((current_rate) as i32) } else { ((max_rate) as i32) })) as u16);
        }
    }
    er_leng = ucfg_mlme_get_ext_opr_rate(vdev, (((&raw mut (extended_rates))) as *mut u8), (8u64));
    he_mcs_12_13_map = wlan_vdev_mlme_get_he_mcs_12_13_map(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"hdd_report_max_rate\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (er_leng))) { break '__kf_loop_3; }
            {
                j = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u64)) < ((14 as u64)))) { break '__kf_loop_4; }
                    if ((((((*((((&raw const (supported_data_rate))) as *const index_data_rate_type)).wrapping_offset((j) as isize))).beacon_rate_index) as i32)) == ((((((*((((&raw mut (extended_rates))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) & ((127 as i32))))) {
                        current_rate = (*((((&raw const ((*((((&raw const (supported_data_rate))) as *const index_data_rate_type)).wrapping_offset((j) as isize))).supported_rate)) as *const u16)).wrapping_offset((rssidx) as isize));
                        break '__kf_loop_4;
                    }
                }
            }
            max_rate = (((if ((((current_rate) as i32)) > (((max_rate) as i32))) { ((current_rate) as i32) } else { ((max_rate) as i32) })) as u16);
        }
    }
    if (((((3 as i32)) != (((rssidx) as i32)))) && ((!((((rate_flags) & ((((1 as i32)) as u32)))) != 0)))) {
        rate_flag = (0 as u8);
        if (((rate_flags) & ((((236672 as i32)) as u32)))) != 0 {
            mode = (2 as i32);
        } else {
            if (((rate_flags) & ((((16964 as i32)) as u32)))) != 0 {
                mode = (1 as i32);
            } else {
                mode = (0 as i32);
            }
        }
        if (((rate_flags) & ((((262112 as i32)) as u32)))) != 0 {
            stat = ucfg_mlme_cfg_get_vht_tx_mcs_map((*(hdd_ctx)).psoc, (((&raw mut (vht_mcs_map))) as *mut u32));
            if (((0 as u32)) != (stat)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get tx_mcs_map\0".as_ptr()) as *const u8), ((b"hdd_report_max_rate\0".as_ptr()) as *const u8));
            }
            stat = ucfg_mlme_get_vht20_mcs9((*(hdd_ctx)).psoc, (((&raw mut (is_vht20_mcs9))) as *mut bool));
            if (((0 as u32)) != (stat)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get VHT20 MCS9 enable val\0".as_ptr()) as *const u8), ((b"hdd_report_max_rate\0".as_ptr()) as *const u8));
            }
            vht_max_mcs = ((vht_mcs_map) & ((((3 as i32)) as u32)));
            if (((rate_flags) & ((((8 as i32)) as u32)))) != 0 {
                { let __old = rate_flag; let __nv = (__old | ((((1 as i32)) as u8))); rate_flag = __nv; __nv };
            }
            if (((0 as u32)) == (vht_max_mcs)) {
                max_mcs_idx = (((7 as i32)) as u8);
            } else {
                if (((((1 as i32)) as u32)) == (vht_max_mcs)) {
                    max_mcs_idx = (((8 as i32)) as u8);
                } else {
                    if (((((2 as i32)) as u32)) == (vht_max_mcs)) {
                        if (((!(is_vht20_mcs9))) && ((((rate_flags) & ((((32 as i32)) as u32)))) != 0)) {
                            max_mcs_idx = (((8 as i32)) as u8);
                        } else {
                            max_mcs_idx = (((9 as i32)) as u8);
                        }
                    }
                }
            }
            if (((rate_flags) & ((((253952 as i32)) as u32)))) != 0 {
                max_mcs_idx = (((13 as i32)) as u8);
            }
            if (((rate_flags) & ((((3840 as i32)) as u32)))) != 0 {
                max_mcs_idx = (((11 as i32)) as u8);
                if (he_mcs_12_13_map) != 0 {
                    max_mcs_idx = (((13 as i32)) as u8);
                }
            }
            if ((((rssidx) as i32)) != ((0 as i32))) {
                {
                    i = (0 as u8);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) <= (((max_mcs_idx) as i32)))) { break '__kf_loop_5; }
                        if ((((signal) as i32)) <= ((*((((((((&raw mut (rssi_mcs_tbl))) as *mut [i32; 14])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset((i) as isize)))) {
                            max_mcs_idx = i;
                            break '__kf_loop_5;
                        }
                    }
                }
            }
            max_mcs_idx = (((if ((((max_mcs_idx) as i32)) > (((mcs_index) as i32))) { ((max_mcs_idx) as i32) } else { ((mcs_index) as i32) })) as u8);
        } else {
            mcs_len = ucfg_mlme_get_mcs_rate((*(link_info)).vdev, (((&raw mut (mcs_rates))) as *mut u8), (16u64));
            if (!((mcs_len) != 0)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get current mcs rate set\0".as_ptr()) as *const u8), ((b"hdd_report_max_rate\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            if (((rate_flags) & ((((4 as i32)) as u32)))) != 0 {
                { let __old = rate_flag; let __nv = (__old | ((((1 as i32)) as u8))); rate_flag = __nv; __nv };
            }
            if (((rate_flags) & ((((8 as i32)) as u32)))) != 0 {
                { let __old = rate_flag; let __nv = (__old | ((((2 as i32)) as u8))); rate_flag = __nv; __nv };
            }
            supported_mcs_rate = (((if ((((nss) as i32)) == ((1 as i32))) { (((&raw const (supported_mcs_rate_nss1))) as *mut [index_data_rate_type; 8]) } else { (((&raw const (supported_mcs_rate_nss2))) as *mut [index_data_rate_type; 8]) })) as *mut index_data_rate_type);
            max_ht_mcs_idx = (((8 as u64)) as u8);
            max_ht_idx = ((max_ht_mcs_idx) as i32);
            if ((((rssidx) as i32)) != ((0 as i32))) {
                {
                    i = (0 as u8);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((max_ht_mcs_idx) as i32)))) { break '__kf_loop_6; }
                        if ((((signal) as i32)) <= ((*((((((((&raw mut (rssi_mcs_tbl))) as *mut [i32; 14])).wrapping_offset((mode) as isize))) as *mut i32)).wrapping_offset((i) as isize)))) {
                            max_ht_idx = ((((i) as i32)).wrapping_add((1 as i32)));
                            break '__kf_loop_6;
                        }
                    }
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_7: bool = true;
                '__kf_loop_7: loop {
                    if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < (mcs_len))) { break '__kf_loop_7; }
                    {
                        j = (0 as u8);
                        let mut __kf_first_8: bool = true;
                        '__kf_loop_8: loop {
                            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as i32)) < (max_ht_idx))) { break '__kf_loop_8; }
                            if ((((((*(supported_mcs_rate).wrapping_offset((j) as isize))).beacon_rate_index) as i32)) == ((((*((((&raw mut (mcs_rates))) as *mut u8)).wrapping_offset((i) as isize))) as i32))) {
                                current_rate = (*((((&raw mut ((*(supported_mcs_rate).wrapping_offset((j) as isize))).supported_rate)) as *mut u16)).wrapping_offset((rate_flag) as isize));
                                max_mcs_idx = ((*(supported_mcs_rate).wrapping_offset((j) as isize))).beacon_rate_index;
                                break '__kf_loop_8;
                            }
                        }
                    }
                    if ((((((j) as i32)) < (((max_ht_mcs_idx) as i32)))) && (((((current_rate) as i32)) > (((max_rate) as i32))))) {
                        max_rate = current_rate;
                    }
                }
            }
            if ((((nss) as i32)) == ((2 as i32))) {
                { let __old = max_mcs_idx; let __nv = __old.wrapping_add(((((max_ht_mcs_idx) as i32)) as u8)); max_mcs_idx = __nv; __nv };
            }
            max_mcs_idx = (((if ((((max_mcs_idx) as i32)) > (((mcs_index) as i32))) { ((max_mcs_idx) as i32) } else { ((mcs_index) as i32) })) as u8);
        }
    } else {
        if (!((((rate_flags) & ((((1 as i32)) as u32)))) != 0)) {
            max_rate = fw_rate;
            max_mcs_idx = mcs_index;
        }
    }
    if ((((((max_rate) as i32)) < (((fw_rate) as i32)))) || ((((0 as i32)) == (((max_rate) as i32))))) {
        max_rate = fw_rate;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"RLMS %u, rate_flags 0x%x, max_rate %d mcs %d nss %d\0".as_ptr()) as *const u8), link_speed_rssi_report, rate_flags, ((max_rate) as i32), ((max_mcs_idx) as i32), ((nss) as i32));
    wlan_hdd_fill_os_rate_info(rate_flags, max_rate, rate, max_mcs_idx, nss, (0 as u8), (0 as u32));
    return ((1 as i32)) != 0;
}

// source line 7725
unsafe extern "C" fn hdd_report_actual_rate(mut rate_flags: u32, mut my_rate: u16, mut rate: *mut rate_info, mut mcs_index: u8, mut nss: u8, mut dcm: u8, mut guard_interval: u32) {
    wlan_hdd_fill_os_rate_info(rate_flags, my_rate, rate, mcs_index, nss, dcm, guard_interval);
}

// source line 7746
unsafe extern "C" fn hdd_wlan_fill_per_chain_rssi_stats(mut sinfo: *mut station_info, mut link_info: *mut wlan_hdd_link_info) {
    let mut rssi_stats_valid: bool = ((0 as i32)) != 0;
    let mut i: u8 = 0 as u8;
    (*(sinfo)).signal_avg = ((((128 as i32)).wrapping_neg()) as i8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize)) = (*((((&raw mut (((*(link_info)).hdd_stats).per_chain_rssi_stats).rssi)) as *mut i8)).wrapping_offset((i) as isize));
            { let __lp = ((&raw mut (*(sinfo)).chains)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((((i) as i32)) as u32))) as u8))); *__lp = __nv; __nv };
            if (((((((*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize))) as i32)) > ((((*(sinfo)).signal_avg) as i32)))) && ((((((*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize))) as i32)) != ((0 as i32))))) {
                (*(sinfo)).signal_avg = (*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize));
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"RSSI for chain %d, vdev_id %d is %d\0".as_ptr()) as *const u8), ((i) as i32), (((*(link_info)).vdev_id) as i32), (((*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize))) as i32));
            if (((!(rssi_stats_valid))) && (((((*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize))) as i32)) != 0)) {
                rssi_stats_valid = ((1 as i32)) != 0;
            }
        }
    }
    if rssi_stats_valid {
        { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((67108864 as u64))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((8192 as u64))); *__lp = __nv; __nv };
    }
}

// source line 7783
unsafe extern "C" fn hdd_fill_fcs_and_mpdu_count(mut link_info: *mut wlan_hdd_link_info, mut sinfo: *mut station_info) {
    (*(sinfo)).rx_mpdu_count = (((*(link_info)).hdd_stats).peer_stats).rx_count;
    (*(sinfo)).fcs_err_count = (((*(link_info)).hdd_stats).peer_stats).fcs_count;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"RX mpdu count %d fcs_err_count %d\0".as_ptr()) as *const u8), (*(sinfo)).rx_mpdu_count, (*(sinfo)).fcs_err_count);
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((206158430208 as u64))); *__lp = __nv; __nv };
}

// source line 7799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_check_and_update_nss(mut hdd_ctx: *mut hdd_context, mut tx_nss: *mut u8, mut rx_nss: *mut u8) {
    if ((((((!(tx_nss).is_null()) && ((((((*(tx_nss))) as i32)) > ((1 as i32)))))) && ((((policy_mgr_is_current_hwmode_dbs((*(hdd_ctx)).psoc)) as i32)) != 0))) && ((!(policy_mgr_is_hw_dbs_2x2_capable((*(hdd_ctx)).psoc))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Hw mode is DBS, Reduce tx nss(%d) to 1\0".as_ptr()) as *const u8), (((*(tx_nss))) as i32));
        { let __lp = (tx_nss) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    if ((((((!(rx_nss).is_null()) && ((((((*(rx_nss))) as i32)) > ((1 as i32)))))) && ((((policy_mgr_is_current_hwmode_dbs((*(hdd_ctx)).psoc)) as i32)) != 0))) && ((!(policy_mgr_is_hw_dbs_2x2_capable((*(hdd_ctx)).psoc))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Hw mode is DBS, Reduce rx nss(%d) to 1\0".as_ptr()) as *const u8), (((*(rx_nss))) as i32));
        { let __lp = (rx_nss) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
}

// source line 7818
unsafe extern "C" fn wlan_hdd_refill_os_bw(mut os_rate: *mut rate_info, mut bw: u32) {
    if ((bw) == ((0 as u32))) {
        (*(os_rate)).bw = (0 as u8);
    } else {
        if ((bw) == ((((1 as i32)) as u32))) {
            (*(os_rate)).bw = (((3 as i32)) as u8);
        } else {
            if ((bw) == ((((2 as i32)) as u32))) {
                (*(os_rate)).bw = (((4 as i32)) as u8);
            } else {
                if ((bw) == ((((3 as i32)) as u32))) {
                    (*(os_rate)).bw = (((5 as i32)) as u8);
                } else {
                    wlan_hdd_refill_os_eht_bw(os_rate, bw);
                }
            }
        }
    }
}

// source line 7833
unsafe extern "C" fn wlan_hdd_refill_os_rateflags(mut os_rate: *mut rate_info, mut preamble: u8) {
    if ((((preamble) as i32)) == ((2 as i32))) {
        { let __lp = ((&raw mut (*(os_rate)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
    } else {
        if ((((preamble) as i32)) == ((3 as i32))) {
            { let __lp = ((&raw mut (*(os_rate)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u16))); *__lp = __nv; __nv };
        } else {
            if ((((preamble) as i32)) == ((4 as i32))) {
                { let __lp = ((&raw mut (*(os_rate)).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u16))); *__lp = __nv; __nv };
            } else {
                wlan_hdd_refill_os_eht_rateflags(os_rate, preamble);
            }
        }
    }
}

// source line 7856
unsafe extern "C" fn wlan_hdd_refill_actual_tx_rate(mut sinfo: *mut station_info, mut link_info: *mut wlan_hdd_link_info) {
    let mut preamble: u8 = (((*(link_info)).hdd_stats).class_a_stat).tx_preamble;
    ((*(sinfo)).txrate).nss = (((*(link_info)).hdd_stats).class_a_stat).tx_nss;
    if ((((((preamble) as i32)) == ((0 as i32)))) || (((((preamble) as i32)) == ((1 as i32))))) {
        qdf_mem_zero((((((&raw mut (*(sinfo)).txrate)) as *mut rate_info)) as *mut core::ffi::c_void), (((14u64)) as u32));
        ((*(sinfo)).txrate).legacy = (((((*(link_info)).hdd_stats).class_a_stat).tx_rate) as u16);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Reporting legacy rate %d\0".as_ptr()) as *const u8), ((((*(sinfo)).txrate).legacy) as i32));
        return;
    } else {
        if core::hint::unlikely(((((preamble) as i32)) == ((255 as i32)))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver failed to get rate\0".as_ptr()) as *const u8));
        }
    }
    wlan_hdd_refill_os_rateflags((((&raw mut (*(sinfo)).txrate)) as *mut rate_info), preamble);
    ((*(sinfo)).txrate).mcs = (((((*(link_info)).hdd_stats).class_a_stat).tx_mcs_index) as u8);
    wlan_hdd_refill_os_bw((((&raw mut (*(sinfo)).txrate)) as *mut rate_info), (((((*(link_info)).hdd_stats).class_a_stat).tx_bw) as u32));
    ((*(sinfo)).txrate).he_gi = hdd_map_he_gi_to_os((((*(link_info)).hdd_stats).class_a_stat).tx_gi);
    ((*(sinfo)).txrate).he_dcm = (0 as u8);
    if (((((*(link_info)).hdd_stats).class_a_stat).tx_gi) == ((((1 as i32)) as u32))) {
        { let __lp = ((&raw mut ((*(sinfo)).txrate).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u16))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"sgi=%d, preamble=%d, bw=%d, mcs=%d, nss=%d, rate_flag=0x%x\0".as_ptr()) as *const u8), (((*(link_info)).hdd_stats).class_a_stat).tx_gi, ((preamble) as i32), (((((*(link_info)).hdd_stats).class_a_stat).tx_bw) as i32), (((*(link_info)).hdd_stats).class_a_stat).tx_mcs_index, (((((*(link_info)).hdd_stats).class_a_stat).tx_nss) as i32), ((((*(sinfo)).txrate).flags) as i32));
}

// source line 7907
unsafe extern "C" fn wlan_hdd_refill_actual_rate(mut sinfo: *mut station_info, mut link_info: *mut wlan_hdd_link_info) {
    let mut preamble: u8 = (((*(link_info)).hdd_stats).class_a_stat).rx_preamble;
    ((*(sinfo)).rxrate).nss = (((*(link_info)).hdd_stats).class_a_stat).rx_nss;
    if ((((((preamble) as i32)) == ((0 as i32)))) || (((((preamble) as i32)) == ((1 as i32))))) {
        qdf_mem_zero((((((&raw mut (*(sinfo)).rxrate)) as *mut rate_info)) as *mut core::ffi::c_void), (((14u64)) as u32));
        ((*(sinfo)).rxrate).legacy = (((((*(link_info)).hdd_stats).class_a_stat).rx_rate) as u16);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Reporting legacy rate %d\0".as_ptr()) as *const u8), ((((*(sinfo)).rxrate).legacy) as i32));
        return;
    } else {
        if core::hint::unlikely(((((preamble) as i32)) == ((255 as i32)))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Driver failed to get rate, reporting FW rate\0".as_ptr()) as *const u8));
            return;
        }
    }
    wlan_hdd_refill_os_rateflags((((&raw mut (*(sinfo)).rxrate)) as *mut rate_info), preamble);
    ((*(sinfo)).rxrate).mcs = (((((*(link_info)).hdd_stats).class_a_stat).rx_mcs_index) as u8);
    wlan_hdd_refill_os_bw((((&raw mut (*(sinfo)).rxrate)) as *mut rate_info), (((((*(link_info)).hdd_stats).class_a_stat).rx_bw) as u32));
    ((*(sinfo)).rxrate).he_gi = hdd_map_he_gi_to_os((((*(link_info)).hdd_stats).class_a_stat).rx_gi);
    ((*(sinfo)).rxrate).he_dcm = (0 as u8);
    if (((((*(link_info)).hdd_stats).class_a_stat).rx_gi) == ((((1 as i32)) as u32))) {
        { let __lp = ((&raw mut ((*(sinfo)).rxrate).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u16))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"sgi=%d, preamble=%d, bw=%d, mcs=%d, nss=%d, rate_flag=0x%x\0".as_ptr()) as *const u8), (((*(link_info)).hdd_stats).class_a_stat).rx_gi, ((preamble) as i32), (((((*(link_info)).hdd_stats).class_a_stat).rx_bw) as i32), (((*(link_info)).hdd_stats).class_a_stat).rx_mcs_index, (((((*(link_info)).hdd_stats).class_a_stat).rx_nss) as i32), ((((*(sinfo)).rxrate).flags) as i32));
}

// source line 7959
unsafe extern "C" fn wlan_hdd_update_rssi(mut link_info: *mut wlan_hdd_link_info, mut sinfo: *mut station_info) {
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut snr: i8 = 0 as i8;
    let mut mac_handle: *mut opaque_mac_handle = hdd_adapter_get_mac_handle((*(link_info)).adapter);
    if (!(!(mac_handle).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac ctx NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_rssi\0".as_ptr()) as *const u8));
        return;
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    (*(link_info)).rssi = (((*(link_info)).hdd_stats).summary_stat).rssi;
    (*(link_info)).snr = (((((*(link_info)).hdd_stats).summary_stat).snr) as u8);
    snr = (((*(link_info)).snr) as i8);
    if (!(((*(link_info)).rssi) != 0)) {
        hdd_get_rssi_snr_by_bssid(mac_handle, (((((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8)) as *const u8), (((&raw mut (*(link_info)).rssi)) as *mut i8), (((&raw mut (snr))) as *mut i8));
    }
    if (((((*(link_info)).rssi) as i32)) >= ((0 as i32))) {
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Invalid RSSI %d, reset to -1\0".as_ptr()) as *const u8), (((*(link_info)).rssi) as i32));
        (*(link_info)).rssi = ((((1 as i32)).wrapping_neg()) as i8);
        (((*(link_info)).hdd_stats).summary_stat).rssi = ((((1 as i32)).wrapping_neg()) as i8);
    }
    (*(sinfo)).signal = (*(link_info)).rssi;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"snr: %d, rssi: %d\0".as_ptr()) as *const u8), (((*(link_info)).hdd_stats).summary_stat).snr, (((((*(link_info)).hdd_stats).summary_stat).rssi) as i32));
    ((*(sta_ctx)).conn_info).signal = (*(sinfo)).signal;
    ((*(sta_ctx)).conn_info).noise = ((((((((*(sta_ctx)).conn_info).signal) as i32)).wrapping_sub(((snr) as i32)))) as i8);
    ((*(sta_ctx)).cache_conn_info).signal = (*(sinfo)).signal;
    ((*(sta_ctx)).cache_conn_info).noise = ((*(sta_ctx)).conn_info).noise;
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((128 as u64))); *__lp = __nv; __nv };
}

// source line 8003
unsafe extern "C" fn wlan_hdd_update_mlo_peer_stats(mut link_info: *mut wlan_hdd_link_info, mut sinfo: *mut station_info) {
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut peer_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer_stats: *mut cdp_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_update_mlo_peer_stats\0".as_ptr()) as *const u8))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hdd_ctx\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_mlo_peer_stats\0".as_ptr()) as *const u8));
        return;
    }
    soc = ((__cds_get_context((((71 as i32)) as u32), ((b"wlan_hdd_update_mlo_peer_stats\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    peer_mac = (((&raw mut (((((*(link_info)).session).station).conn_info).bssid).bytes)) as *mut u8);
    if (!(wlan_hdd_is_per_link_stats_supported(hdd_ctx))) {
        return;
    }
    peer_stats = ((__qdf_mem_malloc((4032u64), ((b"wlan_hdd_update_mlo_peer_stats\0".as_ptr()) as *const u8), (((8022 as i32)) as u32))) as *mut cdp_peer_stats);
    if (!(!(peer_stats).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocated memory for peer_stats\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_mlo_peer_stats\0".as_ptr()) as *const u8));
        return;
    }
    ucfg_dp_get_per_link_peer_stats(soc, (*(link_info)).vdev_id, peer_mac, peer_stats, (((3 as i32)) as u32), (((1 as i32)) as u8));
    (*(sinfo)).tx_bytes = (((*(peer_stats)).tx).tx_success).bytes;
    (*(sinfo)).rx_bytes = (((*(peer_stats)).rx).rcvd).bytes;
    (*(sinfo)).tx_packets = (((((*(peer_stats)).tx).tx_success).num) as u32);
    (*(sinfo)).rx_packets = (((((*(peer_stats)).rx).rcvd).num) as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Updated sinfo with per peer stats\0".as_ptr()) as *const u8));
    __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
}

// source line 8042
unsafe extern "C" fn wlan_hdd_update_rate_info(mut link_info: *mut wlan_hdd_link_info, mut sinfo: *mut station_info) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rate_flags: u32 = 0 as u32;
    let mut tx_rate_flags: u32 = 0 as u32;
    let mut rx_rate_flags: u32 = 0 as u32;
    let mut tx_gi: u32 = 0 as u32;
    let mut rx_gi: u32 = 0 as u32;
    let mut link_speed_rssi_report: u32 = (0 as u32);
    let mut link_speed_rssi_high: i32 = (0 as i32);
    let mut link_speed_rssi_mid: i32 = (0 as i32);
    let mut link_speed_rssi_low: i32 = (0 as i32);
    let mut my_tx_rate: u16 = 0 as u16;
    let mut my_rx_rate: u16 = 0 as u16;
    let mut tx_mcs_index: u8 = 0 as u8;
    let mut rx_mcs_index: u8 = 0 as u8;
    let mut tx_nss: u8 = (((1 as i32)) as u8);
    let mut rx_nss: u8 = (((1 as i32)) as u8);
    let mut tx_dcm: u8 = 0 as u8;
    let mut rx_dcm: u8 = 0 as u8;
    let mut stats: net_device_stats = { let mut __init: net_device_stats = core::mem::zeroed();
__init.rx_packets = (0 as u64);
__init };
    let mut hdd_stats: *mut hdd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_stats);
    let mut tx_packets: u32 = 0 as u32;
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    ucfg_mlme_stats_get_cfg_values((*(hdd_ctx)).psoc, (((&raw mut (link_speed_rssi_high))) as *mut i32), (((&raw mut (link_speed_rssi_mid))) as *mut i32), (((&raw mut (link_speed_rssi_low))) as *mut i32), (((&raw mut (link_speed_rssi_report))) as *mut u32));
    hdd_stats = (((&raw mut (*(link_info)).hdd_stats)) as *mut hdd_stats);
    rate_flags = ((*(hdd_stats)).class_a_stat).tx_rx_rate_flags;
    tx_rate_flags = { let __v: u32 = rate_flags; rx_rate_flags = __v; __v };
    tx_mcs_index = ((((*(hdd_stats)).class_a_stat).tx_mcs_index) as u8);
    rx_mcs_index = ((((*(hdd_stats)).class_a_stat).rx_mcs_index) as u8);
    mac_handle = (*(hdd_ctx)).mac_handle;
    my_tx_rate = ((((*(hdd_stats)).class_a_stat).tx_rate) as u16);
    my_rx_rate = ((((*(hdd_stats)).class_a_stat).rx_rate) as u16);
    tx_dcm = ((*(hdd_stats)).class_a_stat).tx_dcm;
    rx_dcm = ((*(hdd_stats)).class_a_stat).rx_dcm;
    tx_gi = ((*(hdd_stats)).class_a_stat).tx_gi;
    rx_gi = ((*(hdd_stats)).class_a_stat).rx_gi;
    if (!((((rate_flags) & ((((1 as i32)) as u32)))) != 0)) {
        tx_nss = ((*(hdd_stats)).class_a_stat).tx_nss;
        rx_nss = ((*(hdd_stats)).class_a_stat).rx_nss;
        hdd_check_and_update_nss(hdd_ctx, (((&raw mut (tx_nss))) as *mut u8), (((&raw mut (rx_nss))) as *mut u8));
        if ucfg_mlme_stats_is_link_speed_report_actual((*(hdd_ctx)).psoc) {
            if ((((((tx_mcs_index) as i32)) == ((255 as i32)))) && ((((my_tx_rate) as i32)) != 0)) {
                tx_rate_flags = (((1 as i32)) as u32);
            } else {
                tx_rate_flags = ((*(hdd_stats)).class_a_stat).tx_mcs_rate_flags;
            }
            if ((((((rx_mcs_index) as i32)) == ((255 as i32)))) && ((((my_rx_rate) as i32)) != 0)) {
                rx_rate_flags = (((1 as i32)) as u32);
            } else {
                rx_rate_flags = ((*(hdd_stats)).class_a_stat).rx_mcs_rate_flags;
            }
        }
        if ((((tx_mcs_index) as i32)) == ((255 as i32))) {
            tx_mcs_index = (0 as u8);
        }
        if ((((rx_mcs_index) as i32)) == ((255 as i32))) {
            rx_mcs_index = (0 as u8);
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"[RSSI %d, RLMS %u, rssi high %d, rssi mid %d, rssi low %d]-[Rate info: TX: %d, RX: %d]-[Rate flags: TX: 0x%x, RX: 0x%x]-[MCS Index: TX: %d, RX: %d]-[NSS: TX: %d, RX: %d]-[dcm: TX: %d, RX: %d]-[guard interval: TX: %d, RX: %d\0".as_ptr()) as *const u8), (((*(sinfo)).signal) as i32), link_speed_rssi_report, link_speed_rssi_high, link_speed_rssi_mid, link_speed_rssi_low, ((my_tx_rate) as i32), ((my_rx_rate) as i32), ((tx_rate_flags) as i32), ((rx_rate_flags) as i32), ((tx_mcs_index) as i32), ((rx_mcs_index) as i32), ((tx_nss) as i32), ((rx_nss) as i32), ((tx_dcm) as i32), ((rx_dcm) as i32), ((tx_gi) as i32), ((rx_gi) as i32));
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((81 as i32)) as u32), ((b"wlan_hdd_update_rate_info\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev object NULL\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(sinfo)).signal) as i32)) == (((128 as i32)).wrapping_neg())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"don't fill tx rx rate for inactive link\0".as_ptr()) as *const u8));
    } else {
        if (!(ucfg_mlme_stats_is_link_speed_report_actual((*(hdd_ctx)).psoc))) {
            let mut tx_rate_calc: bool = false;
            let mut rx_rate_calc: bool = false;
            let mut tx_nss_max: u8 = 0 as u8;
            let mut rx_nss_max: u8 = 0 as u8;
            tx_nss_max = wlan_vdev_mlme_get_nss(vdev);
            rx_nss_max = wlan_vdev_mlme_get_nss(vdev);
            hdd_check_and_update_nss(hdd_ctx, (((&raw mut (tx_nss_max))) as *mut u8), (((&raw mut (rx_nss_max))) as *mut u8));
            tx_rate_calc = hdd_report_max_rate(link_info, mac_handle, (((&raw mut (*(sinfo)).txrate)) as *mut rate_info), (*(sinfo)).signal, tx_rate_flags, tx_mcs_index, my_tx_rate, tx_nss_max);
            rx_rate_calc = hdd_report_max_rate(link_info, mac_handle, (((&raw mut (*(sinfo)).rxrate)) as *mut rate_info), (*(sinfo)).signal, rx_rate_flags, rx_mcs_index, my_rx_rate, rx_nss_max);
            if (((!(tx_rate_calc))) || ((!(rx_rate_calc)))) {
                hdd_report_actual_rate(tx_rate_flags, my_tx_rate, (((&raw mut (*(sinfo)).txrate)) as *mut rate_info), tx_mcs_index, tx_nss, tx_dcm, tx_gi);
                hdd_report_actual_rate(rx_rate_flags, my_rx_rate, (((&raw mut (*(sinfo)).rxrate)) as *mut rate_info), rx_mcs_index, rx_nss, rx_dcm, rx_gi);
            }
        } else {
            if (((*(hdd_stats)).class_a_stat).tx_rate_version) != 0 {
                wlan_hdd_refill_actual_tx_rate(sinfo, link_info);
            } else {
                hdd_report_actual_rate(tx_rate_flags, my_tx_rate, (((&raw mut (*(sinfo)).txrate)) as *mut rate_info), tx_mcs_index, tx_nss, tx_dcm, tx_gi);
            }
            hdd_report_actual_rate(rx_rate_flags, my_rx_rate, (((&raw mut (*(sinfo)).rxrate)) as *mut rate_info), rx_mcs_index, rx_nss, rx_dcm, rx_gi);
            wlan_hdd_refill_actual_rate(sinfo, link_info);
        }
    }
    wlan_hdd_fill_summary_stats((((&raw mut (*(hdd_stats)).summary_stat)) as *mut tagCsrSummaryStatsInfo), sinfo, (*(link_info)).vdev_id);
    wlan_hdd_fill_per_link_summary_stats((((&raw mut (*(hdd_stats)).summary_stat)) as *mut tagCsrSummaryStatsInfo), sinfo, link_info);
    ucfg_dp_get_net_dev_stats(vdev, (((&raw mut (stats))) as *mut net_device_stats));
    (*(sinfo)).tx_bytes = (stats).tx_bytes;
    (*(sinfo)).rx_bytes = (stats).rx_bytes;
    (*(sinfo)).tx_packets = (((stats).tx_packets) as u32);
    tx_packets = (*(sinfo)).tx_packets;
    (*(sinfo)).rx_packets = (((stats).rx_packets) as u32);
    wlan_hdd_update_mlo_peer_stats(link_info, sinfo);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"TX packets dp_inft %d mlo adjusted %d\0".as_ptr()) as *const u8), tx_packets, (*(sinfo)).tx_packets);
    __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_update_rate_info\0".as_ptr()) as *const u8));
    qdf_mem_copy((((((&raw mut ((*(sta_ctx)).conn_info).txrate)) as *mut rate_info)) as *mut core::ffi::c_void), (((((&raw mut (*(sinfo)).txrate)) as *mut rate_info)) as *const core::ffi::c_void), (((14u64)) as u32));
    qdf_mem_copy((((((&raw mut ((*(sta_ctx)).cache_conn_info).txrate)) as *mut rate_info)) as *mut core::ffi::c_void), (((((&raw mut (*(sinfo)).txrate)) as *mut rate_info)) as *const core::ffi::c_void), (((14u64)) as u32));
    qdf_mem_copy((((((&raw mut ((*(sta_ctx)).conn_info).rxrate)) as *mut rate_info)) as *mut core::ffi::c_void), (((((&raw mut (*(sinfo)).rxrate)) as *mut rate_info)) as *const core::ffi::c_void), (((14u64)) as u32));
    { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((17164 as u64))); *__lp = __nv; __nv };
    if (((tx_rate_flags) & ((((1 as i32)) as u32)))) != 0 {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"[TX: Reporting legacy rate %d pkt cnt %d]-[RX: Reporting legacy rate %d pkt cnt %d]\0".as_ptr()) as *const u8), ((((*(sinfo)).txrate).legacy) as i32), (*(sinfo)).tx_packets, ((((*(sinfo)).rxrate).legacy) as i32), (*(sinfo)).rx_packets);
    } else {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"[TX: Reporting MCS rate %d, flags 0x%x pkt cnt %d, nss %d, bw %d]-[RX: Reporting MCS rate %d, flags 0x%x pkt cnt %d, nss %d, bw %d]\0".as_ptr()) as *const u8), ((((*(sinfo)).txrate).mcs) as i32), ((((*(sinfo)).txrate).flags) as i32), (*(sinfo)).tx_packets, ((((*(sinfo)).txrate).nss) as i32), ((((*(sinfo)).txrate).bw) as i32), ((((*(sinfo)).rxrate).mcs) as i32), ((((*(sinfo)).rxrate).flags) as i32), (*(sinfo)).rx_packets, ((((*(sinfo)).rxrate).nss) as i32), ((((*(sinfo)).rxrate).bw) as i32));
    }
    return (0 as i32);
}

// source line 8242
unsafe extern "C" fn wlan_hdd_calculate_get_sta_len(mut sinfo: *mut station_info) -> i32 {
    let mut nl_buf_len: i32 = (((16 as u64)) as i32);
    { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((6 as i32))); nl_buf_len = __nv; __nv };
    if ((((*(sinfo)).filled) & ((4 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    if ((((*(sinfo)).filled) & ((8 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    if ((((*(sinfo)).filled) & ((128 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((1u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    if ((((*(sinfo)).filled) & ((1024 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    if ((((*(sinfo)).filled) & ((512 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    if ((((*(sinfo)).filled) & ((2048 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    if ((((*(sinfo)).filled) & ((4096 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    if ((((*(sinfo)).filled) & ((68719476736 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    if ((((*(sinfo)).filled) & ((137438953472 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    if ((((*(sinfo)).filled) & ((8192 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    if ((((*(sinfo)).filled) & ((134217728 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    if ((((*(sinfo)).filled) & ((65536 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    if ((((*(sinfo)).filled) & ((2 as u64)))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(nla_total_size((((4u64)) as i32))); nl_buf_len = __nv; __nv };
    }
    return nl_buf_len;
}

// source line 8293
unsafe extern "C" fn wlan_hdd_fill_send_get_sta_ucast_stats(mut link_info: *mut wlan_hdd_link_info, mut mac: *const u8, mut sinfo: *mut station_info) -> u32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nl_buf_len: i32 = 0 as i32;
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nla_attr_1: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut client_info: *mut get_station_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut get_station_client_info);
    let mut iter: u8 = 0 as u8;
    let mut flags: i32 = 0 as i32;
    '__lbl_fail: {
        adapter = (*(link_info)).adapter;
        hdd_ctx = (*(adapter)).hdd_ctx;
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        nl_buf_len = (0 as i32);
        flags = cds_get_gfp_flags();
        nl_buf_len = wlan_hdd_calculate_get_sta_len(sinfo);
        {
            iter = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = iter; let __nv = (__old).wrapping_add(1); iter = __nv; __old }; }
                if !(((((iter) as i32)) < ((5 as i32)))) { break '__kf_loop_1; }
                client_info = (((((((&raw mut (*(adapter)).sta_client_info)) as *mut get_station_client_info)).wrapping_offset((iter) as isize))) as *mut get_station_client_info);
                if (!((*(client_info)).in_use)) {
                    continue '__kf_loop_1;
                }
                skb = cfg80211_vendor_event_alloc_ucast((*(hdd_ctx)).wiphy, (((&raw mut (*(adapter)).wdev)) as *mut wireless_dev), (*(client_info)).port_id, nl_buf_len, (72 as i32), ((flags) as u32));
                if (!(!(skb).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                    return ((((12 as i32)).wrapping_neg()) as u32);
                }
                nla_attr = nla_nest_start(skb, (2 as i32));
                if (!(!(nla_attr).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                    break '__lbl_fail;
                }
                if (nla_put(skb, (6 as i32), (6 as i32), ((mac) as *const core::ffi::c_void))) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put mac addr failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                    break '__lbl_fail;
                }
                nla_attr_1 = nla_nest_start(skb, (21 as i32));
                if (!(!(nla_attr_1).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start STA_INFO fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                    break '__lbl_fail;
                }
                if ((((*(sinfo)).filled) & ((4 as u64)))) != 0 {
                    if (nla_put_u32(skb, (2 as i32), (((*(sinfo)).rx_bytes) as u32))) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put rx_bytes failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                if ((((*(sinfo)).filled) & ((8 as u64)))) != 0 {
                    if (nla_put_u32(skb, (3 as i32), (((*(sinfo)).tx_bytes) as u32))) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put tx_bytes failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                if ((((*(sinfo)).filled) & ((128 as u64)))) != 0 {
                    if (nla_put_u8(skb, (7 as i32), (((*(sinfo)).signal) as u8))) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put rssi failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                if ((((*(sinfo)).filled) & ((1024 as u64)))) != 0 {
                    if (nla_put_u32(skb, (10 as i32), (*(sinfo)).tx_packets)) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put tx_packets failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                if ((((*(sinfo)).filled) & ((512 as u64)))) != 0 {
                    if (nla_put_u32(skb, (9 as i32), (*(sinfo)).rx_packets)) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put rx_packets failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                if ((((*(sinfo)).filled) & ((2048 as u64)))) != 0 {
                    if (nla_put_u32(skb, (11 as i32), (*(sinfo)).tx_retries)) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put tx_retries failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                if ((((*(sinfo)).filled) & ((4096 as u64)))) != 0 {
                    if (nla_put_u32(skb, (12 as i32), (*(sinfo)).tx_failed)) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put tx_failed failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                if ((((*(sinfo)).filled) & ((68719476736 as u64)))) != 0 {
                    if (nla_put_u32(skb, (36 as i32), (*(sinfo)).rx_mpdu_count)) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put rx_mpdu failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                if ((((*(sinfo)).filled) & ((137438953472 as u64)))) != 0 {
                    if (nla_put_u32(skb, (37 as i32), (*(sinfo)).fcs_err_count)) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put FCS error count failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                if ((((*(sinfo)).filled) & ((8192 as u64)))) != 0 {
                    if (nla_put_u32(skb, (13 as i32), (((*(sinfo)).signal_avg) as u32))) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put chain_signal failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                if ((((*(sinfo)).filled) & ((134217728 as u64)))) != 0 {
                    if (nla_put_u32(skb, (27 as i32), (*(sinfo)).expected_throughput)) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put expected_throughput failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                if ((((*(sinfo)).filled) & ((65536 as u64)))) != 0 {
                    if (nla_put_u32(skb, (16 as i32), (*(sinfo)).connected_time)) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put connected_time failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                if ((((*(sinfo)).filled) & ((2 as u64)))) != 0 {
                    if (nla_put_u32(skb, (1 as i32), (*(sinfo)).inactive_time)) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put inactive_time failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_send_get_sta_ucast_stats\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                }
                nla_nest_end(skb, nla_attr_1);
                nla_nest_end(skb, nla_attr);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"PortId: %u\0".as_ptr()) as *const u8), (*(client_info)).port_id);
                cfg80211_vendor_event(skb, ((flags) as u32));
            }
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"RSSI %d tx_bytes %llu rx_bytes %llu tx_packets %u rx_packets %u tx_retries %u tx_failed %u rx_mpdu %u fcs_count %u signal_avg %u expected throughput %u connected time %u inactive time %u\0".as_ptr()) as *const u8), (((*(sinfo)).signal) as i32), (*(sinfo)).tx_bytes, (*(sinfo)).rx_bytes, (*(sinfo)).tx_packets, (*(sinfo)).rx_packets, (*(sinfo)).tx_retries, (*(sinfo)).tx_failed, (*(sinfo)).rx_mpdu_count, (*(sinfo)).fcs_err_count, (((*(sinfo)).signal_avg) as i32), (*(sinfo)).expected_throughput, (*(sinfo)).connected_time, (*(sinfo)).inactive_time);
        return (0 as u32);
    } // label: fail
    kfree_skb(skb);
    return ((((22 as i32)).wrapping_neg()) as u32);
    0 as u32
}

// source line 8486
unsafe extern "C" fn wlan_hdd_get_sta_tx_rate_stats(mut link_info: *mut wlan_hdd_link_info) {
    let mut stats: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut txrx_stats: hdd_fw_txrx_stats = { let mut __init: hdd_fw_txrx_stats = core::mem::zeroed();
__init.tx_packets = (0 as u32);
__init };
    let mut hdd_stats: *mut hdd_stats = (((&raw mut (*(link_info)).hdd_stats)) as *mut hdd_stats);
    let mut errno: i32 = (0 as i32);
    let mut peer_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((((((*(hdd_stats)).class_a_stat).is_tx_rate_version_checked) as i32)) != 0) && ((!((((*(hdd_stats)).class_a_stat).tx_rate_version) != 0)))) {
        return;
    }
    if hdd_cm_is_vdev_roaming(link_info) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Roaming in progress\0".as_ptr()) as *const u8));
        return;
    }
    peer_addr = (((&raw mut (((((*(link_info)).session).station).conn_info).bssid).bytes)) as *mut u8);
    stats = wlan_cfg80211_mc_cp_stats_get_peer_stats_ext((*(link_info)).vdev, ((peer_addr) as *const u8), (((&raw mut (errno))) as *mut i32));
    if (errno) != 0 {
        return;
    }
    wlan_hdd_fill_rate_info((((&raw mut (txrx_stats))) as *mut hdd_fw_txrx_stats), (*(stats)).peer_stats_info_ext);
    ((*(hdd_stats)).class_a_stat).tx_rate_version = ((txrx_stats).tx_rate).version;
    ((*(hdd_stats)).class_a_stat).is_tx_rate_version_checked = (((1 as i32)) as u8);
    if (!((((txrx_stats).tx_rate).version) != 0)) {
        wlan_cfg80211_mc_cp_stats_free_stats_event(stats);
        return;
    }
    if (!(hdd_is_legacy_connection(link_info))) {
        if ((((((txrx_stats).tx_rate).rate) >= ((((6500 as i32)) as u32)))) && (((((((txrx_stats).tx_rate).mode) as i32)) >= ((2 as i32))))) {
            ((*(hdd_stats)).class_a_stat).tx_rate = { let __a: u32 = ((txrx_stats).tx_rate).rate; let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            ((*(hdd_stats)).class_a_stat).tx_preamble = ((txrx_stats).tx_rate).mode;
            ((*(hdd_stats)).class_a_stat).tx_bw = ((txrx_stats).tx_rate).bw;
            ((*(hdd_stats)).class_a_stat).tx_nss = ((txrx_stats).tx_rate).nss;
            ((*(hdd_stats)).class_a_stat).tx_mcs_index = ((((txrx_stats).tx_rate).mcs) as u32);
            ((*(hdd_stats)).class_a_stat).tx_gi = ((txrx_stats).tx_rate).gi;
            ((*(hdd_stats)).class_a_stat).tx_dcm = ((txrx_stats).tx_rate).dcm;
            ((*(hdd_stats)).class_a_stat).tx_mcs_rate_flags = ((txrx_stats).tx_rate).rate_flags;
        } else {
            if ((((txrx_stats).tx_rate).rate) < ((((6500 as i32)) as u32))) {
                ((*(hdd_stats)).class_a_stat).tx_rate = { let __a: u32 = ((txrx_stats).tx_rate).rate; let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                ((*(hdd_stats)).class_a_stat).tx_preamble = ((txrx_stats).tx_rate).mode;
            }
        }
    } else {
        ((*(hdd_stats)).class_a_stat).tx_rate = { let __a: u32 = ((txrx_stats).tx_rate).rate; let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        ((*(hdd_stats)).class_a_stat).tx_preamble = ((txrx_stats).tx_rate).mode;
    }
    wlan_cfg80211_mc_cp_stats_free_stats_event(stats);
}

// source line 8552
unsafe extern "C" fn wlan_hdd_get_sta_stats(mut link_info: *mut wlan_hdd_link_info, mut mac: *const u8, mut sinfo: *mut station_info) -> i32 {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut link_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rcpi_value: i32 = 0 as i32;
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((50 as i32)) as u16), (*(link_info)).vdev_id, (0 as u32));
    if (((((*(link_info)).vdev_id) as i32)) == ((255 as i32))) {
        wlan_hdd_update_sinfo(sinfo, link_info);
        wlan_hdd_fill_send_get_sta_ucast_stats(link_info, mac, sinfo);
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Sending Cached stats for standby link\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (!(hdd_cm_is_vdev_associated(link_info))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Not associated\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if hdd_is_roam_sync_in_progress(hdd_ctx, (*(link_info)).vdev_id) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Roam sync is in progress, cannot continue with this request\0".as_ptr()) as *const u8));
        (*(sinfo)).signal = (*(link_info)).rssi;
        { let __lp = ((&raw mut (*(sinfo)).filled)) as *mut u64; let __old = *__lp; let __nv = (__old | ((128 as u64))); *__lp = __nv; __nv };
        return (0 as i32);
    }
    if (*(hdd_ctx)).rcpi_enabled {
        wlan_hdd_get_rcpi(adapter, ((mac) as *mut u8), (((&raw mut (rcpi_value))) as *mut i32), (((1 as i32)) as u32));
    }
    wlan_hdd_get_station_stats(link_info);
    wlan_hdd_get_peer_rx_rate_stats(link_info);
    if (!(pmo_tgt_is_target_suspended((*(hdd_ctx)).psoc))) {
        wlan_hdd_get_sta_tx_rate_stats(link_info);
    }
    wlan_hdd_update_rssi(link_info, sinfo);
    hdd_lpass_notify_connect(link_info);
    if (wlan_hdd_update_rate_info(link_info, sinfo)) != 0 {
        return (0 as i32);
    }
    hdd_fill_fcs_and_mpdu_count(link_info, sinfo);
    hdd_wlan_fill_per_chain_rssi_stats(sinfo, link_info);
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    link_mac = (((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending station stats for link %pM\0".as_ptr()) as *const u8), link_mac);
    wlan_hdd_copy_sinfo_to_link_info(link_info, sinfo);
    wlan_hdd_fill_send_get_sta_ucast_stats(link_info, mac, sinfo);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 8641
unsafe extern "C" fn wlan_hdd_update_mlo_rate_info(mut hdd_sinfo: *mut wlan_hdd_station_stats_info, mut sinfo: *mut station_info) {
    let mut i: u8 = 0 as u8;
    (*(hdd_sinfo)).signal = (*(sinfo)).signal;
    (*(hdd_sinfo)).signal_avg = (*(sinfo)).signal_avg;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(hdd_sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(sinfo)).chain_signal_avg)) as *mut i8)).wrapping_offset((i) as isize));
        }
    }
    qdf_mem_copy((((((&raw mut (*(hdd_sinfo)).txrate)) as *mut rate_info)) as *mut core::ffi::c_void), (((((&raw mut (*(sinfo)).txrate)) as *mut rate_info)) as *const core::ffi::c_void), (((14u64)) as u32));
    qdf_mem_copy((((((&raw mut (*(hdd_sinfo)).rxrate)) as *mut rate_info)) as *mut core::ffi::c_void), (((((&raw mut (*(sinfo)).rxrate)) as *mut rate_info)) as *const core::ffi::c_void), (((14u64)) as u32));
    (*(hdd_sinfo)).filled = (*(sinfo)).filled;
}

// source line 8668
unsafe extern "C" fn wlan_hdd_update_mlo_sinfo(mut link_info: *mut wlan_hdd_link_info, mut hdd_sinfo: *mut wlan_hdd_station_stats_info, mut sinfo: *mut station_info) {
    let mut sta_ctx: *mut hdd_station_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    if (!((*(link_info)).is_mlo_vdev_active)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id[%d] is inactive\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
    }
    if (((((*(sinfo)).signal) as i32)) > ((((*(hdd_sinfo)).signal) as i32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Updating rates for link_id %d\0".as_ptr()) as *const u8), ((*(sta_ctx)).conn_info).ieee_link_id);
        wlan_hdd_update_mlo_rate_info(hdd_sinfo, sinfo);
    }
    { let __lp = ((&raw mut (*(hdd_sinfo)).rx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).rx_bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).tx_bytes); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).rx_packets)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).rx_packets); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).tx_packets)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).tx_packets); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).tx_retries)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).tx_retries); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).tx_failed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).tx_failed); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).rx_mpdu_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).rx_mpdu_count); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(hdd_sinfo)).fcs_err_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(sinfo)).fcs_err_count); *__lp = __nv; __nv };
}

// source line 8749
unsafe extern "C" fn wlan_hdd_get_mlo_sta_stats(mut adapter: *mut hdd_adapter, mut mac: *const u8, mut sinfo: *mut station_info) -> i32 {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut hdd_sinfo: wlan_hdd_station_stats_info = { let mut __init: wlan_hdd_station_stats_info = core::mem::zeroed();
__init.signal = (0 as i8);
__init };
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut link_sinfo: station_info = { let mut __init: station_info = core::mem::zeroed();
__init.filled = (0 as u64);
__init };
    (hdd_sinfo).signal = ((((128 as i32)).wrapping_neg()) as i8);
    (link_sinfo).signal = ((((128 as i32)).wrapping_neg()) as i8);
    {
        link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old }; }
            if !((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64)))))) { break '__kf_loop_1; }
            sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
            if ((((*(sta_ctx)).conn_info).ieee_link_id) == ((255 as i32))) {
                continue '__kf_loop_1;
            }
            qdf_mem_zero((((((&raw mut (link_sinfo))) as *mut station_info)) as *mut core::ffi::c_void), (((376u64)) as u32));
            (link_sinfo).signal = ((((128 as i32)).wrapping_neg()) as i8);
            wlan_hdd_get_sta_stats(link_info, mac, (((&raw mut (link_sinfo))) as *mut station_info));
            wlan_hdd_update_mlo_sinfo(link_info, (((&raw mut (hdd_sinfo))) as *mut wlan_hdd_station_stats_info), (((&raw mut (link_sinfo))) as *mut station_info));
        }
    }
    wlan_hdd_copy_hdd_stats_to_sinfo(sinfo, (((&raw mut (hdd_sinfo))) as *mut wlan_hdd_station_stats_info));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending aggregated mlo station stats\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 8797
unsafe extern "C" fn wlan_is_mlo_aggregated_stats_allowed(mut adapter: *mut hdd_adapter, mut mac: *const u8) -> bool {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut is_mld_req: bool = ((0 as i32)) != 0;
    let mut per_link_stats_cap: bool = ((0 as i32)) != 0;
    let mut peer_mld_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hdd_ctx\0".as_ptr()) as *const u8), ((b"wlan_is_mlo_aggregated_stats_allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    status = wlan_hdd_get_bss_peer_mld_mac((*(adapter)).deflink, (((&raw mut (peer_mld_mac))) as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo_vdev_stats: failed to get bss peer mld mac\0".as_ptr()) as *const u8), ((b"wlan_is_mlo_aggregated_stats_allowed\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    is_mld_req = qdf_is_macaddr_equal((((((&raw mut (peer_mld_mac))) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((((mac) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    per_link_stats_cap = wlan_hdd_is_per_link_stats_supported(hdd_ctx);
    if (((((is_mld_req) as i32)) != 0) && ((((per_link_stats_cap) as i32)) != 0)) {
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Fetching Aggregated station stats\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 8838
unsafe extern "C" fn wlan_hdd_send_mlo_station_stats(mut adapter: *mut hdd_adapter, mut hdd_ctx: *mut hdd_context, mut mac: *const u8, mut sinfo: *mut station_info) -> i32 {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(wlan_hdd_is_mlo_connection((*(adapter)).deflink))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Fetching station stats for legacy connection\0".as_ptr()) as *const u8));
        return wlan_hdd_get_sta_stats((*(adapter)).deflink, mac, sinfo);
    }
    link_info = hdd_get_link_info_by_bssid(hdd_ctx, mac);
    if (!(!(link_info).is_null())) {
        if wlan_is_mlo_aggregated_stats_allowed(adapter, mac) {
            return wlan_hdd_get_mlo_sta_stats(adapter, mac, sinfo);
        }
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Invalid bssid\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return wlan_hdd_get_sta_stats(link_info, mac, sinfo);
}

// source line 8870
unsafe extern "C" fn __wlan_hdd_cfg80211_get_station(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut mac: *const u8, mut sinfo: *mut station_info) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut stainfo: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut get_peer_info_enable: bool = false;
    let mut qdf_status: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (*(adapter)).deflink;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_station\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_get_station\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"__wlan_hdd_cfg80211_get_station\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Stats request on MAC: %pM\0".as_ptr()) as *const u8), mac);
    if (((!(!(mac).is_null()))) || ((((qdf_is_macaddr_zero(((((mac) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC addr\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_station\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))) {
        qdf_status = ucfg_mlme_get_sap_get_peer_info((*(hdd_ctx)).psoc, (((&raw mut (get_peer_info_enable))) as *mut bool));
        if ((((qdf_status) == ((0 as u32)))) && ((((get_peer_info_enable) as i32)) != 0)) {
            stainfo = hdd_get_sta_info_by_mac((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), mac, (((11 as i32)) as u32), (((3 as i32)) as u32));
            if (!(!(stainfo).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Peer %pM not found\0".as_ptr()) as *const u8), mac);
                return ((22 as i32)).wrapping_neg();
            }
            errno = wlan_hdd_get_station_remote(wiphy, dev, stainfo, mac, sinfo);
            hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((11 as i32)) as u32));
            if (!((errno) != 0)) {
                return (0 as i32);
            }
        }
        return wlan_hdd_get_sap_stats(link_info, sinfo);
    }
    return wlan_hdd_send_mlo_station_stats(adapter, hdd_ctx, mac, sinfo);
}

// source line 8949
unsafe extern "C" fn _wlan_hdd_cfg80211_get_station(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut mac: *const u8, mut sinfo: *mut station_info) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut errno: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"_wlan_hdd_cfg80211_get_station\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    if wlan_hdd_is_link_switch_in_progress((*(adapter)).deflink) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Link Switch in progress, can't process request\0".as_ptr()) as *const u8));
        return ((16 as i32)).wrapping_neg();
    }
    status = wlan_hdd_stats_request_needed(adapter);
    if (((0 as u32)) != (status)) {
        if ((status) == ((((6 as i32)) as u32))) {
            get_station_fw_request_needed = ((0 as i32)) != 0;
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    if get_station_fw_request_needed {
        errno = wlan_hdd_qmi_get_sync_resume();
        if (errno) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qmi sync resume failed: %d\0".as_ptr()) as *const u8), ((b"_wlan_hdd_cfg80211_get_station\0".as_ptr()) as *const u8), errno);
            return errno;
        }
    }
    errno = __wlan_hdd_cfg80211_get_station(wiphy, dev, mac, sinfo);
    if get_station_fw_request_needed {
        wlan_hdd_qmi_put_suspend();
    }
    get_station_fw_request_needed = ((1 as i32)) != 0;
    return errno;
}

// source line 9004
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_get_station(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut mac: *const u8, mut sinfo: *mut station_info) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    '__lbl_end: {
        errno = __osif_vdev_sync_wdev_op_start(wdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_get_station\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            return errno;
        }
        dev = hdd_wdev_get_netdev(wdev);
        if (!(!(dev).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get netdev from wdev\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_get_station\0".as_ptr()) as *const u8));
            errno = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        errno = _wlan_hdd_cfg80211_get_station(wiphy, dev, mac, sinfo);
    } // label: end
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_get_station\0".as_ptr()) as *const u8));
    return errno;
    0 as i32
}

// source line 9069
unsafe extern "C" fn __wlan_hdd_cfg80211_dump_station(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut idx: i32, mut mac: *mut u8, mut sinfo: *mut station_info) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut stainfo: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut get_peer_info_enable: bool = false;
    let mut qdf_status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"idx: %d\0".as_ptr()) as *const u8), idx);
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_dump_station\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_dump_station\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_dump_station\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if wlan_hdd_is_link_switch_in_progress((*(adapter)).deflink) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Link Switch in progress, can't process request\0".as_ptr()) as *const u8));
        return ((16 as i32)).wrapping_neg();
    }
    if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))) {
        qdf_status = ucfg_mlme_get_sap_get_peer_info((*(hdd_ctx)).psoc, (((&raw mut (get_peer_info_enable))) as *mut bool));
        if ((((qdf_status) == ((0 as u32)))) && ((((get_peer_info_enable) as i32)) != 0)) {
            stainfo = hdd_get_sta_info_by_id((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), idx, (((31 as i32)) as u32));
            if (!(!(stainfo).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer idx %d NOT FOUND\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_dump_station\0".as_ptr()) as *const u8), idx);
                return ((2 as i32)).wrapping_neg();
            }
            qdf_mem_copy(((mac) as *mut core::ffi::c_void), (((((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut [u8; 6])) as *const core::ffi::c_void), (((6 as i32)) as u32));
            errno = wlan_hdd_get_station_remote(wiphy, dev, stainfo, ((mac) as *const u8), sinfo);
            hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((31 as i32)) as u32));
        } else {
            errno = ((22 as i32)).wrapping_neg();
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap get peer info disabled!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_dump_station\0".as_ptr()) as *const u8));
        }
    } else {
        if ((idx) != ((0 as i32))) {
            return ((2 as i32)).wrapping_neg();
        }
        qdf_mem_copy(((mac) as *mut core::ffi::c_void), (((*(dev)).dev_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        if (((((wlan_hdd_is_mlo_connection((*(adapter)).deflink)) as i32)) != 0) && ((((wlan_hdd_is_per_link_stats_supported(hdd_ctx)) as i32)) != 0)) {
            return wlan_hdd_get_mlo_sta_stats(adapter, ((mac) as *const u8), sinfo);
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending Assoc Link stats\0".as_ptr()) as *const u8));
        errno = wlan_hdd_get_sta_stats((*(adapter)).deflink, ((mac) as *const u8), sinfo);
    }
    return errno;
}

// source line 9155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_dump_station(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut idx: i32, mut mac: *mut u8, mut sinfo: *mut station_info) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    '__lbl_end: {
        errno = __osif_vdev_sync_wdev_op_start(wdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_dump_station\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            return errno;
        }
        errno = wlan_hdd_qmi_get_sync_resume();
        if (errno) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qmi sync resume failed: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_dump_station\0".as_ptr()) as *const u8), errno);
            break '__lbl_end;
        }
        dev = hdd_wdev_get_netdev(wdev);
        if (!(!(dev).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get netdev from wdev\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_dump_station\0".as_ptr()) as *const u8));
            errno = ((22 as i32)).wrapping_neg();
            wlan_hdd_qmi_put_suspend();
            break '__lbl_end;
        }
        errno = __wlan_hdd_cfg80211_dump_station(wiphy, dev, idx, mac, sinfo);
        wlan_hdd_qmi_put_suspend();
    } // label: end
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_dump_station\0".as_ptr()) as *const u8));
    return errno;
    0 as i32
}

// source line 9239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_stats(mut dev: *mut net_device) -> *mut net_device_stats {
    return ucfg_dp_get_dev_stats(dev);
}

// source line 9248
unsafe extern "C" fn wlan_fill_survey_result(mut survey: *mut survey_info, mut opfreq: i32, mut chan_info: *mut scan_chan_info, mut channels: *mut ieee80211_channel) -> bool {
    if (((*(channels)).center_freq) != ((((((*(chan_info)).freq) as u16)) as u32))) {
        return ((0 as i32)) != 0;
    }
    (*(survey)).channel = channels;
    (*(survey)).noise = (((*(chan_info)).noise_floor) as i8);
    (*(survey)).filled = (0 as u32);
    if (!(is_noise_floor_invalid((*(chan_info)).noise_floor))) {
        { let __lp = ((&raw mut (*(survey)).filled)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((opfreq) as u32)) == ((*(chan_info)).freq)) {
        { let __lp = ((&raw mut (*(survey)).filled)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    (*(survey)).time = (((*(chan_info)).cycle_count) as u64);
    (*(survey)).time_busy = (((*(chan_info)).rx_clear_count) as u64);
    (*(survey)).time_tx = (((*(chan_info)).tx_frame_count) as u64);
    { let __lp = ((&raw mut (*(survey)).filled)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((76 as i32)) as u32))); *__lp = __nv; __nv };
    return ((1 as i32)) != 0;
}

// source line 9303
unsafe extern "C" fn wlan_hdd_update_survey_info(mut wiphy: *mut wiphy, mut adapter: *mut hdd_adapter, mut survey: *mut survey_info, mut idx: i32) -> bool {
    let mut filled: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    let mut opfreq: u32 = (0 as u32);
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    sme_get_operation_channel((*(hdd_ctx)).mac_handle, (((&raw mut (opfreq))) as *mut u32), (*((*(adapter)).deflink)).vdev_id);
    mutex_lock((((&raw mut (*(hdd_ctx)).chan_info_lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < ((6 as i32)))) && ((!(filled))))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) < ((*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((i) as isize)))).n_channels))) && ((!(filled))))) { break '__kf_loop_2; }
                    let mut band: *mut ieee80211_supported_band = (*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((i) as isize));
                    filled = wlan_fill_survey_result(survey, ((opfreq) as i32), (((((*(hdd_ctx)).chan_info).wrapping_offset((idx) as isize))) as *mut scan_chan_info), (((((*(band)).channels).wrapping_offset((j) as isize))) as *mut ieee80211_channel));
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(hdd_ctx)).chan_info_lock)) as *mut mutex));
    return filled;
}

// source line 9344
unsafe extern "C" fn __wlan_hdd_cfg80211_dump_survey(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut idx: i32, mut survey: *mut survey_info) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: i32 = 0 as i32;
    let mut filled: bool = ((0 as i32)) != 0;
    if ((idx) > ((101 as i32))) {
        return ((2 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_dump_survey\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (status)) {
        return status;
    }
    if (!(!((*(hdd_ctx)).chan_info).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"chan_info is NULL\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_dump_survey\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(ucfg_scan_is_snr_monitor_enabled((*(hdd_ctx)).psoc))) {
        return ((64 as i32)).wrapping_neg();
    }
    if hdd_cm_is_vdev_roaming((*(adapter)).deflink) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Roaming in progress, hence return\0".as_ptr()) as *const u8));
        return ((64 as i32)).wrapping_neg();
    }
    filled = wlan_hdd_update_survey_info(wiphy, adapter, survey, idx);
    if (!(filled)) {
        return ((2 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 9396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_dump_survey(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut idx: i32, mut survey: *mut survey_info) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_dump_survey\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_dump_survey(wiphy, dev, idx, survey);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_dump_survey\0".as_ptr()) as *const u8));
    return errno;
}

// source line 9420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_display_hif_stats() {
    let mut hif_ctx: *mut core::ffi::c_void = __cds_get_context((((61 as i32)) as u32), ((b"hdd_display_hif_stats\0".as_ptr()) as *const u8));
    if (!(!(hif_ctx).is_null())) {
        return;
    }
    hif_display_stats(((hif_ctx) as *mut hif_opaque_softc));
}

// source line 9435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_clear_hif_stats() {
    let mut hif_ctx: *mut core::ffi::c_void = __cds_get_context((((61 as i32)) as u32), ((b"hdd_clear_hif_stats\0".as_ptr()) as *const u8));
    if (!(!(hif_ctx).is_null())) {
        return;
    }
    hif_clear_stats(((hif_ctx) as *mut hif_opaque_softc));
}

// source line 9454
unsafe extern "C" fn hdd_is_rcpi_applicable(mut adapter: *mut hdd_adapter, mut mac_addr: *mut qdf_mac_addr, mut rcpi_value: *mut i32, mut reassoc: *mut bool) -> bool {
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    if (((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))) {
        hdd_sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
        if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
            return ((0 as i32)) != 0;
        }
        if hdd_cm_is_vdev_roaming((*(adapter)).deflink) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Roaming in progress, return cached RCPI\0".as_ptr()) as *const u8));
            if (!((qdf_mem_cmp((((((&raw mut ((*(adapter)).rcpi).mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (6u64))) != 0)) {
                (*(rcpi_value)) = ((*(adapter)).rcpi).rcpi;
                (*(reassoc)) = ((1 as i32)) != 0;
                return ((1 as i32)) != 0;
            }
            return ((0 as i32)) != 0;
        }
        if (qdf_mem_cmp(((mac_addr) as *const core::ffi::c_void), (((((&raw mut ((*(hdd_sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (6u64))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac addr is different from bssid connected\0".as_ptr()) as *const u8), ((b"hdd_is_rcpi_applicable\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
    } else {
        if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))) {
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid rcpi request, softap not started\0".as_ptr()) as *const u8), ((b"hdd_is_rcpi_applicable\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            if (!(hdd_is_peer_associated(adapter, mac_addr))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid peer mac-addr: not associated\0".as_ptr()) as *const u8), ((b"hdd_is_rcpi_applicable\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid rcpi request\0".as_ptr()) as *const u8), ((b"hdd_is_rcpi_applicable\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
    }
    (*(reassoc)) = ((0 as i32)) != 0;
    return ((1 as i32)) != 0;
}

// source line 9515
unsafe extern "C" fn wlan_hdd_get_rcpi_cb(mut context: *mut core::ffi::c_void, mut mac_addr: qdf_mac_addr, mut rcpi: i32, mut status: u32) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut rcpi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rcpi_info);
    if (!(!(context).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No rcpi context\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_rcpi_cb\0".as_ptr()) as *const u8));
        return;
    }
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete RCPI request\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_rcpi_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut rcpi_info);
    (*(r#priv)).mac_addr = mac_addr;
    if (!((((0 as u32)) == (status)))) {
        (*(r#priv)).rcpi = (0 as i32);
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in computing RCPI\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_rcpi_cb\0".as_ptr()) as *const u8));
    } else {
        (*(r#priv)).rcpi = rcpi;
    }
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 9555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_rcpi(mut adapter: *mut hdd_adapter, mut mac: *mut u8, mut rcpi_value: *mut i32, mut measurement_type: u32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut qdf_status: u32 = 0 as u32;
    let mut rcpi_req: *mut sme_rcpi_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_rcpi_req);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut r#priv: *mut rcpi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rcpi_info);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut reassoc: bool = false;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((12u64)) as u32);
__init.timeout_ms = (((500 as i32)) as u32);
__init } };
    '__lbl_out: {
        status = (0 as i32);
        ret = (0 as i32);
        qdf_status = (0 as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        (*(rcpi_value)) = (0 as i32);
        if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_rcpi\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: adapter context is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_rcpi\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        status = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_get_rcpi\0".as_ptr()) as *const u8));
        if (status) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (!((*(hdd_ctx)).rcpi_enabled)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"RCPI not supported\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(mac).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: RCPI peer mac-addr is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_rcpi\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        qdf_mem_copy((((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
        if (!(hdd_is_rcpi_applicable(adapter, (((&raw mut (mac_addr))) as *mut qdf_mac_addr), rcpi_value, (((&raw mut (reassoc))) as *mut bool)))) {
            return ((22 as i32)).wrapping_neg();
        }
        if reassoc {
            return (0 as i32);
        }
        rcpi_req = ((__qdf_mem_malloc((32u64), ((b"wlan_hdd_get_rcpi\0".as_ptr()) as *const u8), (((9611 as i32)) as u32))) as *mut sme_rcpi_req);
        if (!(!(rcpi_req).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_rcpi\0".as_ptr()) as *const u8));
            __qdf_mem_free(((rcpi_req) as *mut core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        cookie = osif_request_cookie(request);
        (*(rcpi_req)).mac_addr = mac_addr;
        (*(rcpi_req)).session_id = (((*((*(adapter)).deflink)).vdev_id) as u32);
        (*(rcpi_req)).measurement_type = measurement_type;
        (*(rcpi_req)).rcpi_callback = Some(wlan_hdd_get_rcpi_cb);
        (*(rcpi_req)).rcpi_context = cookie;
        qdf_status = sme_get_rcpi((*(hdd_ctx)).mac_handle, rcpi_req);
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve RCPI\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_rcpi\0".as_ptr()) as *const u8));
            status = qdf_status_to_os_return(qdf_status);
            break '__lbl_out;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SME timed out while retrieving RCPI\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_rcpi\0".as_ptr()) as *const u8));
            status = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        r#priv = ((osif_request_priv(request)) as *mut rcpi_info);
        ((*(adapter)).rcpi).mac_addr = (*(r#priv)).mac_addr;
        ((*(adapter)).rcpi).rcpi = (*(r#priv)).rcpi;
        if (qdf_mem_cmp((((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((((&raw mut (*(r#priv)).mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (6u64))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mis match of mac addr from call-back\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_rcpi\0".as_ptr()) as *const u8));
            status = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        (*(rcpi_value)) = ((*(adapter)).rcpi).rcpi;
        __qdf_trace_noop((((51 as i32)) as u32), ((b"RCPI = %d\0".as_ptr()) as *const u8), (*(rcpi_value)));
    } // label: out
    __qdf_mem_free(((rcpi_req) as *mut core::ffi::c_void));
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as i32
}

// source line 9665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_mib_stats(mut adapter: *mut hdd_adapter) -> u32 {
    let mut ret: i32 = (0 as i32);
    let mut stats: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid context, adapter\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_mib_stats\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((81 as i32)) as u32), ((b"wlan_hdd_get_mib_stats\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((5 as i32)) as u32);
    }
    stats = wlan_cfg80211_mc_cp_stats_get_mib_stats(vdev, (((&raw mut (ret))) as *mut i32));
    __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_get_mib_stats\0".as_ptr()) as *const u8));
    if (((ret) != 0) || ((!(!(stats).is_null())))) {
        wlan_cfg80211_mc_cp_stats_free_stats_event(stats);
        return ((ret) as u32);
    }
    hdd_debugfs_process_mib_stats(adapter, stats);
    wlan_cfg80211_mc_cp_stats_free_stats_event(stats);
    return ((ret) as u32);
}

// source line 9695
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_rssi(mut link_info: *mut wlan_hdd_link_info, mut rssi_value: *mut i8) -> u32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut rssi_info: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((((cds_is_driver_recovering()) as i32)) != 0) || ((((cds_is_driver_in_bad_state()) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Recovery in Progress. State: 0x%x Ignore!!!\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_rssi\0".as_ptr()) as *const u8), cds_get_driver_state());
        (*(rssi_value)) = (*(link_info)).rssi;
        return (0 as u32);
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    if (!(hdd_cm_is_vdev_associated(link_info))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Not associated!, rssi on disconnect %d\0".as_ptr()) as *const u8), (*(link_info)).rssi_on_disconnect);
        (*(rssi_value)) = (((*(link_info)).rssi_on_disconnect) as i8);
        return (0 as u32);
    }
    if hdd_cm_is_vdev_roaming(link_info) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Roaming in progress, return cached RSSI\0".as_ptr()) as *const u8));
        (*(rssi_value)) = (*(link_info)).rssi;
        return (0 as u32);
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((81 as i32)) as u32), ((b"wlan_hdd_get_rssi\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        (*(rssi_value)) = (*(link_info)).rssi;
        return (0 as u32);
    }
    rssi_info = wlan_cfg80211_mc_cp_stats_get_peer_rssi(vdev, (((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8), (((&raw mut (ret))) as *mut i32));
    __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_get_rssi\0".as_ptr()) as *const u8));
    if (((ret) != 0) || ((!(!(rssi_info).is_null())))) {
        wlan_cfg80211_mc_cp_stats_free_stats_event(rssi_info);
        return ((ret) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rssi_info)).num_peer_stats))) { break '__kf_loop_1; }
            if (!((qdf_mem_cmp((((((&raw mut ((*((*(rssi_info)).peer_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (((*(sta_ctx)).conn_info).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                (*(rssi_value)) = ((*((*(rssi_info)).peer_stats).wrapping_offset((i) as isize))).peer_rssi;
                __qdf_trace_noop((((51 as i32)) as u32), ((b"RSSI = %d\0".as_ptr()) as *const u8), (((*(rssi_value))) as i32));
                wlan_cfg80211_mc_cp_stats_free_stats_event(rssi_info);
                return (0 as u32);
            }
        }
    }
    wlan_cfg80211_mc_cp_stats_free_stats_event(rssi_info);
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bss peer not present in returned result\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_rssi\0".as_ptr()) as *const u8));
    return (((5 as i32)) as u32);
}

// source line 9769
unsafe extern "C" fn hdd_get_snr_cb(mut snr: i8, mut context: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut snr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snr_priv);
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_get_snr_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut snr_priv);
    (*(r#priv)).snr = snr;
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 9787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_snr(mut link_info: *mut wlan_hdd_link_info, mut snr: *mut i8) -> u32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut snr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snr_priv);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((1u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_get_snr\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return (((5 as i32)) as u32);
    }
    sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_snr\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    cookie = osif_request_cookie(request);
    status = sme_get_snr((*(hdd_ctx)).mac_handle, Some(hdd_get_snr_cb), ((*(sta_ctx)).conn_info).bssid, cookie);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve RSSI\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_snr\0".as_ptr()) as *const u8));
    } else {
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SME timed out while retrieving SNR\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_snr\0".as_ptr()) as *const u8));
        } else {
            r#priv = ((osif_request_priv(request)) as *mut snr_priv);
            (*(link_info)).snr = (((*(r#priv)).snr) as u8);
        }
    }
    osif_request_put(request);
    (*(snr)) = (((*(link_info)).snr) as i8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 9851
unsafe extern "C" fn hdd_get_link_speed_cb(mut linkspeed_info: *mut link_speed_info, mut context: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut linkspeed_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut linkspeed_priv);
    if (!(!(linkspeed_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL linkspeed\0".as_ptr()) as *const u8), ((b"hdd_get_link_speed_cb\0".as_ptr()) as *const u8));
        return;
    }
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_get_link_speed_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut linkspeed_priv);
    (*(r#priv)).linkspeed_info = (*(linkspeed_info));
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 9873
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_linkspeed_for_peermac(mut link_info: *mut wlan_hdd_link_info, mut mac_address: *mut qdf_mac_addr, mut linkspeed: *mut u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut linkspeed_info: *mut link_speed_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut link_speed_info);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut linkspeed_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut linkspeed_priv);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((12u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    '__lbl_return_cached_value: {
        '__lbl_cleanup: {
            adapter = (*(link_info)).adapter;
            if (!(!(linkspeed).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL argument\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_linkspeed_for_peermac\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
            if (!(!(request).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_linkspeed_for_peermac\0".as_ptr()) as *const u8));
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_return_cached_value;
            }
            cookie = osif_request_cookie(request);
            r#priv = ((osif_request_priv(request)) as *mut linkspeed_priv);
            linkspeed_info = (((&raw mut (*(r#priv)).linkspeed_info)) as *mut link_speed_info);
            qdf_copy_macaddr((((&raw mut (*(linkspeed_info)).peer_macaddr)) as *mut qdf_mac_addr), ((mac_address) as *const qdf_mac_addr));
            status = sme_get_link_speed((*((*(adapter)).hdd_ctx)).mac_handle, linkspeed_info, cookie, Some(hdd_get_link_speed_cb));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve statistics for link speed\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_linkspeed_for_peermac\0".as_ptr()) as *const u8));
                ret = qdf_status_to_os_return(status);
                break '__lbl_cleanup;
            }
            ret = osif_request_wait_for_response(request);
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SME timed out while retrieving link speed\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_linkspeed_for_peermac\0".as_ptr()) as *const u8));
                break '__lbl_cleanup;
            }
            (*(link_info)).estimated_linkspeed = (*(linkspeed_info)).estLinkSpeed;
        } // label: cleanup
        osif_request_put(request);
    } // label: return_cached_value
    (*(linkspeed)) = (*(link_info)).estimated_linkspeed;
    return ret;
    0 as i32
}

// source line 9936
unsafe extern "C" fn wlan_hdd_get_per_link_speed(mut link_info: *mut wlan_hdd_link_info) -> u32 {
    let mut link_speed: u32 = 0 as u32;
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    if (!(hdd_cm_is_vdev_associated(link_info))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Not connected\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_copy_macaddr((((&raw mut (bssid))) as *mut qdf_mac_addr), (((((&raw mut ((((*(link_info)).session).station).conn_info).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    if (wlan_hdd_get_linkspeed_for_peermac(link_info, (((&raw mut (bssid))) as *mut qdf_mac_addr), (((&raw mut (link_speed))) as *mut u32))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve SME linkspeed\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_per_link_speed\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"linkspeed = %d\0".as_ptr()) as *const u8), link_speed);
    return link_speed;
}

// source line 9990
unsafe extern "C" fn wlan_hdd_get_mlo_link_speed(mut adapter: *mut hdd_adapter) -> u32 {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut link_speed: u32 = (0 as u32);
    let mut per_speed: u32 = 0 as u32;
    {
        { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
            if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
            per_speed = wlan_hdd_get_per_link_speed(link_info);
            { let __old = link_speed; let __nv = __old.wrapping_add(per_speed); link_speed = __nv; __nv };
            __qdf_trace_noop((((51 as i32)) as u32), ((b"per_speed=%d, link_speed=%d\0".as_ptr()) as *const u8), per_speed, link_speed);
        }
    }
    return link_speed;
}

// source line 10016
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_link_speed(mut link_info: *mut wlan_hdd_link_info, mut link_speed: *mut u32) -> i32 {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hddctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut ret: i32 = __wlan_hdd_validate_context(hddctx, ((b"wlan_hdd_get_link_speed\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (((((*(adapter)).device_mode) != ((((2 as i32)) as u32)))) && ((((*(adapter)).device_mode) != ((0 as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link Speed is not allowed in Device mode %s(%d)\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_link_speed\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
        return ((524 as i32)).wrapping_neg();
    }
    if wlan_hdd_is_mlo_connection(link_info) {
        (*(link_speed)) = wlan_hdd_get_mlo_link_speed(adapter);
    } else {
        (*(link_speed)) = wlan_hdd_get_per_link_speed(link_info);
    }
    (*(link_speed)) = { let __a: u32 = (*(link_speed)); let __b: u32 = (((500 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    return (0 as i32);
}

// source line 10046
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_sap_go_peer_linkspeed(mut link_info: *mut wlan_hdd_link_info, mut link_speed: *mut u32, mut command: *mut u8, mut command_len: u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut mac_address: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut macaddr_string: [u8; 19] = core::mem::zeroed::<[u8; 19]>();
    let mut value: *mut u8 = command;
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut tmp: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    value = (value).wrapping_offset((((command_len) as i32)) as isize);
    ret = sscanf(((value) as *const u8), ((b"%17s\0".as_ptr()) as *const u8), (((&raw mut (macaddr_string))) as *mut u8));
    if ((ret) != ((1 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*((((&raw mut (macaddr_string))) as *mut u8)).wrapping_offset(((17 as i32)) as isize)) = (0 as u8);
    if (!(mac_pton((((((&raw mut (macaddr_string))) as *mut u8)) as *const u8), (((&raw mut (mac_address).bytes)) as *mut u8)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: String to Hex conversion Failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_sap_go_peer_linkspeed\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_get_sap_go_peer_linkspeed\0".as_ptr()) as *const u8)); hdd_get_front_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info)) }; (if !(sta_info).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, ((0 as i32)) != 0, (((23 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((23 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"wlan_hdd_get_sap_go_peer_linkspeed\0".as_ptr()) as *const u8)); { let __v: *mut hdd_station_info = tmp; sta_info = __v; __v } }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((23 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) }; }
            if !(!(sta_info).is_null()) { break '__kf_loop_1; }
            if (!(qdf_is_macaddr_broadcast((((((&raw mut (*(sta_info)).sta_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
                if qdf_is_macaddr_equal((((((&raw mut (mac_address))) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(sta_info)).sta_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    ret = wlan_hdd_get_linkspeed_for_peermac((*(adapter)).deflink, (((&raw mut (mac_address))) as *mut qdf_mac_addr), link_speed);
                    hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((23 as i32)) as u32));
                    if !(tmp).is_null() {
                        hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (tmp))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((23 as i32)) as u32));
                    }
                    break '__kf_loop_1;
                }
            }
            hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((23 as i32)) as u32));
        }
    }
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve SAP/GO linkspeed\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_sap_go_peer_linkspeed\0".as_ptr()) as *const u8));
        return ret;
    }
    (*(link_speed)) = { let __a: u32 = (*(link_speed)); let __b: u32 = (((500 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    return (0 as i32);
}

// source line 10113
unsafe extern "C" fn wlan_hdd_get_per_peer_stats(mut link_info: *mut wlan_hdd_link_info, mut peer_stats: *mut cdp_peer_stats) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut peer_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_get_per_peer_stats\0".as_ptr()) as *const u8))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hdd_ctx\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_per_peer_stats\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    soc = ((__cds_get_context((((71 as i32)) as u32), ((b"wlan_hdd_get_per_peer_stats\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    peer_mac = (((&raw mut (((((*(link_info)).session).station).conn_info).bssid).bytes)) as *mut u8);
    if (!(wlan_hdd_is_per_link_stats_supported(hdd_ctx))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"mlo per link stats is not supported by FW\0".as_ptr()) as *const u8));
        status = cdp_host_get_peer_stats(soc, (*(link_info)).vdev_id, peer_mac, peer_stats);
        return status;
    }
    status = ucfg_dp_get_per_link_peer_stats(soc, (*(link_info)).vdev_id, peer_mac, peer_stats, (((3 as i32)) as u32), (((1 as i32)) as u8));
    return status;
}

// source line 10143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_peer_rx_rate_stats(mut link_info: *mut wlan_hdd_link_info) {
    let mut peer_stats: *mut cdp_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut hdd_stats: *mut hdd_stats = (((&raw mut (*(link_info)).hdd_stats)) as *mut hdd_stats);
    psoc = (*((*((*(link_info)).adapter)).hdd_ctx)).psoc;
    if (!(ucfg_mlme_stats_is_link_speed_report_actual(psoc))) {
        return;
    }
    peer_stats = ((__qdf_mem_malloc((4032u64), ((b"wlan_hdd_get_peer_rx_rate_stats\0".as_ptr()) as *const u8), (((10154 as i32)) as u32))) as *mut cdp_peer_stats);
    if (!(!(peer_stats).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to malloc peer_stats\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_peer_rx_rate_stats\0".as_ptr()) as *const u8));
        return;
    }
    status = wlan_hdd_get_per_peer_stats(link_info, peer_stats);
    if ((core::hint::unlikely((((0 as u32)) != (status)))) || (core::hint::unlikely(((((*(peer_stats)).rx).last_rx_rate) == ((0 as u32)))))) {
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Failed to get rx rates, rx mcs=%d, status=%d\0".as_ptr()) as *const u8), ((*(hdd_stats)).class_a_stat).rx_mcs_index, status);
        ((*(hdd_stats)).class_a_stat).rx_preamble = (((255 as i32)) as u8);
        __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
        return;
    }
    ((*(hdd_stats)).class_a_stat).rx_rate = { let __a: u32 = ((*(peer_stats)).rx).last_rx_rate; let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    ((*(hdd_stats)).class_a_stat).rx_mcs_index = cdp_rx_stats::__bf_get_mcs_info((((&raw mut (*(peer_stats)).rx)) as *const cdp_rx_stats));
    ((*(hdd_stats)).class_a_stat).rx_nss = ((cdp_rx_stats::__bf_get_nss_info((((&raw mut (*(peer_stats)).rx)) as *const cdp_rx_stats))) as u8);
    ((*(hdd_stats)).class_a_stat).rx_gi = cdp_rx_stats::__bf_get_gi_info((((&raw mut (*(peer_stats)).rx)) as *const cdp_rx_stats));
    ((*(hdd_stats)).class_a_stat).rx_preamble = ((cdp_rx_stats::__bf_get_preamble_info((((&raw mut (*(peer_stats)).rx)) as *const cdp_rx_stats))) as u8);
    ((*(hdd_stats)).class_a_stat).rx_bw = ((cdp_rx_stats::__bf_get_bw_info((((&raw mut (*(peer_stats)).rx)) as *const cdp_rx_stats))) as u8);
    __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
}

// source line 10192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_station_stats(mut link_info: *mut wlan_hdd_link_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut stats: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_out: {
        ret = (0 as i32);
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((81 as i32)) as u32), ((b"wlan_hdd_get_station_stats\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (((!(get_station_fw_request_needed))) || ((((ucfg_mc_cp_stats_is_req_pending(wlan_vdev_get_psoc(vdev), (((1 as i32)) as u32))) as i32)) != 0)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"return cached get_station stats\0".as_ptr()) as *const u8));
            __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_get_station_stats\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        stats = wlan_cfg80211_mc_cp_stats_get_station_stats(vdev, (((&raw mut (ret))) as *mut i32));
        if (((ret) != 0) || ((!(!(stats).is_null())))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_station_stats\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        if (((((((!(!((*(stats)).vdev_summary_stats).is_null()))) || ((!(!((*(stats)).vdev_chain_rssi).is_null()))))) || ((!(!((*(stats)).peer_adv_stats).is_null()))))) || ((!(!((*(stats)).pdev_stats).is_null())))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid:%s%s%s%s\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_station_stats\0".as_ptr()) as *const u8), (if !((*(stats)).vdev_summary_stats).is_null() { ((b"\0".as_ptr()) as *mut u8) } else { ((b" vdev_summary_stats\0".as_ptr()) as *mut u8) }), (if !((*(stats)).vdev_chain_rssi).is_null() { ((b"\0".as_ptr()) as *mut u8) } else { ((b" vdev_chain_rssi\0".as_ptr()) as *mut u8) }), (if !((*(stats)).peer_adv_stats).is_null() { ((b"\0".as_ptr()) as *mut u8) } else { ((b" peer_adv_stats\0".as_ptr()) as *mut u8) }), (if !((*(stats)).pdev_stats).is_null() { ((b"\0".as_ptr()) as *mut u8) } else { ((b" pdev_stats\0".as_ptr()) as *mut u8) }));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        hdd_update_station_stats_cached_timestamp((*(link_info)).adapter);
        hdd_update_link_state_cached_timestamp((*(link_info)).adapter);
        copy_station_stats_to_adapter(link_info, stats);
    } // label: out
    wlan_cfg80211_mc_cp_stats_free_stats_event(stats);
    __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_get_station_stats\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 10238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_big_data_station_stats(mut link_info: *mut wlan_hdd_link_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut big_data_stats: *mut big_data_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut big_data_stats_event);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_out: {
        ret = (0 as i32);
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((81 as i32)) as u32), ((b"wlan_hdd_get_big_data_station_stats\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        big_data_stats = wlan_cfg80211_mc_cp_get_big_data_stats(vdev, (((&raw mut (ret))) as *mut i32));
        if (((ret) != 0) || ((!(!(big_data_stats).is_null())))) {
            break '__lbl_out;
        }
        copy_station_big_data_stats_to_adapter(link_info, big_data_stats);
    } // label: out
    if !(big_data_stats).is_null() {
        wlan_cfg80211_mc_cp_stats_free_big_data_stats_event(big_data_stats);
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_get_big_data_station_stats\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 10277
unsafe extern "C" fn hdd_get_temperature_cb(mut temperature: i32, mut context: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut temperature_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut temperature_priv);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_get_temperature_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut temperature_priv);
    (*(r#priv)).temperature = temperature;
    osif_request_complete(request);
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 10297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_temperature(mut adapter: *mut hdd_adapter, mut temperature: *mut i32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut temperature_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut temperature_priv);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((4u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_temperature\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    if (!((wlan_psoc_nif_fw_ext_cap_get((*((*(adapter)).hdd_ctx)).psoc, (((1024 as i32)) as u32))) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_SERVICE_THERM_THROT service from FW is disable\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_temperature\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_temperature\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    cookie = osif_request_cookie(request);
    status = sme_get_temperature((*((*(adapter)).hdd_ctx)).mac_handle, cookie, Some(hdd_get_temperature_cb));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to retrieve temperature\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_temperature\0".as_ptr()) as *const u8));
    } else {
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SME timed out while retrieving temperature\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_temperature\0".as_ptr()) as *const u8));
        } else {
            r#priv = ((osif_request_priv(request)) as *mut temperature_priv);
            if ((*(r#priv)).temperature) != 0 {
                (*(adapter)).temperature = (*(r#priv)).temperature;
            }
        }
    }
    osif_request_put(request);
    (*(temperature)) = (*(adapter)).temperature;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 10356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_display_tx_multiq_stats(mut context: *mut opaque_hdd_callback_handle, mut netdev: *mut net_device) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut stats: *mut hdd_tx_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_tx_rx_stats);
    let mut total_inv_sk_and_skb_hash: u32 = (0 as u32);
    let mut total_qselect_existing_skb_hash: u32 = (0 as u32);
    let mut total_qselect_sk_tx_map: u32 = (0 as u32);
    let mut total_qselect_skb_hash: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    adapter = ((netdev_priv(((netdev) as *const net_device))) as *mut hdd_adapter);
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_display_tx_multiq_stats\0".as_ptr()) as *const u8));
        return;
    }
    link_info = (*(adapter)).deflink;
    stats = (((&raw mut ((*(link_info)).hdd_stats).tx_rx_stats)) as *mut hdd_tx_rx_stats);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((32 as i32)) as u32)))) { break '__kf_loop_1; }
            { let __old = total_inv_sk_and_skb_hash; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((i) as isize))).inv_sk_and_skb_hash); total_inv_sk_and_skb_hash = __nv; __nv };
            { let __old = total_qselect_existing_skb_hash; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((i) as isize))).qselect_existing_skb_hash); total_qselect_existing_skb_hash = __nv; __nv };
            { let __old = total_qselect_sk_tx_map; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((i) as isize))).qselect_sk_tx_map); total_qselect_sk_tx_map = __nv; __nv };
            { let __old = total_qselect_skb_hash; let __nv = __old.wrapping_add(((*((((&raw mut (*(stats)).per_cpu)) as *mut __anon_rec_5b43dc72e974)).wrapping_offset((i) as isize))).qselect_skb_hash_calc); total_qselect_skb_hash = __nv; __nv };
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"TX_MULTIQ: INV %u skb_hash %u sk_tx_map %u skb_hash_calc %u\0".as_ptr()) as *const u8), total_inv_sk_and_skb_hash, total_qselect_existing_skb_hash, total_qselect_sk_tx_map, total_qselect_skb_hash);
}

// source line 10406
unsafe extern "C" fn hdd_lost_link_cp_stats_info_cb(mut stats_ev: *mut core::ffi::c_void) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_lost_link_cp_stats_info_cb\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut ev: *mut stats_event = ((stats_ev) as *mut stats_event);
    let mut i: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    let mut rssi: i8 = 0 as i8;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_lost_link_cp_stats_info_cb\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ev)).num_summary_stats))) { break '__kf_loop_1; }
            vdev_id = ((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).vdev_id;
            link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
            if (!(!(link_info).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"invalid vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                continue '__kf_loop_1;
            }
            sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
            rssi = (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).rssi;
            if ((((rssi) as i32)) == ((0 as i32))) {
                __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Invalid RSSI value sent by FW\0".as_ptr()) as *const u8));
                return;
            }
            (*(link_info)).rssi_on_disconnect = ((rssi) as i32);
            ((*(sta_ctx)).cache_conn_info).signal = rssi;
            mac_addr = hdd_adapter_get_link_mac_addr(link_info);
            if (!(!(mac_addr).is_null())) {
                return;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"rssi %d for %pM\0".as_ptr()) as *const u8), (*(link_info)).rssi_on_disconnect, (((((((&raw mut (*(mac_addr)).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
        }
    }
}

// source line 10448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_register_cp_stats_cb(mut hdd_ctx: *mut hdd_context) {
    ucfg_mc_cp_stats_register_lost_link_info_cb((*(hdd_ctx)).psoc, Some(hdd_lost_link_cp_stats_info_cb));
}

// source line 10564
unsafe extern "C" fn hdd_convert_roam_trigger_reason(mut reason: u32) -> u32 {
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        13 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        15 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid invoke reason received: %d\0".as_ptr()) as *const u8), ((b"hdd_convert_roam_trigger_reason\0".as_ptr()) as *const u8), reason);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 10602
unsafe extern "C" fn hdd_convert_roam_invoke_reason(mut invoke: u32) -> u32 {
    match ((invoke) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid invoke reason received: %d\0".as_ptr()) as *const u8), ((b"hdd_convert_roam_invoke_reason\0".as_ptr()) as *const u8), invoke);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 10620
unsafe extern "C" fn hdd_convert_roam_tx_failures_reason(mut tx_failures: u32) -> u32 {
    match ((tx_failures) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid tx_failures reason received: %d\0".as_ptr()) as *const u8), ((b"hdd_convert_roam_tx_failures_reason\0".as_ptr()) as *const u8), tx_failures);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 10646
unsafe extern "C" fn hdd_convert_roam_abort_reason(mut abort: u32) -> u32 {
    match ((abort) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid abort reason received: %d\0".as_ptr()) as *const u8), ((b"hdd_convert_roam_abort_reason\0".as_ptr()) as *const u8), abort);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 10668
unsafe extern "C" fn hdd_convert_roam_scan_type(mut r#type: u32) -> u32 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam scan type received: %d\0".as_ptr()) as *const u8), ((b"hdd_convert_roam_scan_type\0".as_ptr()) as *const u8), r#type);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 10690
unsafe extern "C" fn hdd_convert_roam_chn_dwell_type(mut r#type: u32) -> u32 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid abort reason received: %d\0".as_ptr()) as *const u8), ((b"hdd_convert_roam_chn_dwell_type\0".as_ptr()) as *const u8), r#type);
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 10708
unsafe extern "C" fn hdd_convert_roam_frame_type(mut r#type: u32) -> u32 {
    match ((r#type) as i128) {
        9 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam frame type received: %d\0".as_ptr()) as *const u8), ((b"hdd_convert_roam_frame_type\0".as_ptr()) as *const u8), r#type);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            break '__kf_sw_1;
        },
    }
    return (((9 as i32)) as u32);
}

// source line 10740
unsafe extern "C" fn hdd_convert_roam_frame_status(mut status: u32) -> u32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam frame status received: %d\0".as_ptr()) as *const u8), ((b"hdd_convert_roam_frame_status\0".as_ptr()) as *const u8), status);
            break '__kf_sw_1;
        },
    }
    return (((1 as i32)) as u32);
}

// source line 10756
unsafe extern "C" fn hdd_convert_roam_failures_reason(mut fail: u32) -> u32 {
    match ((fail) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        11 => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
        14 => '__kf_sw_1: {
            return (((11 as i32)) as u32);
        },
        15 => '__kf_sw_1: {
            return (((12 as i32)) as u32);
        },
        16 => '__kf_sw_1: {
            return (((13 as i32)) as u32);
        },
        17 => '__kf_sw_1: {
            return (((14 as i32)) as u32);
        },
        18 => '__kf_sw_1: {
            return (((15 as i32)) as u32);
        },
        19 => '__kf_sw_1: {
            return (((17 as i32)) as u32);
        },
        20 => '__kf_sw_1: {
            return (((18 as i32)) as u32);
        },
        21 => '__kf_sw_1: {
            return (((19 as i32)) as u32);
        },
        22 => '__kf_sw_1: {
            return (((20 as i32)) as u32);
        },
        23 => '__kf_sw_1: {
            return (((21 as i32)) as u32);
        },
        24 => '__kf_sw_1: {
            return (((22 as i32)) as u32);
        },
        25 => '__kf_sw_1: {
            return (((23 as i32)) as u32);
        },
        26 => '__kf_sw_1: {
            return (((24 as i32)) as u32);
        },
        27 => '__kf_sw_1: {
            return (((25 as i32)) as u32);
        },
        28 => '__kf_sw_1: {
            return (((26 as i32)) as u32);
        },
        29 => '__kf_sw_1: {
            return (((27 as i32)) as u32);
        },
        30 => '__kf_sw_1: {
            return (((28 as i32)) as u32);
        },
        31 => '__kf_sw_1: {
            return (((29 as i32)) as u32);
        },
        35 => '__kf_sw_1: {
            return (((30 as i32)) as u32);
        },
        12 | 13 | 32 | 33 | 34 | 36 | 37 | 38 | 39 | 40 | 255 => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam failures reason\0".as_ptr()) as *const u8), ((b"hdd_convert_roam_failures_reason\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => {}
    }
    return (0 as u32);
}

// source line 10847
unsafe extern "C" fn hdd_get_roam_stats_individual_record_len(mut roam_info: *mut enhance_roam_info, mut index: u32) -> u32 {
    let mut info: *mut enhance_roam_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enhance_roam_info);
    let mut vendor_trigger_reason: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    if (!(!(roam_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"hdd_get_roam_stats_individual_record_len\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    info = ((((roam_info).wrapping_offset((index) as isize))) as *mut enhance_roam_info);
    vendor_trigger_reason = hdd_convert_roam_trigger_reason(((*(info)).trigger).trigger_reason);
    len = (0 as u32);
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size_64bit((((8u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    match ((vendor_trigger_reason) as i128) {
        1 => '__kf_sw_1: {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((2u64)) as i32))) as u32)); len = __nv; __nv };
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
    if (((*(info)).trigger).roam_status) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
        if ((((*(info)).trigger).abort).abort_reason_code) != 0 {
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
        }
    }
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((0 as i32))) as u32)); len = __nv; __nv };
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*(info)).scan).num_channels) as u32)))) { break '__kf_loop_2; }
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((0 as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
        }
    }
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((0 as i32))) as u32)); len = __nv; __nv };
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((54 as i32)) as u32)))) { break '__kf_loop_3; }
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((0 as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size_64bit((((8u64)) as i32))) as u32)); len = __nv; __nv };
        }
    }
    return len;
}

// source line 11022
unsafe extern "C" fn hdd_get_roam_stats_info_len(mut roam_info: *mut enhance_roam_info, mut roam_cache_num: u8) -> u32 {
    let mut len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    len = (0 as u32);
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((0 as i32))) as u32)); len = __nv; __nv };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((roam_cache_num) as u32)))) { break '__kf_loop_1; }
            { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((0 as i32))) as u32)); len = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_add(hdd_get_roam_stats_individual_record_len(roam_info, i)); len = __nv; __nv };
        }
    }
    return len;
}

// source line 11049
unsafe extern "C" fn hdd_nla_put_roam_stats_info(mut skb: *mut sk_buff, mut roam_info: *mut enhance_roam_info, mut index: u32) -> i32 {
    let mut roam_chn_info: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut roam_chn: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut roam_frame_info: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut roam_frame: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut info: *mut enhance_roam_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enhance_roam_info);
    let mut driver_invoke_reason: u32 = 0 as u32;
    let mut vendor_invoke_reason: u32 = 0 as u32;
    let mut driver_tx_failures_reason: u32 = 0 as u32;
    let mut vendor_tx_failures_reason: u32 = 0 as u32;
    let mut driver_abort_reason: u32 = 0 as u32;
    let mut vendor_abort_reason: u32 = 0 as u32;
    let mut vendor_scan_type: u32 = 0 as u32;
    let mut driver_dwell_type: u32 = 0 as u32;
    let mut vendor_dwell_type: u32 = 0 as u32;
    let mut driver_frame_type: u32 = 0 as u32;
    let mut vendor_frame_type: u32 = 0 as u32;
    let mut driver_frame_status: u32 = 0 as u32;
    let mut vendor_frame_status: u32 = 0 as u32;
    let mut vendor_trigger_reason: u32 = 0 as u32;
    let mut vendor_fail_reason: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (!(!(roam_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    info = ((((roam_info).wrapping_offset((index) as isize))) as *mut enhance_roam_info);
    vendor_trigger_reason = hdd_convert_roam_trigger_reason(((*(info)).trigger).trigger_reason);
    if (wlan_cfg80211_nla_put_u64(skb, (1 as i32), ((*(info)).trigger).timestamp)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: timestamp put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put_u32(skb, (2 as i32), vendor_trigger_reason)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    match ((vendor_trigger_reason) as i128) {
        1 => '__kf_sw_1: {
            if (nla_put_u8(skb, (3 as i32), ((((*(info)).trigger).condition).roam_per).rx_rate_thresh_percent)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_per.rx_rate_thresh_percent put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u8(skb, (4 as i32), ((((*(info)).trigger).condition).roam_per).tx_rate_thresh_percent)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_per.rx_rate_thresh_percent put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (nla_put_u32(skb, (5 as i32), ((((*(info)).trigger).condition).roam_bmiss).final_bmiss_cnt)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_bmiss.final_bmiss_cnt put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u32(skb, (6 as i32), ((((*(info)).trigger).condition).roam_bmiss).consecutive_bmiss_cnt)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_bmiss.consecutive_bmiss_cnt put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u8(skb, (7 as i32), ((((((*(info)).trigger).condition).roam_bmiss).qos_null_success) as u8))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_bmiss.qos_null_success put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (nla_put_s8(skb, (8 as i32), ((((*(info)).trigger).condition).roam_poor_rssi).current_rssi)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_poor_rssi.current_rssi put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_s8(skb, (9 as i32), ((((*(info)).trigger).condition).roam_poor_rssi).roam_rssi_threshold)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_poor_rssi.roam_rssi_threshold put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u8(skb, (10 as i32), ((((((*(info)).trigger).condition).roam_poor_rssi).rx_linkspeed_status) as u8))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_poor_rssi.rx_linkspeed_status put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (nla_put_s8(skb, (11 as i32), ((((*(info)).trigger).condition).roam_better_rssi).current_rssi)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_better_rssi.current_rssi put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_s8(skb, (12 as i32), ((((*(info)).trigger).condition).roam_better_rssi).hi_rssi_threshold)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_better_rssi.hi_rssi_threshold put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            if (nla_put_u32(skb, (28 as i32), ((((*(info)).trigger).condition).roam_periodic).periodic_timer_ms)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_periodic.periodic_timer_ms put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (nla_put_u32(skb, (13 as i32), ((((*(info)).trigger).condition).roam_congestion).rx_tput)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_congestion.rx_tput put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u32(skb, (14 as i32), ((((*(info)).trigger).condition).roam_congestion).tx_tput)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_congestion.tx_tput put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u8(skb, (15 as i32), ((((*(info)).trigger).condition).roam_congestion).roamable_count)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_congestion.roamable_count put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            if (nla_put_s8(skb, (29 as i32), ((((*(info)).trigger).condition).roam_background).current_rssi)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_background.current_rssi put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_s8(skb, (30 as i32), ((((*(info)).trigger).condition).roam_background).data_rssi)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_background.data_rssi put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_s8(skb, (31 as i32), ((((*(info)).trigger).condition).roam_background).data_rssi_threshold)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_background.data_rssi_threshold put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            driver_invoke_reason = ((((*(info)).trigger).condition).roam_user_trigger).invoke_reason;
            vendor_invoke_reason = hdd_convert_roam_invoke_reason(driver_invoke_reason);
            if (nla_put_u8(skb, (16 as i32), ((vendor_invoke_reason) as u8))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_user_trigger.invoke_reason put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if (nla_put_u8(skb, (17 as i32), ((((*(info)).trigger).condition).roam_btm).btm_request_mode)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_btm.btm_request_mode put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u32(skb, (18 as i32), ((((*(info)).trigger).condition).roam_btm).disassoc_imminent_timer)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_btm.disassoc_imminent_timer put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u32(skb, (19 as i32), ((((*(info)).trigger).condition).roam_btm).validity_internal)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_btm.validity_internal put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u8(skb, (20 as i32), ((((*(info)).trigger).condition).roam_btm).candidate_list_count)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_btm.candidate_list_count put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u8(skb, (21 as i32), ((((*(info)).trigger).condition).roam_btm).btm_response_status_code)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_btm.btm_response_status_code put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u32(skb, (22 as i32), ((((*(info)).trigger).condition).roam_btm).btm_bss_termination_timeout)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam btm_bss_termination_timeout put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u32(skb, (23 as i32), ((((*(info)).trigger).condition).roam_btm).btm_mbo_assoc_retry_timeout)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam btm_mbo_assoc_retry_timeout put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u8(skb, (24 as i32), ((((*(info)).trigger).condition).roam_btm).btm_req_dialog_token)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_btm.btm_req_dialog_token put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (nla_put_u8(skb, (25 as i32), ((((*(info)).trigger).condition).roam_bss_load).cu_load)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_bss_load.cu_load put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            if (nla_put_u8(skb, (26 as i32), ((((*(info)).trigger).condition).roam_disconnection).deauth_type)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_disconnection.deauth_type put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u16(skb, (27 as i32), ((((*(info)).trigger).condition).roam_disconnection).deauth_reason)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_disconnection.deauth_reason put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            driver_tx_failures_reason = ((((*(info)).trigger).condition).roam_tx_failures).kickout_threshold;
            vendor_tx_failures_reason = hdd_convert_roam_tx_failures_reason(driver_tx_failures_reason);
            if (nla_put_u32(skb, (32 as i32), vendor_tx_failures_reason)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_tx_failures.kickout_threshold put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u8(skb, (33 as i32), ((((((*(info)).trigger).condition).roam_tx_failures).kickout_reason) as u8))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_tx_failures.kickout_reason put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    vendor_scan_type = hdd_convert_roam_scan_type(((*(info)).trigger).roam_scan_type);
    if (nla_put_u8(skb, (38 as i32), ((vendor_scan_type) as u8))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_scan_type put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put_u8(skb, (39 as i32), ((*(info)).trigger).roam_status)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_status put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(info)).trigger).roam_status) != 0 {
        vendor_fail_reason = hdd_convert_roam_failures_reason(((*(info)).trigger).roam_fail_reason);
        if (nla_put_u8(skb, (40 as i32), ((vendor_fail_reason) as u8))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_fail_reason put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        driver_abort_reason = (((*(info)).trigger).abort).abort_reason_code;
        vendor_abort_reason = hdd_convert_roam_abort_reason(driver_abort_reason);
        if ((((*(info)).trigger).abort).abort_reason_code) != 0 {
            if (nla_put_u8(skb, (34 as i32), ((vendor_abort_reason) as u8))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: abort.abort_reason_code put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_s8(skb, (35 as i32), (((*(info)).trigger).abort).data_rssi)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: abort.data_rssi put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_s8(skb, (36 as i32), (((*(info)).trigger).abort).data_rssi_threshold)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: abort.data_rssi_threshold put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u8(skb, (37 as i32), (((((*(info)).trigger).abort).rx_linkspeed_status) as u8))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: abort.rx_linkspeed_status put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    roam_chn_info = nla_nest_start(skb, (41 as i32));
    if (!(!(roam_chn_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*(info)).scan).num_channels) as u32)))) { break '__kf_loop_2; }
            roam_chn = nla_nest_start(skb, ((i) as i32));
            if (!(!(roam_chn).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u32(skb, (1 as i32), ((((*((((&raw mut ((*(info)).scan).roam_chn)) as *mut roam_scan_chn)).wrapping_offset((i) as isize))).chan_freq) as u32))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_chn[%u].chan_freq put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8), i);
                return ((22 as i32)).wrapping_neg();
            }
            driver_dwell_type = ((*((((&raw mut ((*(info)).scan).roam_chn)) as *mut roam_scan_chn)).wrapping_offset((i) as isize))).dwell_type;
            vendor_dwell_type = hdd_convert_roam_chn_dwell_type(driver_dwell_type);
            if (nla_put_u32(skb, (2 as i32), vendor_dwell_type)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_chn[%u].dwell_type put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8), i);
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u32(skb, (3 as i32), ((*((((&raw mut ((*(info)).scan).roam_chn)) as *mut roam_scan_chn)).wrapping_offset((i) as isize))).max_dwell_time)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_chn[%u].max_dwell_time put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8), i);
                return ((22 as i32)).wrapping_neg();
            }
            nla_nest_end(skb, roam_chn);
        }
    }
    nla_nest_end(skb, roam_chn_info);
    if (nla_put_u32(skb, (42 as i32), ((*(info)).scan).total_scan_time)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_scan total_scan_time put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    roam_frame_info = nla_nest_start(skb, (43 as i32));
    if (!(!(roam_frame_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((54 as i32)) as u32)))) { break '__kf_loop_3; }
            if ((((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((i) as isize))).frame_type) == ((0 as u32))) {
                break '__kf_loop_3;
            }
            roam_frame = nla_nest_start(skb, ((i) as i32));
            if (!(!(roam_frame).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            driver_frame_type = ((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((i) as isize))).frame_type;
            vendor_frame_type = hdd_convert_roam_frame_type(driver_frame_type);
            ret = nla_put_u8(skb, (1 as i32), ((vendor_frame_type) as u8));
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_frame[%u].type put fail %d\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8), i, ret);
                return ((22 as i32)).wrapping_neg();
            }
            driver_frame_status = ((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((i) as isize))).status;
            vendor_frame_status = hdd_convert_roam_frame_status(driver_frame_status);
            ret = nla_put_u8(skb, (2 as i32), ((vendor_frame_status) as u8));
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: frame[%u].status put fail %d\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8), i, ret);
                return ((22 as i32)).wrapping_neg();
            }
            ret = wlan_cfg80211_nla_put_u64(skb, (3 as i32), ((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((i) as isize))).timestamp);
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: frame[%u].timestamp put fail %d\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8), i, ret);
                return ((22 as i32)).wrapping_neg();
            }
            ret = nla_put(skb, (5 as i32), (6 as i32), (((((&raw mut (((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void));
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam candidate AP bssid put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            nla_nest_end(skb, roam_frame);
        }
    }
    nla_nest_end(skb, roam_frame_info);
    if (nla_put(skb, (45 as i32), (6 as i32), (((((&raw mut (((*(info)).scan).original_bssid).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam original AP bssid put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(info)).trigger).roam_status) != 0)) {
        if (nla_put(skb, (47 as i32), (6 as i32), (((((&raw mut (((*(info)).scan).roamed_bssid).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam roamed AP bssid put fail\0".as_ptr()) as *const u8), ((b"hdd_nla_put_roam_stats_info\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 11447
unsafe extern "C" fn hdd_get_roam_stats_info(mut skb: *mut sk_buff, mut hdd_ctx: *mut hdd_context, mut roam_info: *mut enhance_roam_info, mut roam_cache_num: u32) -> i32 {
    let mut config: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut roam_params: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    config = nla_nest_start(skb, (1 as i32));
    if (!(!(config).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla nest start failure\0".as_ptr()) as *const u8), ((b"hdd_get_roam_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (roam_cache_num))) { break '__kf_loop_1; }
            roam_params = nla_nest_start(skb, ((i) as i32));
            if (!(!(roam_params).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            ret = hdd_nla_put_roam_stats_info(skb, roam_info, i);
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put failure\0".as_ptr()) as *const u8), ((b"hdd_get_roam_stats_info\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            nla_nest_end(skb, roam_params);
        }
    }
    nla_nest_end(skb, config);
    return (0 as i32);
}

// source line 11492
unsafe extern "C" fn hdd_get_roam_stats(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb_len: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut roam_info: *mut enhance_roam_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enhance_roam_info);
    let mut roam_num: u32 = (0 as u32);
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((81 as i32)) as u32), ((b"hdd_get_roam_stats\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_cm_roam_stats_info_get(vdev, (((&raw mut (roam_info))) as *mut *mut enhance_roam_info), (((&raw mut (roam_num))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get roam info : %d\0".as_ptr()) as *const u8), ((b"hdd_get_roam_stats\0".as_ptr()) as *const u8), status);
        wlan_objmgr_vdev_release_ref(vdev, (((81 as i32)) as u32));
        return qdf_status_to_os_return(status);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((81 as i32)) as u32));
    skb_len = hdd_get_roam_stats_info_len(roam_info, ((roam_num) as u8));
    if (!((skb_len) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No data requested\0".as_ptr()) as *const u8), ((b"hdd_get_roam_stats\0".as_ptr()) as *const u8));
        ucfg_cm_roam_stats_info_put(roam_info);
        return ((22 as i32)).wrapping_neg();
    }
    { let __old = skb_len; let __nv = __old.wrapping_add((((((16 as u64)) as i32)) as u32)); skb_len = __nv; __nv };
    skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((skb_len) as i32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_get_roam_stats\0".as_ptr()) as *const u8));
        ucfg_cm_roam_stats_info_put(roam_info);
        return ((12 as i32)).wrapping_neg();
    }
    ret = hdd_get_roam_stats_info(skb, hdd_ctx, roam_info, roam_num);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: get roam stats fail\0".as_ptr()) as *const u8), ((b"hdd_get_roam_stats\0".as_ptr()) as *const u8));
        kfree_skb(skb);
        ucfg_cm_roam_stats_info_put(roam_info);
        return ((12 as i32)).wrapping_neg();
    }
    ucfg_cm_roam_stats_info_put(roam_info);
    return cfg80211_vendor_cmd_reply(skb);
}

// source line 11554
unsafe extern "C" fn __wlan_hdd_cfg80211_get_roam_stats(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut status: i32 = 0 as i32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_out: {
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        dev = (*(wdev)).netdev;
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
        if ((((hdd_get_conparam()) == ((((5 as i32)) as u32)))) || (((hdd_get_conparam()) == ((((4 as i32)) as u32))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM / Monitor mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_roam_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            status = ((1 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        status = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_get_roam_stats\0".as_ptr()) as *const u8));
        if ((status) != ((0 as i32))) {
            break '__lbl_out;
        }
        if (((*(adapter)).device_mode) == ((0 as u32))) {
            status = hdd_get_roam_stats(hdd_ctx, adapter);
        } else {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid device_mode: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_roam_stats\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            status = ((22 as i32)).wrapping_neg();
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    } // label: out
    return status;
    0 as i32
}

// source line 11598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_get_roam_stats(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_get_roam_stats\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_get_roam_stats(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_get_roam_stats\0".as_ptr()) as *const u8));
    return errno;
}

// source line 11622
unsafe extern "C" fn wlan_hdd_cfg80211_enhance_roam_events_callback(mut link_info: *mut wlan_hdd_link_info, mut roam_stats: *mut roam_stats_event, mut idx: u8) {
    let mut status: i32 = 0 as i32;
    let mut data_size: u32 = (0 as u32);
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut roam_info: *mut enhance_roam_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enhance_roam_info);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_cfg80211_enhance_roam_events_callback\0".as_ptr()) as *const u8))) as *mut hdd_context);
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_enhance_roam_events_callback\0".as_ptr()) as *const u8));
    if (status) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hdd_ctx\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_enhance_roam_events_callback\0".as_ptr()) as *const u8));
        return;
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((81 as i32)) as u32), ((b"wlan_hdd_cfg80211_enhance_roam_events_callback\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return;
    }
    ucfg_cm_roam_info_get(vdev, (((&raw mut (roam_info))) as *mut *mut enhance_roam_info), idx);
    __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"wlan_hdd_cfg80211_enhance_roam_events_callback\0".as_ptr()) as *const u8));
    { let __old = data_size; let __nv = __old.wrapping_add(((nla_total_size((0 as i32))) as u32)); data_size = __nv; __nv };
    { let __old = data_size; let __nv = __old.wrapping_add(((nla_total_size((0 as i32))) as u32)); data_size = __nv; __nv };
    { let __old = data_size; let __nv = __old.wrapping_add(hdd_get_roam_stats_individual_record_len(roam_info, ((idx) as u32))); data_size = __nv; __nv };
    { let __old = data_size; let __nv = __old.wrapping_add((((((16 as u64)) as i32)) as u32)); data_size = __nv; __nv };
    vendor_event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (((&raw mut (*((*(link_info)).adapter)).wdev)) as *mut wireless_dev), ((data_size) as i32), (60 as i32), (3264 as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed.\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_enhance_roam_events_callback\0".as_ptr()) as *const u8));
        return;
    }
    if (hdd_nla_put_roam_stats_info(vendor_event, roam_info, (0 as u32))) != 0 {
        kfree_skb(vendor_event);
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put failure\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_enhance_roam_events_callback\0".as_ptr()) as *const u8));
        return;
    }
    (*(roam_stats)).enhance_roam_rt_event = ((0 as i32)) != 0;
    cfg80211_vendor_event(vendor_event, (3264 as u32));
}

// source line 11685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_roam_events_callback(mut roam_stats: *mut roam_stats_event, mut idx: u8) {
    let mut status: i32 = 0 as i32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_hdd_cfg80211_roam_events_callback\0".as_ptr()) as *const u8))) as *mut hdd_context);
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_roam_events_callback\0".as_ptr()) as *const u8));
    if (status) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hdd_ctx\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_roam_events_callback\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(roam_stats).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg received here is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_roam_events_callback\0".as_ptr()) as *const u8));
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (((*(roam_stats)).vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id %d does not exist with host\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_roam_events_callback\0".as_ptr()) as *const u8), (((*(roam_stats)).vdev_id) as i32));
        return;
    }
    if (*(roam_stats)).enhance_roam_rt_event {
        wlan_hdd_cfg80211_enhance_roam_events_callback(link_info, roam_stats, idx);
    } else {
        wlan_hdd_cfg80211_typical_roam_events_callback(link_info, roam_stats, idx);
    }
}

// source line 12592
unsafe extern "C" fn nl_srv_bcast_cstats(mut skb: *mut sk_buff) -> i32 {
    return nl_srv_bcast(skb, (1 as i32), (28 as i32));
}

// source line 12616
unsafe extern "C" fn hdd_print_second_64_bits_cstats_fw_type(mut buffer: *mut u8, mut len: u32) {
    let mut start_marker: *const u8 = ((b"CS_FSM\0".as_ptr()) as *const u8);
    let mut end_marker: *const u8 = ((b"CS_FEM\0".as_ptr()) as *const u8);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut start: u32 = 0 as u32;
    let mut end: u32 = 0 as u32;
    let mut payload_len: u32 = 0 as u32;
    let mut second_64: u64 = (0 as u64);
    {
        i = (((2 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((len).wrapping_sub((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
            if ((qdf_mem_cmp(((((((buffer).wrapping_offset((i) as isize))) as *mut u8)) as *const core::ffi::c_void), ((start_marker) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
                start = ((i).wrapping_add((((6 as i32)) as u32)));
                {
                    j = start;
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((len).wrapping_sub((((1 as i32)) as u32)))))) { break '__kf_loop_2; }
                        if ((qdf_mem_cmp(((((((buffer).wrapping_offset((j) as isize))) as *mut u8)) as *const core::ffi::c_void), ((end_marker) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
                            end = j;
                            payload_len = ((end).wrapping_sub(start));
                            if ((payload_len) >= ((((16 as i32)) as u32))) {
                                second_64 = (0 as u64);
                                qdf_mem_copy((((((&raw mut (second_64))) as *mut u64)) as *mut core::ffi::c_void), ((((((buffer).wrapping_offset((((start).wrapping_add((((8 as i32)) as u32)))) as isize))) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u32));
                                __qdf_trace_noop((((51 as i32)) as u32), ((b"Second 64 bits:%llu\0".as_ptr()) as *const u8), second_64);
                            } else {
                                __qdf_trace_noop((((51 as i32)) as u32), ((b"Payload too short\0".as_ptr()) as *const u8));
                            }
                            i = ((((j).wrapping_add((((6 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)));
                            break '__kf_loop_2;
                        }
                    }
                }
            }
        }
    }
}

// source line 12658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cstats_send_data_to_userspace(mut buff: *mut u8, mut len: u32, mut r#type: u32, mut is_logging_enable: bool) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nlh: *mut nlmsghdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsghdr);
    let mut wnl: *mut sAniNlMsg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniNlMsg);
    static mut nlmsg_seq: i32 = 0 as i32;
    let mut tot_msg_len: i32 = 0 as i32;
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    if ((r#type) == ((0 as u32))) {
        (*(((buff) as *mut u16))) = (((110 as i32)) as u16);
        (*((((buff).wrapping_offset(((2 as i32)) as isize)) as *mut u16))) = ((((((len) as u64)).wrapping_sub((4u64)))) as u16);
    } else {
        if ((r#type) == ((((1 as i32)) as u32))) {
            (*(((buff) as *mut u16))) = (((111 as i32)) as u16);
            (*((((buff).wrapping_offset(((2 as i32)) as isize)) as *mut u16))) = ((((((len) as u64)).wrapping_sub((4u64)))) as u16);
        }
    }
    if ((((r#type) == ((((1 as i32)) as u32)))) && ((((is_logging_enable) as i32)) != 0)) {
        hdd_print_second_64_bits_cstats_fw_type(buff, len);
    }
    skb = dev_alloc_skb((((2048 as i32)) as u32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dev_alloc_skb() failed\0".as_ptr()) as *const u8), ((b"hdd_cstats_send_data_to_userspace\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    tot_msg_len = ((((((((((((((len) as u64)).wrapping_add((4u64)))).wrapping_add((((((16 as u64)) as i32)) as u64)))).wrapping_add((((4 as u32)) as u64)))).wrapping_sub((((1 as i32)) as u64)))) & ((((!((3 as u32)))) as u64)))) as i32);
    nlh = nlmsg_put(skb, (0 as u32), (({ let __old = nlmsg_seq; let __nv = (__old).wrapping_add(1); nlmsg_seq = __nv; __old }) as u32), (28 as i32), ((((((len) as u64)).wrapping_add((4u64)))) as i32), (1 as i32));
    if (!(!(nlh).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nlmsg_put() failed for msg size[%d]\0".as_ptr()) as *const u8), ((b"hdd_cstats_send_data_to_userspace\0".as_ptr()) as *const u8), tot_msg_len);
        consume_skb(skb);
        return ((22 as i32)).wrapping_neg();
    }
    wnl = ((nlh) as *mut sAniNlMsg);
    (*(wnl)).radio = (0 as i32);
    memcpy((((nlmsg_data(((nlh) as *const nlmsghdr))) as *mut u8).wrapping_offset(((4u64)) as isize) as *mut core::ffi::c_void), ((buff) as *const core::ffi::c_void), ((len) as u64));
    ret = nl_srv_bcast_cstats(skb);
    if ((ret) < ((0 as i32))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Send Failed %d\0".as_ptr()) as *const u8), ((b"hdd_cstats_send_data_to_userspace\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 12713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_register_cstats_ops() {
    ucfg_cp_stats_cstats_register_tx_rx_ops((((&raw mut (cstats_ops))) as *mut cstats_tx_rx_ops));
}

// source line 12719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cstats_log_ndi_delete_req_evt(mut vdev: *mut wlan_objmgr_vdev, mut transaction_id: u16) {
    let mut stat: cstats_nan_ndi_delete_req = { let mut __init: cstats_nan_ndi_delete_req = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((35 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((20 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).transaction_id)) as *mut u16, transaction_id);
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndi_delete_req)) as *mut core::ffi::c_void), (((24u64)) as u32));
}

// source line 12737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cstats_log_ndi_create_resp_evt(mut li: *mut wlan_hdd_link_info, mut ndi_rsp: *mut nan_datapath_inf_create_rsp) {
    let mut stat: cstats_nan_ndi_create_resp = { let mut __init: cstats_nan_ndi_create_resp = core::mem::zeroed();
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut priv_obj: *mut nan_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_vdev_priv_obj);
    vdev = __hdd_objmgr_get_vdev_by_user(li, (((82 as i32)) as u32), ((b"hdd_cstats_log_ndi_create_resp_evt\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_cstats_log_ndi_create_resp_evt\0".as_ptr()) as *const u8));
        return;
    }
    priv_obj = nan_get_vdev_priv_obj(vdev);
    if (!(!(priv_obj).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: priv_obj is null\0".as_ptr()) as *const u8), ((b"hdd_cstats_log_ndi_create_resp_evt\0".as_ptr()) as *const u8));
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((34 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((22 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).status)) as *mut u8, (((*(ndi_rsp)).status) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).reason)) as *mut u8, (((*(ndi_rsp)).reason) as u8));
    qdf_spin_lock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock), ((b"hdd_cstats_log_ndi_create_resp_evt\0".as_ptr()) as *const u8));
    core::ptr::write_unaligned(((&raw mut (stat).transaction_id)) as *mut u16, (*(priv_obj)).ndp_create_transaction_id);
    qdf_spin_unlock_bh((((&raw mut (*(priv_obj)).lock)) as *mut qdf_spinlock));
    __hdd_objmgr_put_vdev_by_user(vdev, (((82 as i32)) as u32), ((b"hdd_cstats_log_ndi_create_resp_evt\0".as_ptr()) as *const u8));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndi_create_resp)) as *mut core::ffi::c_void), (((26u64)) as u32));
}

// source line 12774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cstats_log_ndi_create_req_evt(mut vdev: *mut wlan_objmgr_vdev, mut transaction_id: u16) {
    let mut stat: cstats_nan_ndi_create_req = { let mut __init: cstats_nan_ndi_create_req = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((33 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((20 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).transaction_id)) as *mut u16, transaction_id);
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_nan_ndi_create_req)) as *mut core::ffi::c_void), (((24u64)) as u32));
}

