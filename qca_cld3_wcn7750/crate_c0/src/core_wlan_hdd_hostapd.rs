// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_hostapd
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_hostapd.c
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
    pub static net_ops_struct: net_device_ops = unsafe { { let mut __init: net_device_ops = core::mem::zeroed();
__init.ndo_open = Some(hdd_hostapd_open);
__init.ndo_stop = Some(hdd_hostapd_stop);
__init.ndo_uninit = Some(hdd_hostapd_uninit);
__init.ndo_start_xmit = Some(hdd_softap_hard_start_xmit);
__init.ndo_tx_timeout = Some(hdd_softap_tx_timeout);
__init.ndo_get_stats = Some(hdd_get_stats);
__init.ndo_set_mac_address = Some(hdd_hostapd_set_mac_address);
__init.ndo_change_mtu = Some(hdd_hostapd_change_mtu);
__init.ndo_select_queue = Some(hdd_select_queue);
__init.ndo_siocdevprivate = Some(hdd_dev_private_ioctl);
__init } };
}
use __globals::supported_data_rate;
use __globals::supported_mcs_rate_nss1;
use __globals::supported_mcs_rate_nss2;
use __globals::supported_vht_mcs_rate_nss1;
use __globals::supported_vht_mcs_rate_nss2;
use __globals::supported_he_mcs_rate_nss1;
use __globals::supported_he_mcs_rate_nss2;
pub use __globals::net_ops_struct;

// source line 268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sap_context_init(mut hdd_ctx: *mut hdd_context) -> i32 {
    __qdf_wake_lock_create((((&raw mut (*(hdd_ctx)).sap_dfs_wakelock)) as *mut qdf_wake_lock), ((b"sap_dfs_wakelock\0".as_ptr()) as *const u8), ((b"hdd_sap_context_init\0".as_ptr()) as *const u8), (((270 as i32)) as u32));
    atomic_set((((&raw mut (*(hdd_ctx)).sap_dfs_ref_cnt)) as *mut atomic_t), (0 as i32));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex), ((b"&hdd_ctx->sap_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    __qdf_wake_lock_create((((&raw mut (*(hdd_ctx)).sap_wake_lock)) as *mut qdf_wake_lock), ((b"qcom_sap_wakelock\0".as_ptr()) as *const u8), ((b"hdd_sap_context_init\0".as_ptr()) as *const u8), (((274 as i32)) as u32));
    return (0 as i32);
}

// source line 290
unsafe extern "C" fn hdd_hostapd_init_sap_session(mut link_info: *mut wlan_hdd_link_info, mut reinit: bool) -> *mut sap_context {
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut link_mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        adapter = (*(link_info)).adapter;
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid adapter\0".as_ptr()) as *const u8), ((b"hdd_hostapd_init_sap_session\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
        }
        hdd_ctx = (*(adapter)).hdd_ctx;
        if (!(!(hdd_ctx).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is null\0".as_ptr()) as *const u8), ((b"hdd_hostapd_init_sap_session\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
        }
        sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
        if (!(!(sap_ctx).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't allocate the sap_ctx\0".as_ptr()) as *const u8), ((b"hdd_hostapd_init_sap_session\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
        }
        link_mac = hdd_adapter_get_link_mac_addr(link_info);
        if (!(!(link_mac).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid link_mac\0".as_ptr()) as *const u8), ((b"hdd_hostapd_init_sap_session\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
        }
        status = sap_acquire_vdev_ref((*(hdd_ctx)).psoc, sap_ctx, (*(link_info)).vdev_id);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev ref for sap for session_id: %u\0".as_ptr()) as *const u8), ((b"hdd_hostapd_init_sap_session\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
            break '__lbl_error;
        }
        status = sap_init_ctx(sap_ctx, (*(adapter)).device_mode, (((&raw mut (*(link_mac)).bytes)) as *mut u8), (((*(link_info)).vdev_id) as u32), (*(hdd_ctx)).dfs_cac_offload, reinit);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlansap_start failed!! status: %d\0".as_ptr()) as *const u8), ((b"hdd_hostapd_init_sap_session\0".as_ptr()) as *const u8), status);
            (((*(link_info)).session).ap).sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
            wlansap_release_vdev_ref(sap_ctx);
            break '__lbl_error;
        }
        return sap_ctx;
    } // label: error
    wlansap_context_put(sap_ctx);
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: releasing the sap context for session-id:%d\0".as_ptr()) as *const u8), ((b"hdd_hostapd_init_sap_session\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context)
}

// source line 360
unsafe extern "C" fn hdd_hostapd_deinit_sap_session(mut link_info: *mut wlan_hdd_link_info) -> i32 {
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut status: i32 = (0 as i32);
    sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    if (!(!(sap_ctx).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"sap context already released, nothing to be done\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    wlan_hdd_undo_acs(link_info);
    wlansap_release_vdev_ref(sap_ctx);
    if (!((((0 as u32)) == (sap_deinit_ctx(sap_ctx))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error stopping the sap session\0".as_ptr()) as *const u8), ((b"hdd_hostapd_deinit_sap_session\0".as_ptr()) as *const u8));
        status = ((22 as i32)).wrapping_neg();
    }
    if (!(hdd_sap_destroy_ctx(link_info))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error closing the sap session\0".as_ptr()) as *const u8), ((b"hdd_hostapd_deinit_sap_session\0".as_ptr()) as *const u8));
        status = ((22 as i32)).wrapping_neg();
    }
    if (!((((0 as i32)) == (status)))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"sap has issue closing the session\0".as_ptr()) as *const u8));
    } else {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"sap has been closed successfully\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 404
unsafe extern "C" fn hdd_hostapd_channel_allow_suspend(mut adapter: *mut hdd_adapter, mut chan_freq: u32, mut ch_params: *mut ch_params) {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut hostapd_state: *mut hdd_hostapd_state = (((&raw mut (*((((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx))).hostapd_state)) as *mut hdd_hostapd_state);
    let mut sap_ctx: *mut sap_context = (*((((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap ctx null\0".as_ptr()) as *const u8), ((b"hdd_hostapd_channel_allow_suspend\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"bss_state: %d, chan_freq: %d, dfs_ref_cnt: %d, is_dfs_wakelock_held %d\0".as_ptr()) as *const u8), (*(hostapd_state)).bss_state, chan_freq, atomic_read((((((&raw mut (*(hdd_ctx)).sap_dfs_ref_cnt)) as *mut atomic_t)) as *const atomic_t)), (((*(sap_ctx)).is_dfs_wakelock_held) as i32));
    if (((*(hostapd_state)).bss_state) == ((0 as u32))) {
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"is_dfs_wakelock_held: %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).is_dfs_wakelock_held) as i32));
    if (!((*(sap_ctx)).is_dfs_wakelock_held)) {
        return;
    }
    if atomic_dec_and_test((((&raw mut (*(hdd_ctx)).sap_dfs_ref_cnt)) as *mut atomic_t)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DFS: allowing suspend (chan_freq: %d)\0".as_ptr()) as *const u8), ((b"hdd_hostapd_channel_allow_suspend\0".as_ptr()) as *const u8), chan_freq);
        qdf_wake_lock_release((((&raw mut (*(hdd_ctx)).sap_dfs_wakelock)) as *mut qdf_wake_lock), (((15 as i32)) as u32));
        qdf_runtime_pm_allow_suspend((((&raw mut ((*(hdd_ctx)).runtime_context).dfs)) as *mut qdf_runtime_lock));
    }
    (*(sap_ctx)).is_dfs_wakelock_held = ((0 as i32)) != 0;
}

// source line 455
unsafe extern "C" fn hdd_hostapd_channel_prevent_suspend(mut adapter: *mut hdd_adapter, mut chan_freq: u32, mut ch_params: *mut ch_params) {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut hostapd_state: *mut hdd_hostapd_state = (((&raw mut (*((((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx))).hostapd_state)) as *mut hdd_hostapd_state);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut is_dfs: bool = false;
    sap_ctx = (*((((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap ctx null\0".as_ptr()) as *const u8), ((b"hdd_hostapd_channel_prevent_suspend\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"bss_state: %d, chan_freq: %d, dfs_ref_cnt: %d, is_dfs_wakelock_held: %d\0".as_ptr()) as *const u8), (*(hostapd_state)).bss_state, chan_freq, atomic_read((((((&raw mut (*(hdd_ctx)).sap_dfs_ref_cnt)) as *mut atomic_t)) as *const atomic_t)), (((*(sap_ctx)).is_dfs_wakelock_held) as i32));
    if (((((*(hostapd_state)).bss_state) == ((((1 as i32)) as u32)))) && (((atomic_read((((((&raw mut (*(hdd_ctx)).sap_dfs_ref_cnt)) as *mut atomic_t)) as *const atomic_t))) >= ((1 as i32))))) {
        return;
    }
    is_dfs = wlan_mlme_check_chan_param_has_dfs((*(hdd_ctx)).pdev, (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), chan_freq);
    if (!(is_dfs)) {
        return;
    }
    if ((atomic_inc_return((((&raw mut (*(hdd_ctx)).sap_dfs_ref_cnt)) as *mut atomic_t))) == ((1 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DFS: preventing suspend (chan_freq: %d)\0".as_ptr()) as *const u8), ((b"hdd_hostapd_channel_prevent_suspend\0".as_ptr()) as *const u8), chan_freq);
        qdf_runtime_pm_prevent_suspend((((&raw mut ((*(hdd_ctx)).runtime_context).dfs)) as *mut qdf_runtime_lock));
        qdf_wake_lock_acquire((((&raw mut (*(hdd_ctx)).sap_dfs_wakelock)) as *mut qdf_wake_lock), (((15 as i32)) as u32));
    }
    (*(sap_ctx)).is_dfs_wakelock_held = ((1 as i32)) != 0;
}

// source line 507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sap_context_destroy(mut hdd_ctx: *mut hdd_context) {
    if (atomic_read((((((&raw mut (*(hdd_ctx)).sap_dfs_ref_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        qdf_wake_lock_release((((&raw mut (*(hdd_ctx)).sap_dfs_wakelock)) as *mut qdf_wake_lock), (((2 as i32)) as u32));
        atomic_set((((&raw mut (*(hdd_ctx)).sap_dfs_ref_cnt)) as *mut atomic_t), (0 as i32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"DFS: Allowing suspend\0".as_ptr()) as *const u8));
    }
    __qdf_wake_lock_destroy((((&raw mut (*(hdd_ctx)).sap_dfs_wakelock)) as *mut qdf_wake_lock), ((b"hdd_sap_context_destroy\0".as_ptr()) as *const u8), (((517 as i32)) as u32));
    mutex_destroy((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
    __qdf_wake_lock_destroy((((&raw mut (*(hdd_ctx)).sap_wake_lock)) as *mut qdf_wake_lock), ((b"hdd_sap_context_destroy\0".as_ptr()) as *const u8), (((520 as i32)) as u32));
}

// source line 530
unsafe extern "C" fn __hdd_hostapd_open(mut dev: *mut net_device) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((15 as i32)) as u16), (((255 as i32)) as u8), (0 as u32));
    if cds_is_driver_unloading() {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Driver is unloading can not open the hdd\0".as_ptr()) as *const u8), ((b"__hdd_hostapd_open\0".as_ptr()) as *const u8));
        return ((16 as i32)).wrapping_neg();
    }
    if cds_is_driver_recovering() {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WLAN is currently recovering; Please try again.\0".as_ptr()) as *const u8), ((b"__hdd_hostapd_open\0".as_ptr()) as *const u8));
        return ((16 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_hostapd_open\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    ret = hdd_trigger_psoc_idle_restart(hdd_ctx);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start WLAN modules return\0".as_ptr()) as *const u8), ((b"__hdd_hostapd_open\0".as_ptr()) as *const u8));
        return ret;
    }
    if (!(hdd_allow_new_intf(hdd_ctx, (*(adapter)).device_mode))) {
        return ((95 as i32)).wrapping_neg();
    }
    ret = hdd_start_adapter(adapter, ((1 as i32)) != 0);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error Initializing the AP mode: %d\0".as_ptr()) as *const u8), ((b"__hdd_hostapd_open\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    set_bit((((2 as i32)) as i64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *mut u64));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d Enabling queues\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
    wlan_hdd_netif_queue_control(adapter, (((5 as i32)) as u32), (((1 as i32)) as u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 590
unsafe extern "C" fn hdd_hostapd_open(mut net_dev: *mut net_device) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_trans_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_hostapd_open\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __hdd_hostapd_open(net_dev);
    if (!((errno) != 0)) {
        osif_vdev_cache_command(vdev_sync, (0 as u8));
    }
    osif_vdev_sync_trans_stop(vdev_sync);
    return errno;
}

// source line 607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_hostapd_stop_no_trans(mut dev: *mut net_device) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((16 as i32)) as u16), (((255 as i32)) as u8), (0 as u32));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_hostapd_stop_no_trans\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    hdd_stop_adapter(hdd_ctx, adapter);
    hdd_deinit_adapter(hdd_ctx, adapter, ((1 as i32)) != 0);
    clear_bit((((2 as i32)) as i64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *mut u64));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d Disabling queues\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
    wlan_hdd_netif_queue_control(adapter, (((4 as i32)) as u32), (((1 as i32)) as u32));
    if (!(hdd_is_any_interface_open(hdd_ctx))) {
        hdd_psoc_idle_timer_start(hdd_ctx);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_hostapd_stop(mut net_dev: *mut net_device) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_trans_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_hostapd_stop\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        if !(vdev_sync).is_null() {
            osif_vdev_cache_command(vdev_sync, (((1 as i32)) as u8));
        }
        return errno;
    }
    errno = hdd_hostapd_stop_no_trans(net_dev);
    osif_vdev_sync_trans_stop(vdev_sync);
    return errno;
}

// source line 685
unsafe extern "C" fn hdd_hostapd_uninit(mut dev: *mut net_device) {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((*(adapter)).magic) != ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid magic\0".as_ptr()) as *const u8), ((b"hdd_hostapd_uninit\0".as_ptr()) as *const u8));
        return;
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL hdd_ctx\0".as_ptr()) as *const u8), ((b"hdd_hostapd_uninit\0".as_ptr()) as *const u8));
        return;
    }
    hdd_deinit_adapter(hdd_ctx, adapter, ((1 as i32)) != 0);
    (*(adapter)).magic = (0 as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 718
unsafe extern "C" fn __hdd_hostapd_change_mtu(mut dev: *mut net_device, mut new_mtu: i32) -> i32 {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    return (0 as i32);
}

// source line 732
unsafe extern "C" fn hdd_hostapd_change_mtu(mut net_dev: *mut net_device, mut new_mtu: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_hostapd_change_mtu\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __hdd_hostapd_change_mtu(net_dev, new_mtu);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_hostapd_change_mtu\0".as_ptr()) as *const u8));
    return errno;
}

// source line 749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_sap_ht2040_mode(mut link_info: *mut wlan_hdd_link_info, mut channel_type: u8) -> u32 {
    let mut qdf_ret_status: u32 = (((16 as i32)) as u32);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"change HT20/40 mode\0".as_ptr()) as *const u8));
    if (((((1 as i32)) as u32)) == ((*(adapter)).device_mode)) {
        mac_handle = (*((*(adapter)).hdd_ctx)).mac_handle;
        if (!(!(mac_handle).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac handle is null\0".as_ptr()) as *const u8), ((b"hdd_set_sap_ht2040_mode\0".as_ptr()) as *const u8));
            return (((5 as i32)) as u32);
        }
        qdf_ret_status = sme_set_ht2040_mode(mac_handle, (*(link_info)).vdev_id, channel_type, ((1 as i32)) != 0);
        if ((qdf_ret_status) == ((((16 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to change HT20/40 mode\0".as_ptr()) as *const u8), ((b"hdd_set_sap_ht2040_mode\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 775
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_sap_ht2040_mode(mut link_info: *mut wlan_hdd_link_info, mut channel_type: *mut u32) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"get HT20/40 mode vdev_id %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
    if (((*(adapter)).device_mode) == ((((1 as i32)) as u32))) {
        mac_handle = (*((*(adapter)).hdd_ctx)).mac_handle;
        if (!(!(mac_handle).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac handle is null\0".as_ptr()) as *const u8), ((b"hdd_get_sap_ht2040_mode\0".as_ptr()) as *const u8));
            return status;
        }
        status = sme_get_ht2040_mode(mac_handle, (*(link_info)).vdev_id, channel_type);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get HT20/40 mode\0".as_ptr()) as *const u8), ((b"hdd_get_sap_ht2040_mode\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

// source line 811
unsafe extern "C" fn __hdd_hostapd_set_mac_address(mut dev: *mut net_device, mut addr: *mut core::ffi::c_void) -> i32 {
    let mut psta_mac_addr: *mut sockaddr = ((addr) as *mut sockaddr);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut adapter_temp: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = (0 as i32);
    let mut eht_capab: bool = false;
    let mut mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut mld_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_hostapd_set_mac_address\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (ret)) {
        return ret;
    }
    qdf_mem_copy((((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(psta_mac_addr)).sa_data)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    adapter_temp = hdd_get_adapter_by_macaddr(hdd_ctx, (((&raw mut (mac_addr).bytes)) as *mut u8));
    if !(adapter_temp).is_null() {
        if (!((qdf_str_cmp((((((&raw mut (*((*(adapter_temp)).dev)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(dev)).name)) as *mut u8)) as *const u8))) != 0)) {
            return (0 as i32);
        }
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s adapter exist with same address %pM\0".as_ptr()) as *const u8), ((b"__hdd_hostapd_set_mac_address\0".as_ptr()) as *const u8), (((&raw mut (*((*(adapter_temp)).dev)).name)) as *mut u8), (((&raw mut (mac_addr).bytes)) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    if qdf_is_macaddr_zero((((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAC is all zero\0".as_ptr()) as *const u8), ((b"__hdd_hostapd_set_mac_address\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if qdf_is_macaddr_broadcast((((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAC is Broadcast\0".as_ptr()) as *const u8), ((b"__hdd_hostapd_set_mac_address\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if qdf_is_macaddr_group((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAC is Multicast\0".as_ptr()) as *const u8), ((b"__hdd_hostapd_set_mac_address\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Changing MAC to %pM of interface %s \0".as_ptr()) as *const u8), (((&raw mut (mac_addr).bytes)) as *mut u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if !((*((*(adapter)).deflink)).vdev).is_null() {
        if (!(hdd_is_dynamic_set_mac_addr_allowed(adapter))) {
            return ((524 as i32)).wrapping_neg();
        }
        ucfg_psoc_mlme_get_11be_capab((*(hdd_ctx)).psoc, (((&raw mut (eht_capab))) as *mut bool));
        if (((((eht_capab) as i32)) != 0) && ((((hdd_mlo_adapter_info::__bf_get_is_ml_adapter((((&raw mut (*(adapter)).mlo_adapter_info)) as *const hdd_mlo_adapter_info))) as i32)) != 0)) {
            qdf_copy_macaddr((((&raw mut (mld_addr))) as *mut qdf_mac_addr), (((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        } else {
            qdf_zero_macaddr((((&raw mut (mld_addr))) as *mut qdf_mac_addr));
        }
        ret = hdd_dynamic_mac_address_set((*(adapter)).deflink, mac_addr, mld_addr, ((0 as i32)) != 0, ((0 as i32)) != 0);
        if (ret) != 0 {
            return ret;
        }
    }
    hdd_set_mld_address(adapter, (((((&raw mut (mac_addr))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    hdd_update_dynamic_mac(hdd_ctx, (((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr), (((&raw mut (mac_addr))) as *mut qdf_mac_addr));
    ucfg_dp_update_intf_mac((*(hdd_ctx)).psoc, (((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr), (((&raw mut (mac_addr))) as *mut qdf_mac_addr), (*((*(adapter)).deflink)).vdev);
    memcpy((((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(psta_mac_addr)).sa_data)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
    qdf_net_update_net_device_dev_addr(dev, (((((&raw mut (*(psta_mac_addr)).sa_data)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 894
unsafe extern "C" fn hdd_hostapd_set_mac_address(mut net_dev: *mut net_device, mut addr: *mut core::ffi::c_void) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start(net_dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_hostapd_set_mac_address\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __hdd_hostapd_set_mac_address(net_dev, addr);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_hostapd_set_mac_address\0".as_ptr()) as *const u8));
    return errno;
}

// source line 910
unsafe extern "C" fn hdd_clear_sta(mut adapter: *mut hdd_adapter, mut sta_info: *mut hdd_station_info) {
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut del_sta_params: csr_del_sta_params = core::mem::zeroed::<csr_del_sta_params>();
    ap_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx);
    if qdf_is_macaddr_broadcast((((((&raw mut (*(sta_info)).sta_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        return;
    }
    wlansap_populate_del_sta_params((((((&raw mut ((*(sta_info)).sta_mac).bytes)) as *mut u8)) as *const u8), (((3 as i32)) as u16), (((10 as i32)) as u8), (((&raw mut (del_sta_params))) as *mut csr_del_sta_params));
    hdd_softap_sta_disassoc(adapter, (((&raw mut (del_sta_params))) as *mut csr_del_sta_params));
}

// source line 929
unsafe extern "C" fn hdd_clear_all_sta(mut adapter: *mut hdd_adapter) {
    let mut sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut tmp: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(adapter)).dev)).name)) as *mut u8));
    {
        { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_clear_all_sta\0".as_ptr()) as *const u8)); hdd_get_front_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info)) }; (if !(sta_info).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, ((0 as i32)) != 0, (((15 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((15 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_clear_all_sta\0".as_ptr()) as *const u8)); { let __v: *mut hdd_station_info = tmp; sta_info = __v; __v } }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((15 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) }; }
            if !(!(sta_info).is_null()) { break '__kf_loop_1; }
            hdd_clear_sta(adapter, sta_info);
            hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((15 as i32)) as u32));
        }
    }
}

// source line 943
unsafe extern "C" fn hdd_stop_bss_link(mut link_info: *mut wlan_hdd_link_info) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut errno: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    hdd_ctx = (*(adapter)).hdd_ctx;
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_stop_bss_link\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        status = wlansap_stop_bss((*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context);
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Deleting SAP/P2P link!!!!!!\0".as_ptr()) as *const u8));
        }
        clear_bit((((1 as i32)) as i64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *mut u64));
        policy_mgr_decr_session_set_pcl((*(hdd_ctx)).psoc, (*(adapter)).device_mode, (*(link_info)).vdev_id);
        hdd_green_ap_start_state_mc(hdd_ctx, (*(adapter)).device_mode, ((0 as i32)) != 0);
        errno = (if ((status) == ((0 as u32))) { (0 as i32) } else { ((16 as i32)).wrapping_neg() });
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return errno;
}

// source line 977
unsafe extern "C" fn wlan_hdd_set_chandef_320mhz(mut chandef: *mut cfg80211_chan_def, mut chan: *mut wlan_channel) {
    if (((*(chan)).ch_width) != ((((7 as i32)) as u32))) {
        return;
    }
    (*(chandef)).width = (((13 as i32)) as u32);
    if ((*(chan)).ch_cfreq2) != 0 {
        (*(chandef)).center_freq1 = (*(chan)).ch_cfreq2;
    }
}

// source line 988
unsafe extern "C" fn wlan_hdd_set_chandef_width(mut chandef: *mut cfg80211_chan_def, mut width: u32) {
    if ((width) == ((((7 as i32)) as u32))) {
        (*(chandef)).width = (((13 as i32)) as u32);
    }
}

// source line 995
#[inline(always)]
unsafe extern "C" fn wlan_hdd_is_chwidth_320mhz(mut ch_width: u32) -> bool {
    return ((ch_width) == ((((7 as i32)) as u32)));
}

// source line 1001
unsafe extern "C" fn wlan_hdd_get_puncture_bitmap(mut link_info: *mut wlan_hdd_link_info) -> u16 {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut ap_ctx: *mut hdd_ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))) {
        return (*(ap_ctx)).reg_punc_bitmap;
    }
    return (0 as u16);
}

// source line 1036
unsafe extern "C" fn hdd_create_chandef(mut adapter: *mut hdd_adapter, mut wlan_chan: *mut wlan_channel, mut chandef: *mut cfg80211_chan_def) -> u32 {
    let mut chan: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    let mut channel_type: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    let mut legacy_phymode: bool = ((1 as i32)) != 0;
    freq = (((*(wlan_chan)).ch_freq) as u32);
    chan = ieee80211_get_channel(((*(adapter)).wdev).wiphy, ((freq) as i32));
    if (!(!(chan).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input frequency %d for channel conversion\0".as_ptr()) as *const u8), ((b"hdd_create_chandef\0".as_ptr()) as *const u8), freq);
        return (((16 as i32)) as u32);
    }
    if ((((((({ let mut mode: u32 = (*(wlan_chan)).ch_phymode;
((((((((((((((mode) == ((((5 as i32)) as u32)))) || (((mode) == ((((6 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((10 as i32)) as u32)))))) as i32) }) != 0) || (({ let mut mode: u32 = (*(wlan_chan)).ch_phymode;
((((((((((((((((((((((mode) == ((((11 as i32)) as u32)))) || (((mode) == ((((12 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((20 as i32)) as u32)))))) as i32) }) != 0))) || (({ let mut mode: u32 = (*(wlan_chan)).ch_phymode;
((((((((((((((((((((((mode) == ((((21 as i32)) as u32)))) || (((mode) == ((((22 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) as i32) }) != 0))) || (({ let mut mode: u32 = (*(wlan_chan)).ch_phymode;
((((((((((((((((((((((mode) == ((((31 as i32)) as u32)))) || (((mode) == ((((32 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((37 as i32)) as u32)))))) || (((mode) == ((((38 as i32)) as u32)))))) || (((mode) == ((((39 as i32)) as u32)))))) || (((mode) == ((((40 as i32)) as u32)))))) as i32) }) != 0)) {
        legacy_phymode = ((0 as i32)) != 0;
    }
    if legacy_phymode {
        channel_type = (0 as u32);
    } else {
        if (((!(((*(wlan_chan)).ch_cfreq1) != 0))) || ((((*(wlan_chan)).ch_cfreq1) == ((((*(wlan_chan)).ch_freq) as u32))))) {
            channel_type = (((1 as i32)) as u32);
        } else {
            if (((*(wlan_chan)).ch_cfreq1) > ((((*(wlan_chan)).ch_freq) as u32))) {
                channel_type = (((3 as i32)) as u32);
            } else {
                channel_type = (((2 as i32)) as u32);
            }
        }
    }
    cfg80211_chandef_create(chandef, chan, channel_type);
    match (((*(wlan_chan)).ch_width) as i128) {
        2 => '__kf_sw_1: {
            (*(chandef)).width = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(chandef)).width = (((4 as i32)) as u32);
            if ((*(wlan_chan)).ch_cfreq2) != 0 {
                (*(chandef)).center_freq2 = (*(wlan_chan)).ch_cfreq2;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(chandef)).width = (((5 as i32)) as u32);
            if ((*(wlan_chan)).ch_cfreq2) != 0 {
                (*(chandef)).center_freq1 = (*(wlan_chan)).ch_cfreq2;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    wlan_hdd_set_chandef_320mhz(chandef, wlan_chan);
    if (((((*(wlan_chan)).ch_width) == ((((2 as i32)) as u32)))) || ((((*(wlan_chan)).ch_width) == ((((4 as i32)) as u32))))) {
        if ((*(wlan_chan)).ch_cfreq1) != 0 {
            (*(chandef)).center_freq1 = (*(wlan_chan)).ch_cfreq1;
        }
    }
    return (0 as u32);
}

// source line 1106
unsafe extern "C" fn hdd_chan_change_notify_update(mut link_info: *mut wlan_hdd_link_info) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_id: u16 = 0 as u16;
    let mut assoc_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut status: u32 = 0 as u32;
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut chandef: cfg80211_chan_def = core::mem::zeroed::<cfg80211_chan_def>();
    let mut puncture_bitmap: u16 = 0 as u16;
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_exit: {
        adapter = (*(link_info)).adapter;
        mac_handle = (*((*(adapter)).hdd_ctx)).mac_handle;
        link_id = (0 as u16);
        status = (0 as u32);
        puncture_bitmap = (0 as u16);
        if (!(!(mac_handle).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac_handle is NULL\0".as_ptr()) as *const u8), ((b"hdd_chan_change_notify_update\0".as_ptr()) as *const u8));
            return;
        }
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_chan_change_notify_update\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return;
        }
        dev = (*(adapter)).dev;
        vdev_id = wlan_vdev_get_id(vdev);
        wlan_twt_concurrency_update((*(adapter)).hdd_ctx);
        hdd_wiphy_lock((core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy), (*(dev)).ieee80211_ptr);
        if ((wlan_vdev_mlme_is_active(vdev)) != ((0 as u32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d mode %d not UP\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(adapter)).device_mode);
            break '__lbl_exit;
        }
        if (((((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32)))))) && ((!(ucfg_cm_is_vdev_active(vdev))))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d is not connected\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_exit;
        }
        if wlan_vdev_mlme_is_mlo_vdev(vdev) {
            link_id = ((wlan_vdev_get_link_id(vdev)) as u16);
        }
        chan = wlan_vdev_get_active_channel(vdev);
        if (!(!(chan).is_null())) {
            break '__lbl_exit;
        }
        status = hdd_create_chandef(adapter, chan, (((&raw mut (chandef))) as *mut cfg80211_chan_def));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d failed to create channel def\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_exit;
        }
        puncture_bitmap = wlan_hdd_get_puncture_bitmap(link_info);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"notify: link_id %d vdev_id %d chan:%d width:%d freq1:%d freq2:%d punct 0x%x\0".as_ptr()) as *const u8), ((link_id) as i32), ((vdev_id) as i32), (*((chandef).chan)).center_freq, (chandef).width, (chandef).center_freq1, (chandef).center_freq2, ((puncture_bitmap) as i32));
        wlan_cfg80211_ch_switch_notify(dev, (((&raw mut (chandef))) as *mut cfg80211_chan_def), ((link_id) as u32), puncture_bitmap);
    } // label: exit
    hdd_wiphy_unlock((core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy), (*(dev)).ieee80211_ptr);
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_chan_change_notify_update\0".as_ptr()) as *const u8));
}

// source line 1213
#[inline(always)]
unsafe extern "C" fn hdd_radar_event_put_link_id(mut vendor_event: *mut sk_buff, mut link_info: *mut wlan_hdd_link_info) -> i32 {
    return (0 as i32);
}

// source line 1232
unsafe extern "C" fn hdd_send_radar_event(mut link_info: *mut wlan_hdd_link_info, mut event: u32, mut dfs_info: wlan_dfs_info) -> u32 {
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut index: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut data_size: u32 = 0 as u32;
    let mut wiphy: *mut wiphy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_info is NULL\0".as_ptr()) as *const u8), ((b"hdd_send_radar_event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wdev = (((&raw mut (*((*(link_info)).adapter)).wdev)) as *mut wireless_dev);
    wiphy = (*(wdev)).wiphy;
    freq = cds_chan_to_freq((((dfs_info).channel) as u8));
    match ((event) as i128) {
        14 => '__kf_sw_1: {
            index = (((13 as i32)) as u32);
            data_size = (((4u64)) as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            index = (((14 as i32)) as u32);
            data_size = (((4u64)) as u32);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            index = (((17 as i32)) as u32);
            data_size = (((4u64)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (((16 as i32)) as u32);
        },
    }
    vendor_event = cfg80211_vendor_event_alloc(wiphy, wdev, ((((data_size).wrapping_add((((((16 as u64)) as i32)) as u32)))) as i32), ((index) as i32), (3264 as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed for %d\0".as_ptr()) as *const u8), ((b"hdd_send_radar_event\0".as_ptr()) as *const u8), index);
        return (((16 as i32)) as u32);
    }
    ret = ((nla_put_u32(vendor_event, (38 as i32), freq)) as u32);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NL80211_ATTR_WIPHY_FREQ put fail\0".as_ptr()) as *const u8), ((b"hdd_send_radar_event\0".as_ptr()) as *const u8));
        kfree_skb(vendor_event);
        return (((16 as i32)) as u32);
    }
    if (hdd_radar_event_put_link_id(vendor_event, link_info)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: radar event put link_id fail\0".as_ptr()) as *const u8), ((b"hdd_send_radar_event\0".as_ptr()) as *const u8));
        kfree_skb(vendor_event);
        return (((16 as i32)) as u32);
    }
    cfg80211_vendor_event(vendor_event, (3264 as u32));
    return (0 as u32);
}

// source line 1361
unsafe extern "C" fn hdd_handle_acs_scan_event(mut sap_event: *mut sap_event, mut adapter: *mut hdd_adapter) -> u32 {
    return (0 as u32);
}

// source line 1379
unsafe extern "C" fn get_max_rate_vht(mut nss: i32, mut ch_width: i32, mut sgi: i32, mut vht_mcs_map: i32) -> i32 {
    let mut supported_vht_mcs_rate: *const index_vht_data_rate_type = (core::ptr::null_mut::<core::ffi::c_void>() as *const index_vht_data_rate_type);
    let mut vht_max_mcs: u32 = 0 as u32;
    let mut maxrate: i32 = (0 as i32);
    let mut maxidx: i32 = 0 as i32;
    if ((nss) == ((1 as i32))) {
        supported_vht_mcs_rate = (((&raw const (supported_vht_mcs_rate_nss1))) as *const index_vht_data_rate_type);
    } else {
        if ((nss) == ((2 as i32))) {
            supported_vht_mcs_rate = (((&raw const (supported_vht_mcs_rate_nss2))) as *const index_vht_data_rate_type);
        } else {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"nss %d not supported\0".as_ptr()) as *const u8), nss);
            return maxrate;
        }
    }
    vht_max_mcs = ((((vht_mcs_map) & ((3 as i32)))) as u32);
    if ((vht_max_mcs) == ((0 as u32))) {
        maxidx = (7 as i32);
    } else {
        if ((vht_max_mcs) == ((((1 as i32)) as u32))) {
            maxidx = (8 as i32);
        } else {
            if ((vht_max_mcs) == ((((2 as i32)) as u32))) {
                if ((ch_width) == ((0 as i32))) {
                    maxidx = (8 as i32);
                } else {
                    maxidx = (9 as i32);
                }
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vht mcs map %x not supported\0".as_ptr()) as *const u8), ((b"get_max_rate_vht\0".as_ptr()) as *const u8), ((vht_mcs_map) & ((3 as i32))));
                return maxrate;
            }
        }
    }
    if ((ch_width) == ((0 as i32))) {
        maxrate = (((*((((&raw const ((*(supported_vht_mcs_rate).wrapping_offset((maxidx) as isize))).supported_VHT20_rate)) as *const u16)).wrapping_offset((sgi) as isize))) as i32);
    } else {
        if ((ch_width) == ((1 as i32))) {
            maxrate = (((*((((&raw const ((*(supported_vht_mcs_rate).wrapping_offset((maxidx) as isize))).supported_VHT40_rate)) as *const u16)).wrapping_offset((sgi) as isize))) as i32);
        } else {
            if ((ch_width) == ((2 as i32))) {
                maxrate = (((*((((&raw const ((*(supported_vht_mcs_rate).wrapping_offset((maxidx) as isize))).supported_VHT80_rate)) as *const u16)).wrapping_offset((sgi) as isize))) as i32);
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ch_width %d not supported\0".as_ptr()) as *const u8), ((b"get_max_rate_vht\0".as_ptr()) as *const u8), ch_width);
                return maxrate;
            }
        }
    }
    return maxrate;
}

// source line 1444
unsafe extern "C" fn get_max_rate_he(mut nss: i32, mut ch_width: i32, mut sgi_enable: i32, mut he_mcs_map: i32) -> i32 {
    let mut supported_he_mcs_rate: *const index_he_data_rate_type = (core::ptr::null_mut::<core::ffi::c_void>() as *const index_he_data_rate_type);
    let mut he_max_mcs: u32 = 0 as u32;
    let mut maxrate: i32 = (0 as i32);
    let mut maxidx: i32 = 0 as i32;
    let mut sgi: i32 = 0 as i32;
    if ((nss) == ((1 as i32))) {
        supported_he_mcs_rate = (((&raw const (supported_he_mcs_rate_nss1))) as *const index_he_data_rate_type);
    } else {
        if ((nss) == ((2 as i32))) {
            supported_he_mcs_rate = (((&raw const (supported_he_mcs_rate_nss2))) as *const index_he_data_rate_type);
        } else {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"nss %d not supported\0".as_ptr()) as *const u8), nss);
            return maxrate;
        }
    }
    sgi = (if (sgi_enable) != 0 { (0 as i32) } else { (2 as i32) });
    he_max_mcs = ((((he_mcs_map) & ((3 as i32)))) as u32);
    if ((he_max_mcs) == ((0 as u32))) {
        maxidx = (9 as i32);
    } else {
        if ((he_max_mcs) == ((((1 as i32)) as u32))) {
            maxidx = (10 as i32);
        } else {
            if ((he_max_mcs) == ((((2 as i32)) as u32))) {
                maxidx = (11 as i32);
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HE mcs map %x not supported\0".as_ptr()) as *const u8), ((b"get_max_rate_he\0".as_ptr()) as *const u8), ((he_mcs_map) & ((3 as i32))));
                return maxrate;
            }
        }
    }
    if ((ch_width) == ((0 as i32))) {
        maxrate = (((*((((((((&raw const ((*(supported_he_mcs_rate).wrapping_offset((maxidx) as isize))).supported_HE20_rate)) as *const [u16; 3])).wrapping_offset(((0 as i32)) as isize))) as *const u16)).wrapping_offset((sgi) as isize))) as i32);
    } else {
        if ((ch_width) == ((1 as i32))) {
            maxrate = (((*((((((((&raw const ((*(supported_he_mcs_rate).wrapping_offset((maxidx) as isize))).supported_HE40_rate)) as *const [u16; 3])).wrapping_offset(((0 as i32)) as isize))) as *const u16)).wrapping_offset((sgi) as isize))) as i32);
        } else {
            if ((ch_width) == ((2 as i32))) {
                maxrate = (((*((((((((&raw const ((*(supported_he_mcs_rate).wrapping_offset((maxidx) as isize))).supported_HE80_rate)) as *const [u16; 3])).wrapping_offset(((0 as i32)) as isize))) as *const u16)).wrapping_offset((sgi) as isize))) as i32);
            } else {
                if ((((ch_width) == ((3 as i32)))) || (((ch_width) == ((4 as i32))))) {
                    maxrate = (((*((((((((&raw const ((*(supported_he_mcs_rate).wrapping_offset((maxidx) as isize))).supported_HE160_rate)) as *const [u16; 3])).wrapping_offset(((0 as i32)) as isize))) as *const u16)).wrapping_offset((sgi) as isize))) as i32);
                } else {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ch_width %d not supported\0".as_ptr()) as *const u8), ((b"get_max_rate_he\0".as_ptr()) as *const u8), ch_width);
                    return maxrate;
                }
            }
        }
    }
    return maxrate;
}

// source line 1514
unsafe extern "C" fn calculate_max_phy_rate(mut mode: i32, mut nss: i32, mut ch_width: i32, mut sgi: i32, mut supp_idx: i32, mut ext_idx: i32, mut ht_mcs_idx: i32, mut vht_mcs_map: i32) -> i32 {
    let mut supported_mcs_rate: *const index_data_rate_type = (core::ptr::null_mut::<core::ffi::c_void>() as *const index_data_rate_type);
    let mut maxidx: i32 = (12 as i32);
    let mut maxrate: i32 = (0 as i32);
    let mut tmprate: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if ((((supp_idx) != ((255 as i32)))) && (((maxidx) < (supp_idx)))) {
        maxidx = supp_idx;
    }
    if ((((ext_idx) != ((255 as i32)))) && (((maxidx) < (ext_idx)))) {
        maxidx = ext_idx;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((14 as u64)))) { break '__kf_loop_1; }
            if ((((((*((((&raw const (supported_data_rate))) as *const index_data_rate_type)).wrapping_offset((i) as isize))).beacon_rate_index) as i32)) == (maxidx)) {
                maxrate = (((*((((&raw const ((*((((&raw const (supported_data_rate))) as *const index_data_rate_type)).wrapping_offset((i) as isize))).supported_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as i32);
            }
        }
    }
    if ((mode) == ((1 as i32))) {
        maxidx = ht_mcs_idx;
        if ((maxidx) > ((7 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ht_mcs_idx %d is incorrect\0".as_ptr()) as *const u8), ((b"calculate_max_phy_rate\0".as_ptr()) as *const u8), ht_mcs_idx);
            return maxrate;
        }
        if ((nss) == ((1 as i32))) {
            supported_mcs_rate = (((&raw const (supported_mcs_rate_nss1))) as *const index_data_rate_type);
        } else {
            if ((nss) == ((2 as i32))) {
                supported_mcs_rate = (((&raw const (supported_mcs_rate_nss2))) as *const index_data_rate_type);
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nss %d not supported\0".as_ptr()) as *const u8), ((b"calculate_max_phy_rate\0".as_ptr()) as *const u8), nss);
                return maxrate;
            }
        }
        if ((ch_width) == ((0 as i32))) {
            tmprate = (if (sgi) != 0 { (((*((((&raw const ((*(supported_mcs_rate).wrapping_offset((maxidx) as isize))).supported_rate)) as *const u16)).wrapping_offset(((2 as i32)) as isize))) as i32) } else { (((*((((&raw const ((*(supported_mcs_rate).wrapping_offset((maxidx) as isize))).supported_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as i32) });
        } else {
            if ((ch_width) == ((1 as i32))) {
                tmprate = (if (sgi) != 0 { (((*((((&raw const ((*(supported_mcs_rate).wrapping_offset((maxidx) as isize))).supported_rate)) as *const u16)).wrapping_offset(((3 as i32)) as isize))) as i32) } else { (((*((((&raw const ((*(supported_mcs_rate).wrapping_offset((maxidx) as isize))).supported_rate)) as *const u16)).wrapping_offset(((1 as i32)) as isize))) as i32) });
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mode %d ch_width %d\0".as_ptr()) as *const u8), ((b"calculate_max_phy_rate\0".as_ptr()) as *const u8), mode, ch_width);
                return maxrate;
            }
        }
        if ((maxrate) < (tmprate)) {
            maxrate = tmprate;
        }
    }
    if ((mode) == ((2 as i32))) {
        tmprate = get_max_rate_vht(nss, ch_width, sgi, vht_mcs_map);
        if ((maxrate) < (tmprate)) {
            maxrate = tmprate;
        }
    }
    if ((mode) == ((3 as i32))) {
        tmprate = get_max_rate_he(nss, ch_width, sgi, vht_mcs_map);
        if ((maxrate) < (tmprate)) {
            maxrate = tmprate;
        }
    }
    return maxrate;
}

// source line 1598
#[inline(always)]
unsafe extern "C" fn hdd_convert_11ax_phymode_to_dot11mode(mut phymode: i32) -> u32 {
    match ((phymode) as i128) {
        16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 1622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_convert_dot11mode_from_phymode(mut phymode: i32) -> u32 {
    match ((phymode) as i128) {
        0 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 | 3 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        4 | 5 | 6 | 7 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return hdd_convert_11ax_phymode_to_dot11mode(phymode);
        },
    }
    0 as u32
}

// source line 1669
unsafe extern "C" fn hdd_fill_station_info(mut adapter: *mut hdd_adapter, mut event: *mut sap_StationAssocReassocCompleteEvent_s) {
    let mut stainfo: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut cache_sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut oldest_disassoc_sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut oldest_disassoc_sta_ts: u64 = 0 as u64;
    let mut is_dot11_mode_abgn: bool = false;
    let mut temp_sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut tmp: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut sta_list: *mut hdd_sta_info_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_sta_info_obj);
    '__lbl_exit: {
        oldest_disassoc_sta_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
        oldest_disassoc_sta_ts = (0 as u64);
        stainfo = hdd_get_sta_info_by_mac((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((((&raw mut ((*(event)).staMac).bytes)) as *mut u8)) as *const u8), (((16 as i32)) as u32), (((1 as i32)) as u32));
        if (!(!(stainfo).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid stainfo\0".as_ptr()) as *const u8), ((b"hdd_fill_station_info\0".as_ptr()) as *const u8));
            return;
        }
        qdf_mem_copy((((((&raw mut (*(stainfo)).capability)) as *mut u16)) as *mut core::ffi::c_void), (((((&raw mut (*(event)).capability_info)) as *mut sSirMacCapabilityInfo)) as *const core::ffi::c_void), (((2u64)) as u32));
        (*(stainfo)).freq = ((*(event)).chan_info).mhz;
        (*(stainfo)).sta_type = (*(event)).staType;
        (*(stainfo)).dot11_mode = ((hdd_convert_dot11mode_from_phymode(((((*(event)).chan_info).info) as i32))) as u8);
        (*(stainfo)).nss = ((*(event)).chan_info).nss;
        (*(stainfo)).rate_flags = ((*(event)).chan_info).rate_flags;
        (*(stainfo)).ampdu = (*(event)).ampdu;
        (*(stainfo)).sgi_enable = (*(event)).sgi_enable;
        (*(stainfo)).tx_stbc = (*(event)).tx_stbc;
        (*(stainfo)).rx_stbc = (*(event)).rx_stbc;
        (*(stainfo)).ch_width = (*(event)).ch_width;
        (*(stainfo)).mode = (((*(event)).mode) as u8);
        (*(stainfo)).max_supp_idx = (*(event)).max_supp_idx;
        (*(stainfo)).max_ext_idx = (*(event)).max_ext_idx;
        (*(stainfo)).max_mcs_idx = (*(event)).max_mcs_idx;
        (*(stainfo)).max_real_mcs_idx = (*(event)).max_real_mcs_idx;
        (*(stainfo)).rx_mcs_map = (*(event)).rx_mcs_map;
        (*(stainfo)).tx_mcs_map = (*(event)).tx_mcs_map;
        (*(stainfo)).assoc_ts = qdf_system_ticks();
        (*(stainfo)).max_phy_rate = ((calculate_max_phy_rate((((*(stainfo)).mode) as i32), (((*(stainfo)).nss) as i32), (((*(stainfo)).ch_width) as i32), (((*(stainfo)).sgi_enable) as i32), (((*(stainfo)).max_supp_idx) as i32), (((*(stainfo)).max_ext_idx) as i32), (((*(stainfo)).max_mcs_idx) as i32), (((*(stainfo)).rx_mcs_map) as i32))) as u32);
        { let __lp = ((&raw mut (*(stainfo)).max_phy_rate)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((100 as i32)) as u32)); *__lp = __nv; __nv };
        is_dot11_mode_abgn = ((1 as i32)) != 0;
        (*(stainfo)).ecsa_capable = (*(event)).ecsa_capable;
        (*(stainfo)).ext_cap = (*(event)).ext_cap;
        (*(stainfo)).supported_band = (*(event)).supported_band;
        if (((*(event)).vht_caps).present) != 0 {
            (*(stainfo)).vht_present = ((1 as i32)) != 0;
            hdd_copy_vht_caps((((&raw mut (*(stainfo)).vht_caps)) as *mut ieee80211_vht_cap), (((&raw mut (*(event)).vht_caps)) as *mut sDot11fIEVHTCaps));
            { let __lp = ((&raw mut (*(stainfo)).support_mode)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((((*(stainfo)).vht_present) as i32)) << (((1 as i32)) as u32))) as u8))); *__lp = __nv; __nv };
        }
        if (((*(event)).ht_caps).present) != 0 {
            (*(stainfo)).ht_present = ((1 as i32)) != 0;
            hdd_copy_ht_caps((((&raw mut (*(stainfo)).ht_caps)) as *mut ieee80211_ht_cap), (((&raw mut (*(event)).ht_caps)) as *mut sDot11fIEHTCaps));
        }
        { let __lp = ((&raw mut (*(stainfo)).support_mode)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((((*(event)).he_caps_present) as i32)) << (((2 as i32)) as u32))) as u8))); *__lp = __nv; __nv };
        if ((((((*(event)).he_caps_present) as i32)) != 0) && ((!((((((((*(event)).vht_caps).present) as i32)) != 0) || ((((((*(event)).ht_caps).present) as i32)) != 0)))))) {
            is_dot11_mode_abgn = ((0 as i32)) != 0;
        }
        { let __lp = ((&raw mut (*(stainfo)).support_mode)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((((*(event)).eht_caps_present) as i32)) << (((4 as i32)) as u32))) as u8))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(stainfo)).support_mode)) as *mut u8; let __old = *__lp; let __nv = (__old | (((((is_dot11_mode_abgn) as i32)) as u8))); *__lp = __nv; __nv };
        (*(stainfo)).dhcp_phase = (0 as u32);
        (*(stainfo)).dhcp_nego_status = (0 as u32);
        if ((*(event)).ies_len) != 0 {
            __qdf_mem_free(((((*(stainfo)).assoc_req_ies).ptr) as *mut core::ffi::c_void));
            ((*(stainfo)).assoc_req_ies).len = (0 as u32);
            ((*(stainfo)).assoc_req_ies).ptr = ((__qdf_mem_malloc((((*(event)).ies_len) as u64), ((b"hdd_fill_station_info\0".as_ptr()) as *const u8), (((1760 as i32)) as u32))) as *mut u8);
            if !(((*(stainfo)).assoc_req_ies).ptr).is_null() {
                qdf_mem_copy(((((*(stainfo)).assoc_req_ies).ptr) as *mut core::ffi::c_void), (((*(event)).ies) as *const core::ffi::c_void), (*(event)).ies_len);
                ((*(stainfo)).assoc_req_ies).len = (*(event)).ies_len;
            }
        }
        qdf_mem_copy((((((&raw mut (*(stainfo)).mld_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(event)).sta_mld)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        cache_sta_info = hdd_get_sta_info_by_mac((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((((&raw mut ((*(event)).staMac).bytes)) as *mut u8)) as *const u8), (((16 as i32)) as u32), (((1 as i32)) as u32));
        if (!(!(cache_sta_info).is_null())) {
            cache_sta_info = ((__qdf_mem_malloc((512u64), ((b"hdd_fill_station_info\0".as_ptr()) as *const u8), (((1777 as i32)) as u32))) as *mut hdd_station_info);
            if (!(!(cache_sta_info).is_null())) {
                break '__lbl_exit;
            }
            qdf_mem_copy(((cache_sta_info) as *mut core::ffi::c_void), ((stainfo) as *const core::ffi::c_void), (((512u64)) as u32));
            (*(cache_sta_info)).is_attached = ((0 as i32)) != 0;
            ((*(cache_sta_info)).assoc_req_ies).ptr = ((__qdf_mem_malloc((((*(event)).ies_len) as u64), ((b"hdd_fill_station_info\0".as_ptr()) as *const u8), (((1784 as i32)) as u32))) as *mut u8);
            if !(((*(cache_sta_info)).assoc_req_ies).ptr).is_null() {
                qdf_mem_copy(((((*(cache_sta_info)).assoc_req_ies).ptr) as *mut core::ffi::c_void), (((*(event)).ies) as *const core::ffi::c_void), (*(event)).ies_len);
                ((*(cache_sta_info)).assoc_req_ies).len = (*(event)).ies_len;
            }
            qdf_atomic_init((((&raw mut (*(cache_sta_info)).ref_cnt)) as *mut atomic_t));
            if ((qdf_atomic_read((((&raw mut (*(adapter)).cache_sta_count)) as *mut atomic_t))) < ((41 as i32))) {
                hdd_sta_info_attach((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), cache_sta_info);
                qdf_atomic_inc((((&raw mut (*(adapter)).cache_sta_count)) as *mut atomic_t));
            } else {
                tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
                sta_list = (((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"reached max caching, removing oldest\0".as_ptr()) as *const u8));
                {
                    { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).cache_sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_fill_station_info\0".as_ptr()) as *const u8)); hdd_get_front_sta_info_no_lock((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (temp_sta_info))) as *mut *mut hdd_station_info)) }; (if !(temp_sta_info).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), temp_sta_info, ((0 as i32)) != 0, (((16 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), temp_sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((16 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).cache_sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).cache_sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_fill_station_info\0".as_ptr()) as *const u8)); { let __v: *mut hdd_station_info = tmp; temp_sta_info = __v; __v } }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), temp_sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((16 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).cache_sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) }; }
                        if !(!(temp_sta_info).is_null()) { break '__kf_loop_1; }
                        if ((((*(temp_sta_info)).disassoc_ts) != 0) && ((((!((oldest_disassoc_sta_ts) != 0))) || ((((qdf_system_time_after(oldest_disassoc_sta_ts, (*(temp_sta_info)).disassoc_ts)) as i32)) != 0)))) {
                            oldest_disassoc_sta_ts = (*(temp_sta_info)).disassoc_ts;
                            oldest_disassoc_sta_info = temp_sta_info;
                        }
                        hdd_put_sta_info_ref(sta_list, (((&raw mut (temp_sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((16 as i32)) as u32));
                    }
                }
                hdd_sta_info_detach((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (oldest_disassoc_sta_info))) as *mut *mut hdd_station_info));
                hdd_sta_info_attach((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), cache_sta_info);
            }
        } else {
            qdf_copy_macaddr((((&raw mut (*(cache_sta_info)).sta_mac)) as *mut qdf_mac_addr), (((((&raw mut (*(event)).staMac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            qdf_copy_macaddr((((&raw mut (*(cache_sta_info)).mld_addr)) as *mut qdf_mac_addr), (((((&raw mut (*(event)).sta_mld)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            hdd_put_sta_info_ref((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (cache_sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((16 as i32)) as u32));
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"cap %d %d %d %d %d %d %d %d %d %x %d\0".as_ptr()) as *const u8), (((*(stainfo)).ampdu) as i32), (((*(stainfo)).sgi_enable) as i32), (((*(stainfo)).tx_stbc) as i32), (((*(stainfo)).rx_stbc) as i32), (((*(stainfo)).is_qos_enabled) as i32), (*(stainfo)).ch_width, (((*(stainfo)).mode) as i32), (((*(event)).wmmEnabled) as i32), ((((*(event)).chan_info).nss) as i32), ((*(event)).chan_info).rate_flags, (*(stainfo)).max_phy_rate);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"rate info %d %d %d %d %d\0".as_ptr()) as *const u8), (((*(stainfo)).max_supp_idx) as i32), (((*(stainfo)).max_ext_idx) as i32), (((*(stainfo)).max_mcs_idx) as i32), (((*(stainfo)).rx_mcs_map) as i32), (((*(stainfo)).tx_mcs_map) as i32));
    } // label: exit
    hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((16 as i32)) as u32));
    return;
}

// source line 1867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_stop_sap_due_to_invalid_channel(mut work: *mut work_struct) {
    let mut link_info: *mut wlan_hdd_link_info = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((6032 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wlan_hdd_link_info) };
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    if (__osif_vdev_sync_op_start((*(adapter)).dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_stop_sap_due_to_invalid_channel\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"work started for sap session[%d]\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
    sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    wlan_hdd_stop_sap(link_info);
    wlansap_cleanup_cac_timer(sap_ctx);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"work finished for sap\0".as_ptr()) as *const u8));
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_stop_sap_due_to_invalid_channel\0".as_ptr()) as *const u8));
}

// source line 1903
unsafe extern "C" fn hdd_hostapd_apply_action_oui(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut event: *mut sap_StationAssocReassocCompleteEvent_s) {
    let mut found: bool = false;
    let mut freq: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    let mut attr: action_oui_search_attr = { let mut __init: action_oui_search_attr = core::mem::zeroed();
__init.ie_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    let mut status: u32 = 0 as u32;
    ch_width = (*(event)).ch_width;
    if ((ch_width) != ((0 as u32))) {
        return;
    }
    freq = ((*(event)).chan_info).mhz;
    if wlan_reg_is_24ghz_ch_freq(freq) {
        (attr).enable_2g = ((1 as i32)) != 0;
    } else {
        if wlan_reg_is_5ghz_ch_freq(freq) {
            (attr).enable_5g = ((1 as i32)) != 0;
        } else {
            return;
        }
    }
    mode = (*(event)).mode;
    if (((((((*(event)).vht_caps).present) as i32)) != 0) && (((mode) == ((((2 as i32)) as u32))))) {
        (attr).vht_cap = ((1 as i32)) != 0;
    } else {
        if (((((((*(event)).ht_caps).present) as i32)) != 0) && (((mode) == ((((1 as i32)) as u32))))) {
            (attr).ht_cap = ((1 as i32)) != 0;
        }
    }
    (attr).mac_addr = (((((&raw mut (*(event)).staMac)) as *mut qdf_mac_addr)) as *mut u8);
    found = ucfg_action_oui_search((*(hdd_ctx)).psoc, (((&raw mut (attr))) as *mut action_oui_search_attr), (((6 as i32)) as u32));
    if (!(found)) {
        return;
    }
    status = sme_set_peer_param((attr).mac_addr, (((29 as i32)) as u32), (((1 as i32)) as u32), (((*((*(adapter)).deflink)).vdev_id) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to disable aggregation for peer\0".as_ptr()) as *const u8), ((b"hdd_hostapd_apply_action_oui\0".as_ptr()) as *const u8));
    }
}

// source line 1947
unsafe extern "C" fn hdd_hostapd_set_sap_key(mut adapter: *mut hdd_adapter) {
    let mut crypto_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut key_index: u8 = 0 as u8;
    {
        key_index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = key_index; let __nv = (__old).wrapping_add(1); key_index = __nv; __nv }; }
            if !(((((key_index) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            crypto_key = wlan_crypto_get_key((*((*(adapter)).deflink)).vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), key_index);
            if (!(!(crypto_key).is_null())) {
                continue '__kf_loop_1;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"key idx %d\0".as_ptr()) as *const u8), ((key_index) as i32));
            ucfg_crypto_set_key_req((*((*(adapter)).deflink)).vdev, crypto_key, (((1 as i32)) as u32));
            wma_update_set_key((*((*(adapter)).deflink)).vdev_id, ((0 as i32)) != 0, key_index, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (*(crypto_key)).cipher_type);
        }
    }
}

// source line 1968
unsafe extern "C" fn hdd_fill_channel_change_puncture(mut ap_ctx: *mut hdd_ap_ctx, mut sap_ch_param: *mut ch_params) {
    (*(ap_ctx)).reg_punc_bitmap = (*(sap_ch_param)).reg_punc_bitmap;
}

// source line 1989
unsafe extern "C" fn hdd_hostapd_chan_change(mut link_info: *mut wlan_hdd_link_info, mut sap_event: *mut sap_event) -> u32 {
    let mut sap_ch_param: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut phy_mode: u32 = 0 as u32;
    let mut legacy_phymode: bool = false;
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut sap_chan_selected: *mut sap_ch_selected_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_selected_s);
    let mut sap_config: *mut sap_config = (((&raw mut (((*(link_info)).session).ap).sap_config)) as *mut sap_config);
    let mut ap_ctx: *mut hdd_ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    if (((*(sap_event)).sapHddEventCode) == ((((24 as i32)) as u32))) {
        sap_chan_selected = (((&raw mut (((*(sap_event)).sapevt).sap_chan_cng_rsp).sap_ch_selected)) as *mut sap_ch_selected_s);
    } else {
        sap_chan_selected = (((&raw mut ((*(sap_event)).sapevt).sap_ch_selected)) as *mut sap_ch_selected_s);
    }
    (sap_ch_param).ch_width = (((*(sap_chan_selected)).ch_width) as u32);
    (sap_ch_param).mhz_freq_seg0 = (((*(sap_chan_selected)).vht_seg0_center_ch_freq) as u32);
    (sap_ch_param).mhz_freq_seg1 = (((*(sap_chan_selected)).vht_seg1_center_ch_freq) as u32);
    if sap_phymode_is_eht((*(sap_config)).SapHw_mode) {
        wlan_reg_set_create_punc_bitmap((((&raw mut (sap_ch_param))) as *mut ch_params), ((1 as i32)) != 0);
    }
    wlan_reg_set_channel_params_for_pwrmode((*(hdd_ctx)).pdev, (*(sap_chan_selected)).pri_ch_freq, (*(sap_chan_selected)).ht_sec_ch_freq, (((&raw mut (sap_ch_param))) as *mut ch_params), (0 as i32));
    phy_mode = wlan_sap_get_phymode((*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context);
    match ((phy_mode) as i128) {
        16 | 64 | 256 | 512 | 2048 | 4096 | 8192 | 16384 => '__kf_sw_1: {
            legacy_phymode = ((0 as i32)) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            legacy_phymode = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    hdd_fill_channel_change_puncture(ap_ctx, (((&raw mut (sap_ch_param))) as *mut ch_params));
    ((*(link_info)).ch_chng_info).ch_chng_type = (((1 as i32)) as u32);
    qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(link_info)).ch_chng_info).chan_change_notify_work)) as *mut __qdf_work_t));
    return (0 as u32);
}

// source line 2049
#[inline(always)]
unsafe extern "C" fn hdd_hostapd_update_beacon_country_ie(mut adapter: *mut hdd_adapter) {
    let mut sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut tmp: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut attr: action_oui_search_attr = core::mem::zeroed::<action_oui_search_attr>();
    let mut status: u32 = 0 as u32;
    let mut found: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
                attr = { let mut __init: action_oui_search_attr = core::mem::zeroed();
__init.ie_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
                found = ((0 as i32)) != 0;
                if (!(!(adapter).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid adapter\0".as_ptr()) as *const u8), ((b"hdd_hostapd_update_beacon_country_ie\0".as_ptr()) as *const u8));
                    return;
                }
                hdd_ctx = (*(adapter)).hdd_ctx;
                if (!(!(hdd_ctx).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is null\0".as_ptr()) as *const u8), ((b"hdd_hostapd_update_beacon_country_ie\0".as_ptr()) as *const u8));
                    return;
                }
                ap_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx);
                { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_hostapd_update_beacon_country_ie\0".as_ptr()) as *const u8)); hdd_get_front_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info)) }; (if !(sta_info).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, ((0 as i32)) != 0, (((17 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((17 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(!(sta_info).is_null())) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (!((((*(sta_info)).assoc_req_ies).len) != 0)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                qdf_mem_zero((((((&raw mut (attr))) as *mut action_oui_search_attr)) as *mut core::ffi::c_void), (((32u64)) as u32));
                (attr).ie_data = ((*(sta_info)).assoc_req_ies).ptr;
                (attr).ie_length = ((*(sta_info)).assoc_req_ies).len;
                found = ucfg_action_oui_search((*(hdd_ctx)).psoc, (((&raw mut (attr))) as *mut action_oui_search_attr), (((19 as i32)) as u32));
                if found {
                    if (!((*(ap_ctx)).country_ie_updated)) {
                        status = sme_update_beacon_country_ie((*(hdd_ctx)).mac_handle, (*((*(adapter)).deflink)).vdev_id, ((1 as i32)) != 0);
                        if ((status) == ((0 as u32))) {
                            (*(ap_ctx)).country_ie_updated = ((1 as i32)) != 0;
                        } else {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to update country ie\0".as_ptr()) as *const u8), ((b"hdd_hostapd_update_beacon_country_ie\0".as_ptr()) as *const u8));
                        }
                    }
                    hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((17 as i32)) as u32));
                    if !(tmp).is_null() {
                        hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (tmp))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((17 as i32)) as u32));
                    }
                    return;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: release_ref
            2 => {
                hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((17 as i32)) as u32));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_hostapd_update_beacon_country_ie\0".as_ptr()) as *const u8)); { let __v: *mut hdd_station_info = tmp; sta_info = __v; __v } }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((17 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                if (*(ap_ctx)).country_ie_updated {
                    status = sme_update_beacon_country_ie((*(hdd_ctx)).mac_handle, (*((*(adapter)).deflink)).vdev_id, ((0 as i32)) != 0);
                    if ((status) == ((0 as u32))) {
                        (*(ap_ctx)).country_ie_updated = ((0 as i32)) != 0;
                    } else {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to update country ie\0".as_ptr()) as *const u8), ((b"hdd_hostapd_update_beacon_country_ie\0".as_ptr()) as *const u8));
                    }
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 2168
unsafe extern "C" fn hdd_hostapd_sap_fill_peer_ml_info(mut link_info: *mut wlan_hdd_link_info, mut sta_info: *mut station_info, mut peer_mac: *mut u8) {
    let mut is_mlo_vdev: bool = false;
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((5 as i32)) as u32), ((b"hdd_hostapd_sap_fill_peer_ml_info\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get link id, VDEV NULL\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_fill_peer_ml_info\0".as_ptr()) as *const u8));
        return;
    }
    is_mlo_vdev = wlan_vdev_mlme_is_mlo_vdev(vdev);
    if (!(is_mlo_vdev)) {
        (*(sta_info)).assoc_link_id = ((((1 as i32)).wrapping_neg()) as u8);
        __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"hdd_hostapd_sap_fill_peer_ml_info\0".as_ptr()) as *const u8));
        return;
    }
    (*(sta_info)).assoc_link_id = wlan_vdev_get_link_id(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"hdd_hostapd_sap_fill_peer_ml_info\0".as_ptr()) as *const u8));
    sta_peer = wlan_objmgr_get_peer_by_mac((*((*(adapter)).hdd_ctx)).psoc, peer_mac, (((5 as i32)) as u32));
    if (!(!(sta_peer).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer not found with MAC %pM\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_fill_peer_ml_info\0".as_ptr()) as *const u8), peer_mac);
        return;
    }
    qdf_mem_copy((((((&raw mut (*(sta_info)).mld_addr)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_peer_mlme_get_mldaddr(sta_peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = ucfg_mlme_peer_get_assoc_rsp_ies(sta_peer, (((&raw mut (*(sta_info)).assoc_resp_ies)) as *mut *const u8), (((&raw mut (*(sta_info)).assoc_resp_ies_len)) as *mut u64));
    wlan_objmgr_peer_release_ref(sta_peer, (((5 as i32)) as u32));
    (*(sta_info)).mlo_params_valid = ((1 as i32)) != 0;
}

// source line 2223
unsafe extern "C" fn hdd_hostapd_check_channel_post_csa(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) {
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut sap_cnt: u8 = 0 as u8;
    let mut qdf_status: u32 = (0 as u32);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut ch_valid: bool = false;
    ap_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx);
    sap_ctx = (*((((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap ctx is null\0".as_ptr()) as *const u8), ((b"hdd_hostapd_check_channel_post_csa\0".as_ptr()) as *const u8));
        return;
    }
    ch_valid = wlansap_validate_channel_post_csa((*(hdd_ctx)).mac_handle, sap_ctx);
    if (((((*((*(ap_ctx)).sap_context)).csa_reason) == ((((6 as i32)) as u32)))) || ((!(ch_valid)))) {
        qdf_status = hdd_unsafe_channel_restart_sap(hdd_ctx);
    } else {
        if (((*((*(ap_ctx)).sap_context)).csa_reason) == ((((10 as i32)) as u32))) {
            qdf_status = hdd_dcs_hostapd_set_chan(hdd_ctx, (*((*(adapter)).deflink)).vdev_id, (*(ap_ctx)).operating_chan_freq);
        }
    }
    if ((qdf_status) == ((((24 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"csa is pending with reason %d\0".as_ptr()) as *const u8), (*((*(ap_ctx)).sap_context)).csa_reason);
        return;
    }
    qdf_status = policy_mgr_nan_sap_post_enable_conc_check((*(hdd_ctx)).psoc);
    if ((qdf_status) == ((((24 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"csa is pending by nan sap conc\0".as_ptr()) as *const u8));
        return;
    }
    qdf_status = policy_mgr_check_sap_go_force_scc((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev, (*((*(ap_ctx)).sap_context)).csa_reason);
    if ((qdf_status) == ((((24 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"csa is pending by sap go force scc\0".as_ptr()) as *const u8));
        return;
    }
    sap_cnt = ((policy_mgr_get_beaconing_mode_count((*(hdd_ctx)).psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as u8);
    if ((((sap_cnt) as i32)) > ((1 as i32))) {
        policy_mgr_check_concurrent_intf_and_restart_sap((*(hdd_ctx)).psoc, ((((*(ap_ctx)).sap_config).acs_cfg).acs_mode) != 0);
        policy_mgr_trigger_roam_for_sta_sap_mcc_non_dbs((*(hdd_ctx)).psoc);
    }
}

// source line 2299
unsafe extern "C" fn hdd_copy_chan_params(mut pdev: *mut wlan_objmgr_pdev, mut ch_params: *mut ch_params, mut chan_info: *mut wlan_channel, mut freq: u32) {
    (*(chan_info)).ch_freq = ((freq) as u16);
    (*(chan_info)).ch_ieee = wlan_reg_freq_to_chan(pdev, (((*(chan_info)).ch_freq) as u32));
    (*(chan_info)).ch_flagext = (0 as u16);
    if wlan_reg_is_dfs_for_freq(pdev, (((*(chan_info)).ch_freq) as u32)) {
        { let __lp = ((&raw mut (*(chan_info)).ch_flagext)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u16))); *__lp = __nv; __nv };
    }
    (*(chan_info)).ch_width = (*(ch_params)).ch_width;
    (*(chan_info)).ch_freq_seg1 = (*(ch_params)).center_freq_seg0;
    (*(chan_info)).ch_freq_seg2 = (*(ch_params)).center_freq_seg1;
    (*(chan_info)).ch_cfreq1 = (*(ch_params)).mhz_freq_seg0;
    (*(chan_info)).ch_cfreq2 = (*(ch_params)).mhz_freq_seg1;
}

// source line 2325
unsafe extern "C" fn hdd_chan_change_started_notify(mut link_info: *mut wlan_hdd_link_info, mut freq: u32, mut ch_params: *mut ch_params) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_id: u16 = 0 as u16;
    let mut chan: wlan_channel = core::mem::zeroed::<wlan_channel>();
    let mut status: u32 = 0 as u32;
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut chandef: cfg80211_chan_def = core::mem::zeroed::<cfg80211_chan_def>();
    let mut input_punc_bitmap: u16 = 0 as u16;
    let mut vdev_id: u8 = 0 as u8;
    let mut ch_switch_count: i32 = 0 as i32;
    '__lbl_exit: {
        adapter = (*(link_info)).adapter;
        mac_handle = (*((*(adapter)).hdd_ctx)).mac_handle;
        link_id = (0 as u16);
        status = (0 as u32);
        if (!(!(mac_handle).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac_handle is NULL\0".as_ptr()) as *const u8), ((b"hdd_chan_change_started_notify\0".as_ptr()) as *const u8));
            return;
        }
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_chan_change_started_notify\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"hdd_chan_change_started_notify\0".as_ptr()) as *const u8));
            __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_chan_change_started_notify\0".as_ptr()) as *const u8));
            return;
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_chan_change_started_notify\0".as_ptr()) as *const u8));
            __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_chan_change_started_notify\0".as_ptr()) as *const u8));
            return;
        }
        dev = (*(adapter)).dev;
        vdev_id = wlan_vdev_get_id(vdev);
        hdd_wiphy_lock((core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy), (*(dev)).ieee80211_ptr);
        if ((((wlan_vdev_mlme_is_active(vdev)) != ((0 as u32)))) && (((wlan_vdev_is_restart_progress(vdev)) != ((0 as u32))))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d mode %d not UP\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(adapter)).device_mode);
            break '__lbl_exit;
        }
        hdd_copy_chan_params(pdev, ch_params, (((&raw mut (chan))) as *mut wlan_channel), freq);
        status = hdd_create_chandef(adapter, (((&raw mut (chan))) as *mut wlan_channel), (((&raw mut (chandef))) as *mut cfg80211_chan_def));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d failed to create channel def\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_exit;
        }
        if wlan_vdev_mlme_is_mlo_vdev(vdev) {
            link_id = ((wlan_vdev_get_link_id(vdev)) as u16);
        }
        ucfg_mlme_get_sap_chn_switch_bcn_count(psoc, (((&raw mut (ch_switch_count))) as *mut i32));
        input_punc_bitmap = wlan_reg_get_reg_punc_bitmap(ch_params);
        if (!((input_punc_bitmap) != 0)) {
            input_punc_bitmap = wlan_reg_get_input_punc_bitmap(ch_params);
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"channel switch started notify: link_id %d, vdev_id %d chan:%d width:%d freq1:%d freq2:%d punct 0x%x ch_switch_count %d\0".as_ptr()) as *const u8), ((link_id) as i32), ((vdev_id) as i32), (*((chandef).chan)).center_freq, (chandef).width, (chandef).center_freq1, (chandef).center_freq2, ((input_punc_bitmap) as i32), ch_switch_count);
        wlan_cfg80211_ch_switch_started_notify(dev, (((&raw mut (chandef))) as *mut cfg80211_chan_def), ((link_id) as u32), ((ch_switch_count) as u8), ((0 as i32)) != 0, input_punc_bitmap);
    } // label: exit
    hdd_wiphy_unlock((core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy), (*(dev)).ieee80211_ptr);
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_chan_change_started_notify\0".as_ptr()) as *const u8));
}

// source line 2406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_chan_change_notify_work_handler(mut data: *mut core::ffi::c_void) {
    let mut link_info: *mut wlan_hdd_link_info = ((data) as *mut wlan_hdd_link_info);
    let mut ch_chng_type: u32 = 0 as u32;
    if (!(!(link_info).is_null())) {
        return;
    }
    ch_chng_type = ((*(link_info)).ch_chng_info).ch_chng_type;
    if ((ch_chng_type) == ((0 as u32))) {
        hdd_chan_change_started_notify(link_info, ((*(link_info)).ch_chng_info).freq, (((&raw mut ((*(link_info)).ch_chng_info).ch_params)) as *mut ch_params));
    } else {
        if ((ch_chng_type) == ((((1 as i32)) as u32))) {
            hdd_chan_change_notify_update(link_info);
        }
    }
}

// source line 2426
unsafe extern "C" fn hdd_hostapd_chan_change_started(mut link_info: *mut wlan_hdd_link_info, mut freq: u32, mut ch_params: *mut ch_params) {
    ((*(link_info)).ch_chng_info).freq = freq;
    qdf_mem_copy((((((&raw mut ((*(link_info)).ch_chng_info).ch_params)) as *mut ch_params)) as *mut core::ffi::c_void), ((ch_params) as *const core::ffi::c_void), (((24u64)) as u32));
    ((*(link_info)).ch_chng_info).ch_chng_type = (0 as u32);
    qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(link_info)).ch_chng_info).chan_change_notify_work)) as *mut __qdf_work_t));
}

// source line 2474
unsafe extern "C" fn hdd_sap_is_recv_assoc_link(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut u8) -> bool {
    return ((1 as i32)) != 0;
}

// source line 2482
unsafe extern "C" fn wlan_hdd_cfg80211_new_sta(mut adapter: *mut hdd_adapter, mut mac: *const u8, mut sinfo: *mut station_info) -> u32 {
    let mut wdev: *mut wireless_dev = (((&raw mut (*(adapter)).wdev)) as *mut wireless_dev);
    if (!(!(wdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wdev is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_new_sta\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cfg80211_new_sta(wdev, mac, sinfo, (3264 as u32));
    return (0 as u32);
}

// source line 2499
unsafe extern "C" fn wlan_hdd_cfg80211_del_sta(mut adapter: *mut hdd_adapter, mut mac: *const u8) -> u32 {
    let mut wdev: *mut wireless_dev = (((&raw mut (*(adapter)).wdev)) as *mut wireless_dev);
    if (!(!(wdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wdev is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_del_sta\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cfg80211_del_sta(wdev, mac, (3264 as u32));
    return (0 as u32);
}

// source line 2548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_hostapd_sap_event_cb(mut sap_ctx: *mut sap_context, mut sap_event: *mut sap_event) -> u32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut hostapd_state: *mut hdd_hostapd_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_hostapd_state);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut event_id: u32 = 0 as u32;
    let mut wrqu: iwreq_data = core::mem::zeroed::<iwreq_data>();
    let mut we_custom_event_generic: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut we_event: i32 = 0 as i32;
    let mut sta_id: u8 = 0 as u8;
    let mut qdf_status: u32 = 0 as u32;
    let mut bAuthRequired: bool = false;
    let mut unknownSTAEvent: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut maxAssocExceededEvent: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut we_custom_start_event: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut startBssEvent: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut msg: iw_michaelmicfailure = core::mem::zeroed::<iw_michaelmicfailure>();
    let mut ignoreCAC: u8 = 0 as u8;
    let mut cac_state: bool = false;
    let mut cfg: *mut hdd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_config);
    let mut dfs_info: wlan_dfs_info = core::mem::zeroed::<wlan_dfs_info>();
    let mut con_sap_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut status: u32 = 0 as u32;
    let mut event: *mut sap_StationAssocReassocCompleteEvent_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_StationAssocReassocCompleteEvent_s);
    let mut key_complete: *mut sap_StationSetKeyCompleteEvent_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_StationSetKeyCompleteEvent_s);
    let mut ret: i32 = 0 as i32;
    let mut disassoc_comp: *mut sap_StationDisassocCompleteEvent_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_StationDisassocCompleteEvent_s);
    let mut stainfo: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut cache_stainfo: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut tmp: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut pdev_id: u8 = 0 as u8;
    let mut notify_new_sta: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut dfs_freq: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut alt_pipe: bool = false;
    let mut is_last_sta_info: bool = false;
    let mut new_chan_freq: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut sta_info: *mut station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut station_info);
    let mut ies_len: u32 = 0 as u32;
    let mut we_custom_event: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut stopBssEvent: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut event_len: i32 = 0 as i32;
    '__lbl_stopbss: {
        we_custom_event_generic = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        we_event = (0 as i32);
        bAuthRequired = ((1 as i32)) != 0;
        unknownSTAEvent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        maxAssocExceededEvent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        we_custom_start_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ignoreCAC = (0 as u8);
        cac_state = ((0 as i32)) != 0;
        cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_config);
        status = (0 as u32);
        ret = (0 as i32);
        tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
        notify_new_sta = ((1 as i32)) != 0;
        sta_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
        is_last_sta_info = ((1 as i32)) != 0;
        link_info = (((*(sap_ctx)).user_context) as *mut wlan_hdd_link_info);
        if (!(!(link_info).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid link info\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        adapter = (*(link_info)).adapter;
        if (((!(!(adapter).is_null()))) || ((((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32)) != ((*(adapter)).magic)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid adapter or adapter has invalid magic\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        dev = (*(adapter)).dev;
        if (!(!(dev).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dev is null\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        hostapd_state = (((&raw mut (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).hostapd_state)) as *mut hdd_hostapd_state);
        ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
        if (!(!(sap_event).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_event is null\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        event_id = (*(sap_event)).sapHddEventCode;
        memset((((((&raw mut (wrqu))) as *mut iwreq_data)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        hdd_ctx = (*(adapter)).hdd_ctx;
        if (!(!(hdd_ctx).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is null\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        cfg = (*(hdd_ctx)).config;
        if (!(!(cfg).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD config is null\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        mac_handle = (*(hdd_ctx)).mac_handle;
        (dfs_info).channel = ((wlan_reg_freq_to_chan((*(hdd_ctx)).pdev, (*(ap_ctx)).operating_chan_freq)) as u16);
        wlan_reg_get_cc_and_src((*(hdd_ctx)).psoc, (((&raw mut (dfs_info).country_code)) as *mut u8));
        sta_id = (((((*(sap_event)).sapevt).sapStartBssCompleteEvent).staId) as u8);
        sap_config = (((&raw mut (*(ap_ctx)).sap_config)) as *mut sap_config);
        match ((event_id) as i128) {
            0 => '__kf_sw_1: {
                (*(ap_ctx)).operating_chan_freq = (((*(sap_event)).sapevt).sapStartBssCompleteEvent).operating_chan_freq;
                (*(link_info)).vdev_id = (((*(sap_event)).sapevt).sapStartBssCompleteEvent).sessionId;
                (*(sap_config)).chan_freq = (((*(sap_event)).sapevt).sapStartBssCompleteEvent).operating_chan_freq;
                ((*(sap_config)).ch_params).ch_width = (((*(sap_event)).sapevt).sapStartBssCompleteEvent).ch_width;
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"AP %s vid %d freq %d BW %d\0".as_ptr()) as *const u8), (if ((((((*(sap_event)).sapevt).sapStartBssCompleteEvent).status) as i32)) != 0 { ((b"failed\0".as_ptr()) as *mut u8) } else { ((b"started\0".as_ptr()) as *mut u8) }), (((*(link_info)).vdev_id) as i32), (*(ap_ctx)).operating_chan_freq, ((*(sap_config)).ch_params).ch_width);
                hdd_cp_stats_cstats_sap_go_start_event(link_info, sap_event);
                (*(sap_config)).ch_params = (*((*(ap_ctx)).sap_context)).ch_params;
                (*(sap_config)).sec_ch_freq = (*((*(ap_ctx)).sap_context)).sec_ch_freq;
                (*(hostapd_state)).qdf_status = (((((*(sap_event)).sapevt).sapStartBssCompleteEvent).status) as u32);
                qdf_atomic_set((((&raw mut (*(ap_ctx)).ch_switch_in_progress)) as *mut atomic_t), (0 as i32));
                wlansap_get_dfs_ignore_cac(mac_handle, (((&raw mut (ignoreCAC))) as *mut u8));
                if (!(policy_mgr_get_dfs_master_dynamic_enabled((*(hdd_ctx)).psoc, (*(link_info)).vdev_id))) {
                    ignoreCAC = (((1 as i32)) as u8);
                }
                wlansap_get_dfs_cac_state(mac_handle, (*(ap_ctx)).sap_context, (((&raw mut (cac_state))) as *mut bool));
                if (((((((!(wlan_reg_is_dfs_for_freq((*(hdd_ctx)).pdev, (*(ap_ctx)).operating_chan_freq)))) || ((((ignoreCAC) as i32)) != 0))) || ((((((*(hdd_ctx)).dev_dfs_cac_status) as i32)) == ((2 as i32)))))) || ((!(cac_state)))) {
                    (*(ap_ctx)).dfs_cac_block_tx = ((0 as i32)) != 0;
                } else {
                    (*(ap_ctx)).dfs_cac_block_tx = ((1 as i32)) != 0;
                }
                ucfg_ipa_set_dfs_cac_tx((*(hdd_ctx)).pdev, (*(ap_ctx)).dfs_cac_block_tx);
                vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                if !(vdev).is_null() {
                    ucfg_dp_set_dfs_cac_tx(vdev, (*(ap_ctx)).dfs_cac_block_tx);
                    __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                }
                __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d dfs_cac_block_tx %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((*(ap_ctx)).dfs_cac_block_tx) as i32));
                if ((*(hostapd_state)).qdf_status) != 0 {
                    (*(hostapd_state)).bss_state = (0 as u32);
                    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    if !(vdev).is_null() {
                        ucfg_dp_set_bss_state_start(vdev, ((0 as i32)) != 0);
                        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    }
                    qdf_event_set((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt));
                    break '__lbl_stopbss;
                } else {
                    sme_ch_avoid_update_req(mac_handle);
                    (*(ap_ctx)).broadcast_sta_id = (((((*(sap_event)).sapevt).sapStartBssCompleteEvent).staId) as u8);
                    cdp_hl_fc_set_td_limit(((__cds_get_context((((71 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (*(link_info)).vdev_id, (*(ap_ctx)).operating_chan_freq);
                    hdd_register_tx_flow_control(adapter, Some(hdd_softap_tx_resume_timer_expired_handler), Some(hdd_softap_tx_resume_cb), Some(hdd_tx_flow_control_is_pause));
                    hdd_register_hl_netdev_fc_timer(adapter, Some(hdd_tx_resume_timer_expired_handler));
                    qdf_status = hdd_softap_register_bc_sta(link_info, ((*(ap_ctx)).privacy) != 0);
                    if (!((((0 as u32)) == (qdf_status)))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to register BC STA %d\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), qdf_status);
                        hdd_stop_bss_link(link_info);
                    }
                }
                if ucfg_ipa_is_enabled() {
                    status = hdd_ipa_get_tx_pipe(hdd_ctx, link_info, (((&raw mut (alt_pipe))) as *mut bool));
                    if (!((((0 as u32)) == (status)))) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to get alt pipe for vdev %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                        alt_pipe = ((0 as i32)) != 0;
                    }
                    status = ucfg_ipa_wlan_evt((*(hdd_ctx)).pdev, (*(adapter)).dev, (((*(adapter)).device_mode) as u8), (*(link_info)).vdev_id, (((2 as i32)) as u32), (*((*(adapter)).dev)).dev_addr, alt_pipe);
                    if (status) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WLAN_AP_CONNECT event failed\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    }
                }
                hdd_hostapd_channel_prevent_suspend(adapter, (*(ap_ctx)).operating_chan_freq, (((&raw mut (*((*(ap_ctx)).sap_context)).ch_params)) as *mut ch_params));
                (*(hostapd_state)).bss_state = (((1 as i32)) as u32);
                vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                if !(vdev).is_null() {
                    ucfg_dp_set_bss_state_start(vdev, ((1 as i32)) != 0);
                    __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                }
                hdd_start_tsf_sync(adapter);
                hdd_hostapd_set_sap_key(adapter);
                we_custom_start_event = ((__qdf_mem_malloc((((64 as i32)) as u64), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), (((2794 as i32)) as u32))) as *mut u8);
                if (!(!(we_custom_start_event).is_null())) {
                    break '__lbl_stopbss;
                }
                startBssEvent = ((b"SOFTAP.enabled\0".as_ptr()) as *mut u8);
                memset(((we_custom_start_event) as *mut core::ffi::c_void), (0 as i32), (4u64));
                memcpy(((we_custom_start_event) as *mut core::ffi::c_void), ((startBssEvent) as *const core::ffi::c_void), strlen(((startBssEvent) as *const u8)));
                memset((((((&raw mut (wrqu))) as *mut iwreq_data)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                ((wrqu).data).length = ((strlen(((startBssEvent) as *const u8))) as u16);
                we_event = (35842 as i32);
                we_custom_event_generic = we_custom_start_event;
                wlan_hdd_set_tx_flow_info();
                sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
                if (!(!(sap_ctx).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap ctx is null\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
                if (*(sap_ctx)).is_chan_change_inprogress {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"check for possible hw mode change\0".as_ptr()) as *const u8));
                    status = policy_mgr_set_hw_mode_on_channel_switch((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
                    if (((0 as u32)) != (status)) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"set hw mode change not done\0".as_ptr()) as *const u8));
                    }
                }
                vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                if !(vdev).is_null() {
                    if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((1 as i32)) as u32))) {
                        hdd_wds_config_dp_repeater_mode(vdev);
                    }
                    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                }
                qdf_status = qdf_event_set((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf_event_set failed! status: %d\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), qdf_status);
                    break '__lbl_stopbss;
                }
                wlan_hdd_apply_user_mcc_quota(adapter);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                hdd_cp_stats_cstats_sap_go_stop_event(link_info, sap_event);
                hdd_hostapd_channel_allow_suspend(adapter, (*(ap_ctx)).operating_chan_freq, (((&raw mut (*((*(ap_ctx)).sap_context)).ch_params)) as *mut ch_params));
                (*(ap_ctx)).operating_chan_freq = (0 as u32);
                qdf_atomic_set((((&raw mut (*(ap_ctx)).ch_switch_in_progress)) as *mut atomic_t), (0 as i32));
                con_sap_adapter = hdd_get_con_sap_adapter(adapter, ((1 as i32)) != 0);
                if (!(!(con_sap_adapter).is_null())) {
                    (*(ap_ctx)).dfs_cac_block_tx = ((1 as i32)) != 0;
                    (*(hdd_ctx)).dev_dfs_cac_status = (0 as u8);
                    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    if !(vdev).is_null() {
                        ucfg_dp_set_dfs_cac_tx(vdev, (*(ap_ctx)).dfs_cac_block_tx);
                        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    }
                }
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"Ap stopped vid %d reason=%d status %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (*(ap_ctx)).bss_stop_reason, (((((*(sap_event)).sapevt).sapStopBssCompleteEvent).status) as i32));
                qdf_status = policy_mgr_get_mac_id_by_session_id((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (((&raw mut (pdev_id))) as *mut u8));
                if (((0 as u32)) == (qdf_status)) {
                    hdd_medium_assess_stop_timer(pdev_id, hdd_ctx);
                }
                (*(ap_ctx)).bss_stop_reason = (0 as u32);
                (*(ap_ctx)).ap_active = ((0 as i32)) != 0;
                break '__lbl_stopbss;
            },
            14 => '__kf_sw_1: {
                wlan_hdd_send_svc_nlink_msg((*(hdd_ctx)).radio_index, (259 as i32), (((((&raw mut (dfs_info))) as *mut wlan_dfs_info)) as *mut core::ffi::c_void), (((6u64)) as i32));
                (*(hdd_ctx)).dev_dfs_cac_status = (((1 as i32)) as u8);
                hdd_cp_stats_cstats_log_sap_go_dfs_event(link_info, (((14 as i32)) as u32));
                if (((0 as u32)) != (hdd_send_radar_event(link_info, (((14 as i32)) as u32), dfs_info))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to indicate CAC start NL event\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                } else {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sent CAC start to user space\0".as_ptr()) as *const u8));
                }
                qdf_atomic_set((((&raw mut (*(ap_ctx)).ch_switch_in_progress)) as *mut atomic_t), (0 as i32));
                hdd_stop_tsf_sync(adapter);
                break '__kf_sw_1;
            },
            15 => '__kf_sw_1: {
                hdd_cp_stats_cstats_log_sap_go_dfs_event(link_info, (((15 as i32)) as u32));
                if (((0 as u32)) != (hdd_send_radar_event(link_info, (((16 as i32)) as u32), dfs_info))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to indicate CAC end (interrupted) event\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                } else {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sent CAC end (interrupted) to user space\0".as_ptr()) as *const u8));
                }
                dfs_freq = wlan_reg_chan_band_to_freq((*(hdd_ctx)).pdev, (((dfs_info).channel) as u8), (((2 as u64)) as u8));
                hdd_son_deliver_cac_status_event(adapter, dfs_freq, ((1 as i32)) != 0);
                break '__kf_sw_1;
            },
            16 => '__kf_sw_1: {
                wlan_hdd_send_svc_nlink_msg((*(hdd_ctx)).radio_index, (260 as i32), (((((&raw mut (dfs_info))) as *mut wlan_dfs_info)) as *mut core::ffi::c_void), (((6u64)) as i32));
                (*(ap_ctx)).dfs_cac_block_tx = ((0 as i32)) != 0;
                ucfg_ipa_set_dfs_cac_tx((*(hdd_ctx)).pdev, (*(ap_ctx)).dfs_cac_block_tx);
                vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                if !(vdev).is_null() {
                    ucfg_dp_set_dfs_cac_tx(vdev, (*(ap_ctx)).dfs_cac_block_tx);
                    __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                }
                hdd_cp_stats_cstats_log_sap_go_dfs_event(link_info, (((16 as i32)) as u32));
                (*(hdd_ctx)).dev_dfs_cac_status = (((2 as i32)) as u8);
                if (((0 as u32)) != (hdd_send_radar_event(link_info, (((16 as i32)) as u32), dfs_info))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to indicate CAC end NL event\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                } else {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sent CAC end to user space\0".as_ptr()) as *const u8));
                }
                dfs_freq = wlan_reg_chan_band_to_freq((*(hdd_ctx)).pdev, (((dfs_info).channel) as u8), (((2 as u64)) as u8));
                hdd_son_deliver_cac_status_event(adapter, dfs_freq, ((0 as i32)) != 0);
                break '__kf_sw_1;
            },
            17 => '__kf_sw_1: {
                {
                    hdd_cp_stats_cstats_log_sap_go_dfs_event(link_info, (((17 as i32)) as u32));
                    hdd_dfs_indicate_radar(hdd_ctx);
                    wlan_hdd_send_svc_nlink_msg((*(hdd_ctx)).radio_index, (261 as i32), (((((&raw mut (dfs_info))) as *mut wlan_dfs_info)) as *mut core::ffi::c_void), (((6u64)) as i32));
                    (*(hdd_ctx)).dev_dfs_cac_status = (0 as u8);
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(sap_config)).channel_info_count))) { break '__kf_loop_2; }
                            if ((((((*((*(sap_config)).channel_info).wrapping_offset((i) as isize))).ieee_chan_number) as i32)) == ((((dfs_info).channel) as i32))) {
                                { let __lp = ((&raw mut ((*((*(sap_config)).channel_info).wrapping_offset((i) as isize))).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u32))); *__lp = __nv; __nv };
                            }
                        }
                    }
                    if (((0 as u32)) != (hdd_send_radar_event(link_info, (((17 as i32)) as u32), dfs_info))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to indicate Radar detect NL event\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    } else {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Sent radar detected to user space\0".as_ptr()) as *const u8));
                    }
                    dfs_freq = wlan_reg_chan_band_to_freq((*(hdd_ctx)).pdev, (((dfs_info).channel) as u8), (((2 as u64)) as u8));
                    hdd_son_deliver_cac_status_event(adapter, dfs_freq, ((1 as i32)) != 0);
                    break '__kf_sw_1;
                }
            },
            18 => '__kf_sw_1: {
                wlan_hdd_send_svc_nlink_msg((*(hdd_ctx)).radio_index, (264 as i32), (((((&raw mut (dfs_info))) as *mut wlan_dfs_info)) as *mut core::ffi::c_void), (((6u64)) as i32));
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                key_complete = (((&raw mut ((*(sap_event)).sapevt).sapStationSetKeyCompleteEvent)) as *mut sap_StationSetKeyCompleteEvent_s);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d SET Key: configured status = %s\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (if ((((*(key_complete)).status) as i32)) != 0 { ((b"eSAP_STATUS_FAILURE\0".as_ptr()) as *mut u8) } else { ((b"eSAP_STATUS_SUCCESS\0".as_ptr()) as *mut u8) }));
                if (((0 as i32)) == ((((*(key_complete)).status) as i32))) {
                    hdd_softap_change_sta_state(link_info, (((&raw mut (*(key_complete)).peerMacAddr)) as *mut qdf_mac_addr), (((3 as i32)) as u32));
                    status = wlan_hdd_send_sta_authorized_event(adapter, hdd_ctx, (((((&raw mut (*(key_complete)).peerMacAddr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                }
                return (0 as u32);
            },
            7 => '__kf_sw_1: {
                {
                    memset((((((&raw mut (msg))) as *mut iw_michaelmicfailure)) as *mut core::ffi::c_void), (0 as i32), (28u64));
                    ((msg).src_addr).sa_family = (((1 as i32)) as u16);
                    memcpy((((((&raw mut ((msg).src_addr).sa_data)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(sap_event)).sapevt).sapStationMICFailureEvent).staMac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u64));
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d MIC MAC %pM\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((&raw mut ((msg).src_addr).sa_data)) as *mut u8));
                    if (((((((*(sap_event)).sapevt).sapStationMICFailureEvent).multicast) as i32)) == ((1 as i32))) {
                        (msg).flags = (((4 as i32)) as u32);
                    } else {
                        (msg).flags = (((8 as i32)) as u32);
                    }
                    memset((((((&raw mut (wrqu))) as *mut iwreq_data)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                    ((wrqu).data).length = (((28u64)) as u16);
                    we_event = (35846 as i32);
                    we_custom_event_generic = (((((&raw mut (msg))) as *mut iw_michaelmicfailure)) as *mut u8);
                }
                cfg80211_michael_mic_failure(dev, (((((&raw mut ((((*(sap_event)).sapevt).sapStationMICFailureEvent).staMac).bytes)) as *mut u8)) as *const u8), (((if (((((((*(sap_event)).sapevt).sapStationMICFailureEvent).multicast) as i32)) == ((1 as i32))) { (0 as i32) } else { (1 as i32) })) as u32), (((((*(sap_event)).sapevt).sapStationMICFailureEvent).keyId) as i32), (((((&raw mut (((*(sap_event)).sapevt).sapStationMICFailureEvent).TSC)) as *mut u8)) as *const u8), (3264 as u32));
                break '__kf_sw_1;
            },
            3 | 4 => '__kf_sw_1: {
                event = (((&raw mut ((*(sap_event)).sapevt).sapStationAssocReassocCompleteEvent)) as *mut sap_StationAssocReassocCompleteEvent_s);
                hdd_cp_stats_cstats_log_sap_go_sta_assoc_reassoc_event(link_info, sap_event);
                hdd_init_scan_reject_params(hdd_ctx);
                if (((1 as i32)) == ((((*(event)).status) as i32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: assoc failure: %pM\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), (((&raw mut ((wrqu).addr).sa_data)) as *mut u8));
                    hdd_place_marker(adapter, ((b"CLIENT ASSOC FAILURE\0".as_ptr()) as *const u8), (((&raw mut ((wrqu).addr).sa_data)) as *mut u8));
                    break '__kf_sw_1;
                }
                hdd_hostapd_apply_action_oui(hdd_ctx, adapter, event);
                ((wrqu).addr).sa_family = (((1 as i32)) as u16);
                memcpy((((((&raw mut ((wrqu).addr).sa_data)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(event)).staMac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u64));
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Vdev %d, STA %pM with mld mac %pM associated\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((&raw mut ((wrqu).addr).sa_data)) as *mut u8), (((&raw mut ((*(event)).sta_mld).bytes)) as *mut u8));
                hdd_place_marker(adapter, ((b"CLIENT ASSOCIATED\0".as_ptr()) as *const u8), (((&raw mut ((wrqu).addr).sa_data)) as *mut u8));
                we_event = (35843 as i32);
                if (((((((0 as u32)) == ((*(ap_ctx)).encryption_type))) || ((((((1 as i32)) as u32)) == ((*(ap_ctx)).encryption_type))))) || ((((((2 as i32)) as u32)) == ((*(ap_ctx)).encryption_type)))) {
                    bAuthRequired = ((0 as i32)) != 0;
                }
                if ((((((*(event)).is_fils_connection) as i32)) != 0) && ((((0 as i32)) == ((((*(event)).status) as i32))))) {
                    bAuthRequired = ((0 as i32)) != 0;
                }
                qdf_status = hdd_softap_register_sta(link_info, bAuthRequired, ((*(ap_ctx)).privacy) != 0, (((((&raw mut ((wrqu).addr).sa_data)) as *mut u8)) as *mut qdf_mac_addr), event);
                if (((0 as u32)) == (qdf_status)) {
                    hdd_fill_station_info(adapter, event);
                } else {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register STA %d %pM\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), qdf_status, (((&raw mut ((wrqu).addr).sa_data)) as *mut u8));
                }
                sta_id = (*(event)).staId;
                if ucfg_ipa_is_enabled() {
                    vdev = (*(link_info)).vdev;
                    if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((!(qdf_is_macaddr_zero((((((&raw mut (*(event)).sta_mld)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
                        qdf_copy_macaddr((((&raw mut (sta_addr))) as *mut qdf_mac_addr), (((((&raw mut (*(event)).sta_mld)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                    } else {
                        qdf_copy_macaddr((((&raw mut (sta_addr))) as *mut qdf_mac_addr), (((((&raw mut (*(event)).staMac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                    }
                    status = ucfg_ipa_wlan_evt((*(hdd_ctx)).pdev, (*(adapter)).dev, (((*(adapter)).device_mode) as u8), (*(link_info)).vdev_id, (((6 as i32)) as u32), (((((((((&raw mut (sta_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8), ((0 as i32)) != 0);
                    if (status) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WLAN_CLIENT_CONNECT_EX event failed\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    }
                }
                if (((((*(ap_ctx)).ap_active) as i32)) == ((0 as i32))) {
                    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    if !(vdev).is_null() {
                        ucfg_dp_bus_bw_compute_prev_txrx_stats(vdev);
                        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    }
                    ucfg_dp_bus_bw_compute_timer_start((*(hdd_ctx)).psoc);
                }
                (*(ap_ctx)).ap_active = ((1 as i32)) != 0;
                hdd_hostapd_update_beacon_country_ie(adapter);
                cds_host_diag_log_work((((&raw mut (*(hdd_ctx)).sap_wake_lock)) as *mut qdf_wake_lock), (((1000 as i32)) as u32), (((11 as i32)) as u32));
                qdf_wake_lock_timeout_acquire((((&raw mut (*(hdd_ctx)).sap_wake_lock)) as *mut qdf_wake_lock), (((1000 as i32)) as u32));
                {
                    ies_len = (*(event)).ies_len;
                    sta_info = ((__qdf_mem_malloc((376u64), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), (((3174 as i32)) as u32))) as *mut station_info);
                    if (!(!(sta_info).is_null())) {
                        return (((16 as i32)) as u32);
                    }
                    (*(sta_info)).assoc_req_ies = (((*(event)).ies) as *const u8);
                    (*(sta_info)).assoc_req_ies_len = ((ies_len) as u64);
                    hdd_hostapd_sap_fill_peer_ml_info(link_info, sta_info, (((&raw mut ((*(event)).staMac).bytes)) as *mut u8));
                    if (((((notify_new_sta) as i32)) != 0) && ((((hdd_sap_is_recv_assoc_link((*(hdd_ctx)).psoc, (((&raw mut ((*(event)).staMac).bytes)) as *mut u8))) as i32)) != 0)) {
                        qdf_status = wlan_hdd_cfg80211_new_sta(adapter, (((((((((&raw mut ((*(event)).staMac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8), sta_info);
                        if (((0 as u32)) != (qdf_status)) {
                            __qdf_mem_free(((sta_info) as *mut core::ffi::c_void));
                            return status;
                        }
                    }
                    if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) && ((ucfg_mlme_get_wds_mode((*(hdd_ctx)).psoc)) != 0)) {
                        hdd_softap_ind_l2_update(adapter, (((&raw mut (*(event)).staMac)) as *mut qdf_mac_addr));
                    }
                    __qdf_mem_free(((sta_info) as *mut core::ffi::c_void));
                }
                if ((ucfg_scan_get_vdev_status((*(link_info)).vdev)) != ((0 as u32))) {
                    wlan_abort_scan((*(hdd_ctx)).pdev, (4294967295 as u32), (((*(link_info)).vdev_id) as u32), (4294967295 as u32), ((0 as i32)) != 0);
                }
                if (((*(adapter)).device_mode) == ((((3 as i32)) as u32))) {
                    hdd_send_peer_status_ind_to_app((((&raw mut (*(event)).staMac)) as *mut qdf_mac_addr), (((1 as i32)) as u8), (*(event)).timingMeasCap, (*(link_info)).vdev_id, (((&raw mut (*(event)).chan_info)) as *mut oem_channel_info), (*(adapter)).device_mode);
                }
                hdd_green_ap_add_sta(hdd_ctx);
                hdd_son_deliver_assoc_disassoc_event(adapter, (*(event)).staMac, (((*(event)).status) as u32), (0 as u32));
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                disassoc_comp = (((&raw mut ((*(sap_event)).sapevt).sapStationDisassocCompleteEvent)) as *mut sap_StationDisassocCompleteEvent_s);
                memcpy((((((&raw mut ((wrqu).addr).sa_data)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(disassoc_comp)).staMac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u64));
                hdd_init_scan_reject_params(hdd_ctx);
                cache_stainfo = hdd_get_sta_info_by_mac((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((((&raw mut ((*(disassoc_comp)).staMac).bytes)) as *mut u8)) as *const u8), (((17 as i32)) as u32), (((1 as i32)) as u32));
                if !(cache_stainfo).is_null() {
                    (*(cache_stainfo)).rssi = (((*(disassoc_comp)).rssi) as i8);
                    (*(cache_stainfo)).tx_rate = (((*(disassoc_comp)).tx_rate) as u32);
                    (*(cache_stainfo)).rx_rate = (((*(disassoc_comp)).rx_rate) as u32);
                    (*(cache_stainfo)).rx_mc_bc_cnt = (*(disassoc_comp)).rx_mc_bc_cnt;
                    (*(cache_stainfo)).rx_retry_cnt = (*(disassoc_comp)).rx_retry_cnt;
                    (*(cache_stainfo)).reason_code = (*(disassoc_comp)).reason_code;
                    (*(cache_stainfo)).disassoc_ts = qdf_system_ticks();
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Cache_stainfo rssi %d txrate %d rxrate %d reason_code %d\0".as_ptr()) as *const u8), (((*(cache_stainfo)).rssi) as i32), (*(cache_stainfo)).tx_rate, (*(cache_stainfo)).rx_rate, (*(cache_stainfo)).reason_code);
                    hdd_put_sta_info_ref((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (cache_stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((17 as i32)) as u32));
                }
                hdd_place_marker(adapter, ((b"CLIENT DISASSOCIATED FROM SAP\0".as_ptr()) as *const u8), (((&raw mut ((wrqu).addr).sa_data)) as *mut u8));
                hdd_cp_stats_cstats_log_sap_go_sta_disassoc_event(link_info, sap_event);
                qdf_status = qdf_event_set((((&raw mut (*(hostapd_state)).qdf_sta_disassoc_event)) as *mut qdf_evt));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Station Deauth event Set failed\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                }
                we_event = (35844 as i32);
                stainfo = hdd_get_sta_info_by_mac((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((((&raw mut ((*(disassoc_comp)).staMac).bytes)) as *mut u8)) as *const u8), (((17 as i32)) as u32), (((1 as i32)) as u32));
                if (!(!(stainfo).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find STA info for %pM %sreason %d sc %d\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), (((&raw mut ((*(disassoc_comp)).staMac).bytes)) as *mut u8), (if (((*(disassoc_comp)).reason) == ((((65537 as i32)) as u32))) { ((b"by user \0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (*(disassoc_comp)).reason_code, (*(disassoc_comp)).status_code);
                    return (((4 as i32)) as u32);
                }
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"SAP(%d) Peer %pM with mld %pM disassociated %sreason %d status code %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut u8), (((&raw mut ((*(stainfo)).mld_addr).bytes)) as *mut u8), (if (((*(disassoc_comp)).reason) == ((((65537 as i32)) as u32))) { ((b"by user \0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (*(disassoc_comp)).reason_code, (*(disassoc_comp)).status_code);
                if (((((wlan_vdev_mlme_is_mlo_vdev((*(link_info)).vdev)) as i32)) != 0) && ((!(qdf_is_macaddr_zero((((((&raw mut (*(stainfo)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
                    qdf_copy_macaddr((((&raw mut (sta_addr))) as *mut qdf_mac_addr), (((((&raw mut (*(stainfo)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                    is_last_sta_info = hdd_mlo_is_last_sta_info((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), stainfo);
                } else {
                    qdf_copy_macaddr((((&raw mut (sta_addr))) as *mut qdf_mac_addr), (((((&raw mut (*(disassoc_comp)).staMac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                }
                vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                if !(vdev).is_null() {
                    ucfg_dp_update_dhcp_state_on_disassoc(vdev, (((&raw mut (*(disassoc_comp)).staMac)) as *mut qdf_mac_addr));
                    __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                }
                hdd_softap_deregister_sta(adapter, (((&raw mut (stainfo))) as *mut *mut hdd_station_info));
                hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((17 as i32)) as u32));
                (*(ap_ctx)).ap_active = ((0 as i32)) != 0;
                {
                    { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8)); hdd_get_front_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info)) }; (if !(stainfo).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), stainfo, ((0 as i32)) != 0, (((17 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), stainfo, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((17 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) };
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8)); { let __v: *mut hdd_station_info = tmp; stainfo = __v; __v } }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), stainfo, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((17 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) }; }
                        if !(!(stainfo).is_null()) { break '__kf_loop_3; }
                        if (!(qdf_is_macaddr_broadcast((((((&raw mut (*(stainfo)).sta_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
                            (*(ap_ctx)).ap_active = ((1 as i32)) != 0;
                            hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((17 as i32)) as u32));
                            if !(tmp).is_null() {
                                hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (tmp))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((17 as i32)) as u32));
                            }
                            break '__kf_loop_3;
                        }
                        hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((17 as i32)) as u32));
                    }
                }
                hdd_hostapd_update_beacon_country_ie(adapter);
                cds_host_diag_log_work((((&raw mut (*(hdd_ctx)).sap_wake_lock)) as *mut qdf_wake_lock), (((1000 as i32)) as u32), (((11 as i32)) as u32));
                qdf_wake_lock_timeout_acquire((((&raw mut (*(hdd_ctx)).sap_wake_lock)) as *mut qdf_wake_lock), (((1000 as i32)) as u32));
                if (((((((*(adapter)).device_mode) != ((((3 as i32)) as u32)))) || ((!(cds_is_driver_recovering()))))) && ((((is_last_sta_info) as i32)) != 0)) {
                    qdf_status = wlan_hdd_cfg80211_del_sta(adapter, (((((((((&raw mut (sta_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error with sta deletion event\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    } else {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"indicate sta deletion event\0".as_ptr()) as *const u8));
                    }
                }
                qdf_status = policy_mgr_change_mcc_go_beacon_interval((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (*(adapter)).device_mode);
                if (((0 as u32)) != (qdf_status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update Beacon interval status: %d\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), qdf_status);
                }
                if (((*(adapter)).device_mode) == ((((3 as i32)) as u32))) {
                    hdd_send_peer_status_ind_to_app((((&raw mut (((*(sap_event)).sapevt).sapStationDisassocCompleteEvent).staMac)) as *mut qdf_mac_addr), (((2 as i32)) as u8), (0 as u8), (*(link_info)).vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut oem_channel_info), (*(adapter)).device_mode);
                }
                if (((((*(ap_ctx)).ap_active) as i32)) == ((0 as i32))) {
                    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    if !(vdev).is_null() {
                        ucfg_dp_bus_bw_compute_reset_prev_txrx_stats(vdev);
                        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    }
                    ucfg_dp_bus_bw_compute_timer_try_stop((*(hdd_ctx)).psoc);
                }
                hdd_son_deliver_assoc_disassoc_event(adapter, (*(disassoc_comp)).staMac, (*(disassoc_comp)).reason_code, (((1 as i32)) as u32));
                hdd_green_ap_del_sta(hdd_ctx);
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"WPS PBC probe req\0".as_ptr()) as *const u8));
                return (0 as u32);
            },
            11 => '__kf_sw_1: {
                unknownSTAEvent = ((__qdf_mem_malloc((((257 as i32)) as u64), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), (((3434 as i32)) as u32))) as *mut u8);
                if (!(!(unknownSTAEvent).is_null())) {
                    return (((2 as i32)) as u32);
                }
                snprintf(unknownSTAEvent, (((256 as i32)) as u64), ((b"JOIN_UNKNOWN_STA-%pM\0".as_ptr()) as *const u8), (((&raw mut ((((*(sap_event)).sapevt).sapUnknownSTAJoin).macaddr).bytes)) as *mut u8));
                we_event = (35842 as i32);
                ((wrqu).data).pointer = ((unknownSTAEvent) as *mut core::ffi::c_void);
                ((wrqu).data).length = ((strlen(((unknownSTAEvent) as *const u8))) as u16);
                we_custom_event_generic = unknownSTAEvent;
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), unknownSTAEvent);
                break '__kf_sw_1;
            },
            12 => '__kf_sw_1: {
                maxAssocExceededEvent = ((__qdf_mem_malloc((((257 as i32)) as u64), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), (((3449 as i32)) as u32))) as *mut u8);
                if (!(!(maxAssocExceededEvent).is_null())) {
                    return (((2 as i32)) as u32);
                }
                snprintf(maxAssocExceededEvent, (((256 as i32)) as u64), ((b"Peer %pM denied assoc due to Maximum Mobile Hotspot connections reached. Please disconnect one or more devices to enable the new device connection\0".as_ptr()) as *const u8), (((&raw mut ((((*(sap_event)).sapevt).sapMaxAssocExceeded).macaddr).bytes)) as *mut u8));
                we_event = (35842 as i32);
                ((wrqu).data).pointer = ((maxAssocExceededEvent) as *mut core::ffi::c_void);
                ((wrqu).data).length = ((strlen(((maxAssocExceededEvent) as *const u8))) as u16);
                we_custom_event_generic = maxAssocExceededEvent;
                __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d %s\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), maxAssocExceededEvent);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                if !((((*(sap_event)).sapevt).sapAssocIndication).owe_ie).is_null() {
                    hdd_send_update_owe_info_event(link_info, (((&raw mut ((((*(sap_event)).sapevt).sapAssocIndication).staMac).bytes)) as *mut u8), (((*(sap_event)).sapevt).sapAssocIndication).owe_ie, (((*(sap_event)).sapevt).sapAssocIndication).owe_ie_len);
                    __qdf_mem_free((((((*(sap_event)).sapevt).sapAssocIndication).owe_ie) as *mut core::ffi::c_void));
                    (((*(sap_event)).sapevt).sapAssocIndication).owe_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    (((*(sap_event)).sapevt).sapAssocIndication).owe_ie_len = (0 as u32);
                }
                return (0 as u32);
            },
            9 => '__kf_sw_1: {
                hdd_clear_all_sta(adapter);
                return (0 as u32);
            },
            10 => '__kf_sw_1: {
                ret = hdd_stop_bss_link(link_info);
                if (ret) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: hdd_stop_bss_link failed %d\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), ret);
                }
                return (0 as u32);
            },
            13 => '__kf_sw_1: {
                if (((*(hostapd_state)).bss_state) != ((0 as u32))) {
                    hdd_hostapd_channel_allow_suspend(adapter, (*((*(ap_ctx)).sap_context)).freq_before_ch_switch, (((&raw mut (*((*(ap_ctx)).sap_context)).ch_params_before_ch_switch)) as *mut ch_params));
                    hdd_hostapd_channel_prevent_suspend(adapter, (((*(sap_event)).sapevt).sap_ch_selected).pri_ch_freq, (((&raw mut (*((*(ap_ctx)).sap_context)).ch_params)) as *mut ch_params));
                }
                (*(ap_ctx)).operating_chan_freq = (((*(sap_event)).sapevt).sap_ch_selected).pri_ch_freq;
                (((*(ap_ctx)).sap_config).acs_cfg).pri_ch_freq = (((*(sap_event)).sapevt).sap_ch_selected).pri_ch_freq;
                (((*(ap_ctx)).sap_config).acs_cfg).ht_sec_ch_freq = (((*(sap_event)).sapevt).sap_ch_selected).ht_sec_ch_freq;
                (((*(ap_ctx)).sap_config).acs_cfg).vht_seg0_center_ch_freq = (((((*(sap_event)).sapevt).sap_ch_selected).vht_seg0_center_ch_freq) as u32);
                (((*(ap_ctx)).sap_config).acs_cfg).vht_seg1_center_ch_freq = (((((*(sap_event)).sapevt).sap_ch_selected).vht_seg1_center_ch_freq) as u32);
                (((*(ap_ctx)).sap_config).acs_cfg).ch_width = (((*(sap_event)).sapevt).sap_ch_selected).ch_width;
                (*(sap_config)).chan_freq = (*(sap_ctx)).chan_freq;
                (*(sap_config)).ch_params = (*(sap_ctx)).ch_params;
                (*(sap_config)).sec_ch_freq = (*(sap_ctx)).sec_ch_freq;
                cdp_hl_fc_set_td_limit(((__cds_get_context((((71 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (*(link_info)).vdev_id, (*(ap_ctx)).operating_chan_freq);
                sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
                if (!(!(sap_ctx).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap ctx is null\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
                if (*(sap_ctx)).is_chan_change_inprogress {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"check for possible hw mode change\0".as_ptr()) as *const u8));
                    status = policy_mgr_set_hw_mode_on_channel_switch((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
                    if (((0 as u32)) != (status)) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"set hw mode change not done\0".as_ptr()) as *const u8));
                    }
                }
                hdd_son_deliver_chan_change_event(adapter, (((*(sap_event)).sapevt).sap_ch_selected).pri_ch_freq);
                return hdd_hostapd_chan_change(link_info, sap_event);
            },
            20 => '__kf_sw_1: {
                return hdd_handle_acs_scan_event(sap_event, adapter);
            },
            21 => '__kf_sw_1: {
                hdd_son_deliver_acs_complete_event(adapter);
                (((*(ap_ctx)).sap_config).acs_cfg).pri_ch_freq = (((*(sap_event)).sapevt).sap_ch_selected).pri_ch_freq;
                (((*(ap_ctx)).sap_config).acs_cfg).ht_sec_ch_freq = (((*(sap_event)).sapevt).sap_ch_selected).ht_sec_ch_freq;
                (((*(ap_ctx)).sap_config).acs_cfg).vht_seg0_center_ch_freq = (((((*(sap_event)).sapevt).sap_ch_selected).vht_seg0_center_ch_freq) as u32);
                (((*(ap_ctx)).sap_config).acs_cfg).vht_seg1_center_ch_freq = (((((*(sap_event)).sapevt).sap_ch_selected).vht_seg1_center_ch_freq) as u32);
                (((*(ap_ctx)).sap_config).acs_cfg).ch_width = (((*(sap_event)).sapevt).sap_ch_selected).ch_width;
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"Vdev %d ACS Completed freq %d BW %d flag 0x%lx ACS in progress %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((*(ap_ctx)).sap_config).acs_cfg).pri_ch_freq, (((((*(ap_ctx)).sap_config).acs_cfg).ch_width) as i32), (*(link_info)).link_flags, qdf_atomic_read((((&raw mut (*(ap_ctx)).acs_in_progress)) as *mut atomic_t)));
                if (((qdf_atomic_read((((&raw mut (*(ap_ctx)).acs_in_progress)) as *mut atomic_t))) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    hdd_dcs_chan_select_complete(adapter);
                } else {
                    wlan_hdd_cfg80211_acs_ch_select_evt(link_info, ((1 as i32)) != 0);
                    wlansap_dcs_set_wlan_interference_mitigation_on_band((*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context, (((&raw mut (*(ap_ctx)).sap_config)) as *mut sap_config));
                }
                return (0 as u32);
            },
            22 => '__kf_sw_1: {
                new_chan_freq = (((*(sap_event)).sapevt).sap_chan_cng_ind).new_chan_freq;
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Channel change indication from peer for channel freq %d\0".as_ptr()) as *const u8), new_chan_freq);
                wlan_hdd_set_sap_csa_reason((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (((3 as i32)) as u8));
                if (hdd_softap_set_channel_change(link_info, ((new_chan_freq) as i32), (0 as u32), (((9 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, ((0 as i32)) != 0)) != 0 {
                    return (((16 as i32)) as u32);
                } else {
                    return (0 as u32);
                }
            },
            23 => '__kf_sw_1: {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending next channel query to userspace\0".as_ptr()) as *const u8));
                hdd_update_acs_timer_reason(adapter, (((1 as i32)) as u8));
                return (0 as u32);
            },
            19 => '__kf_sw_1: {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"eSAP_STOP_BSS_DUE_TO_NO_CHNL Stop sap vdev %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                schedule_work((((&raw mut (*(link_info)).sap_stop_bss_work)) as *mut work_struct));
                return (0 as u32);
            },
            25 => '__kf_sw_1: {
                hdd_hostapd_chan_change_started(link_info, (((*(sap_event)).sapevt).ch_sw_started_notify).freq, (((&raw mut (((*(sap_event)).sapevt).ch_sw_started_notify).ch_params)) as *mut ch_params));
                return (0 as u32);
            },
            24 => '__kf_sw_1: {
                qdf_atomic_set((((&raw mut (*(ap_ctx)).ch_switch_in_progress)) as *mut atomic_t), (0 as i32));
                policy_mgr_set_chan_switch_complete_evt((*(hdd_ctx)).psoc);
                wlan_hdd_set_roaming_state(link_info, (((8 as i32)) as u32), ((1 as i32)) != 0);
                if (!(wlan_reg_is_dfs_for_freq((*(hdd_ctx)).pdev, (*(ap_ctx)).operating_chan_freq))) {
                    (*(ap_ctx)).dfs_cac_block_tx = ((0 as i32)) != 0;
                    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    if !(vdev).is_null() {
                        ucfg_dp_set_dfs_cac_tx(vdev, (*(ap_ctx)).dfs_cac_block_tx);
                        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
                    }
                }
                if (((((*(sap_ctx)).csa_reason) != ((((16 as i32)) as u32)))) && ((!(policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, (((*(link_info)).vdev_id) as u32)))))) {
                    hdd_hostapd_check_channel_post_csa(hdd_ctx, adapter);
                }
                qdf_status = qdf_event_set((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf_event_set failed! status: %d\0".as_ptr()) as *const u8), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), qdf_status);
                }
                if (((((*(sap_event)).sapevt).sap_chan_cng_rsp).ch_change_rsp_status) != ((0 as u32))) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"SAP[vdev%d] channel switch fail, will stop\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                    schedule_work((((&raw mut (*(link_info)).sap_stop_bss_work)) as *mut work_struct));
                    return (0 as u32);
                } else {
                    return hdd_hostapd_chan_change(link_info, sap_event);
                }
            },
            _ => '__kf_sw_1: {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"SAP message is not handled\0".as_ptr()) as *const u8));
                break '__lbl_stopbss;
                return (0 as u32);
            },
        }
        hdd_wext_send_event(dev, ((we_event) as u32), (((&raw mut (wrqu))) as *mut iwreq_data), ((we_custom_event_generic) as *const u8));
        __qdf_mem_free(((we_custom_start_event) as *mut core::ffi::c_void));
        __qdf_mem_free(((unknownSTAEvent) as *mut core::ffi::c_void));
        __qdf_mem_free(((maxAssocExceededEvent) as *mut core::ffi::c_void));
        return (0 as u32);
    } // label: stopbss
    {
        stopBssEvent = ((b"STOP-BSS.response\0".as_ptr()) as *mut u8);
        event_len = ((strlen(((stopBssEvent) as *const u8))) as i32);
        (*(hostapd_state)).bss_state = (0 as u32);
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
        if !(vdev).is_null() {
            ucfg_dp_set_bss_state_start(vdev, ((0 as i32)) != 0);
            __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8));
        }
        hdd_stop_tsf_sync(adapter);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d Disabling queues\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
        wlan_hdd_netif_queue_control(adapter, (((4 as i32)) as u32), (((1 as i32)) as u32));
        qdf_status = hdd_softap_stop_bss(adapter);
        if (!((((0 as u32)) == (qdf_status)))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"hdd_softap_stop_bss failed %d\0".as_ptr()) as *const u8), qdf_status);
            if ucfg_ipa_is_enabled() {
                ucfg_ipa_uc_disconnect_ap((*(hdd_ctx)).pdev, (*(adapter)).dev);
                ucfg_ipa_cleanup_dev_iface((*(hdd_ctx)).pdev, (*(adapter)).dev, (*(link_info)).vdev_id);
            }
        }
        we_custom_event = ((__qdf_mem_malloc((((64 as i32)) as u64), ((b"hdd_hostapd_sap_event_cb\0".as_ptr()) as *const u8), (((3729 as i32)) as u32))) as *mut u8);
        if (!(!(we_custom_event).is_null())) {
            return (((2 as i32)) as u32);
        }
        memset(((we_custom_event) as *mut core::ffi::c_void), (0 as i32), (4u64));
        memcpy(((we_custom_event) as *mut core::ffi::c_void), ((stopBssEvent) as *const core::ffi::c_void), ((event_len) as u64));
        memset((((((&raw mut (wrqu))) as *mut iwreq_data)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        ((wrqu).data).length = ((event_len) as u16);
        we_event = (35842 as i32);
        we_custom_event_generic = we_custom_event;
        hdd_wext_send_event(dev, ((we_event) as u32), (((&raw mut (wrqu))) as *mut iwreq_data), ((we_custom_event_generic) as *const u8));
        __qdf_mem_free(((we_custom_start_event) as *mut core::ffi::c_void));
        __qdf_mem_free(((unknownSTAEvent) as *mut core::ffi::c_void));
        __qdf_mem_free(((maxAssocExceededEvent) as *mut core::ffi::c_void));
        __qdf_mem_free(((we_custom_event) as *mut core::ffi::c_void));
        if (((((1 as i32)) as u32)) == (event_id)) {
            qdf_event_set((((&raw mut (*(hostapd_state)).qdf_stop_bss_event)) as *mut qdf_evt));
            ucfg_dp_bus_bw_compute_timer_try_stop((*(hdd_ctx)).psoc);
        }
        wlan_hdd_set_tx_flow_info();
    }
    return (0 as u32);
    0 as u32
}

// source line 3763
unsafe extern "C" fn hdd_softap_unpack_ie(mut mac_handle: *mut opaque_mac_handle, mut encrypt_type: *mut u32, mut mc_encrypt_type: *mut u32, mut akm_list: *mut tagCsrAuthList, mut mfp_capable: *mut bool, mut mfp_required: *mut bool, mut gen_ie_len: u16, mut gen_ie: *mut u8) -> i32 {
    let mut ret: u32 = 0 as u32;
    let mut rsn_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rsn_ie_len: u16 = 0 as u16;
    let mut i: u16 = 0 as u16;
    let mut dot11_rsn_ie: sDot11fIERSN = { let mut __init: sDot11fIERSN = core::mem::zeroed();
__init.present = (0 as u8);
__init };
    let mut dot11_wpa_ie: sDot11fIEWPA = { let mut __init: sDot11fIEWPA = core::mem::zeroed();
__init.present = (0 as u8);
__init };
    let mut dot11_wapi_ie: sDot11fIEWAPI = { let mut __init: sDot11fIEWAPI = core::mem::zeroed();
__init.present = (0 as u8);
__init };
    if (!(!(mac_handle).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL mac Handle\0".as_ptr()) as *const u8), ((b"hdd_softap_unpack_ie\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((gen_ie_len) as i32)) < ((2 as i32)))) || (((((gen_ie_len) as i32)) > ((138 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(gen_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((48 as i32))) {
        if ((((((gen_ie_len) as i32)) < ((2 as i32)))) || (((((gen_ie_len) as i32)) > ((138 as i32))))) {
            return (16 as i32);
        }
        rsn_ie = (gen_ie).wrapping_offset(((2 as i32)) as isize);
        rsn_ie_len = ((((((gen_ie_len) as i32)).wrapping_sub((2 as i32)))) as u16);
        memset((((((&raw mut (dot11_rsn_ie))) as *mut sDot11fIERSN)) as *mut core::ffi::c_void), (0 as i32), (146u64));
        ret = sme_unpack_rsn_ie(mac_handle, rsn_ie, ((rsn_ie_len) as u8), (((&raw mut (dot11_rsn_ie))) as *mut sDot11fIERSN), ((0 as i32)) != 0);
        if (!(((ret) == ((0 as u32))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unpack failed, 0x%x\0".as_ptr()) as *const u8), ((b"hdd_softap_unpack_ie\0".as_ptr()) as *const u8), ret);
            return ((22 as i32)).wrapping_neg();
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"pairwise cipher count: %d akm count:%d\0".as_ptr()) as *const u8), (((dot11_rsn_ie).pwise_cipher_suite_count) as i32), (((dot11_rsn_ie).akm_suite_cnt) as i32));
        {
            i = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((dot11_rsn_ie).akm_suite_cnt) as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(akm_list)).authType)) as *mut u32)).wrapping_offset((i) as isize)) = hdd_translate_rsn_to_csr_auth_type((((((((&raw mut (dot11_rsn_ie).akm_suite)) as *mut [u8; 4])).wrapping_offset((i) as isize))) as *mut u8));
            }
        }
        (*(akm_list)).numEntries = (((dot11_rsn_ie).akm_suite_cnt) as u32);
        (*(encrypt_type)) = hdd_translate_rsn_to_csr_encryption_type((((((((&raw mut (dot11_rsn_ie).pwise_cipher_suites)) as *mut [u8; 4])).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
        (*(mc_encrypt_type)) = hdd_translate_rsn_to_csr_encryption_type((((&raw mut (dot11_rsn_ie).gp_cipher_suite)) as *mut u8));
        (*(mfp_capable)) = (((0 as i32)) != ((((((*((((&raw mut (dot11_rsn_ie).RSN_Cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((128 as i32)))));
        (*(mfp_required)) = (((0 as i32)) != ((((((*((((&raw mut (dot11_rsn_ie).RSN_Cap)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((64 as i32)))));
    } else {
        if (((((*(gen_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((221 as i32))) {
            if ((((((gen_ie_len) as i32)) < ((6 as i32)))) || (((((gen_ie_len) as i32)) > ((48 as i32))))) {
                return (16 as i32);
            }
            rsn_ie = ((gen_ie).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((4 as i32)) as isize);
            rsn_ie_len = ((((((gen_ie_len) as i32)).wrapping_sub((6 as i32)))) as u16);
            memset((((((&raw mut (dot11_wpa_ie))) as *mut sDot11fIEWPA)) as *mut core::ffi::c_void), (0 as i32), (48u64));
            ret = dot11f_unpack_ie_wpa(((MAC_CONTEXT(mac_handle)) as *mut core::ffi::c_void), rsn_ie, ((rsn_ie_len) as u8), (((&raw mut (dot11_wpa_ie))) as *mut sDot11fIEWPA), ((0 as i32)) != 0);
            if (!(((ret) == ((0 as u32))))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unpack failed, 0x%x\0".as_ptr()) as *const u8), ((b"hdd_softap_unpack_ie\0".as_ptr()) as *const u8), ret);
                return ((22 as i32)).wrapping_neg();
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"WPA unicast cipher suite count: %d akm count: %d\0".as_ptr()) as *const u8), (((dot11_wpa_ie).unicast_cipher_count) as i32), (((dot11_wpa_ie).auth_suite_count) as i32));
            {
                i = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((((dot11_wpa_ie).auth_suite_count) as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (*(akm_list)).authType)) as *mut u32)).wrapping_offset((i) as isize)) = hdd_translate_wpa_to_csr_auth_type((((((((&raw mut (dot11_wpa_ie).auth_suites)) as *mut [u8; 4])).wrapping_offset((i) as isize))) as *mut u8));
                }
            }
            (*(akm_list)).numEntries = (((dot11_wpa_ie).auth_suite_count) as u32);
            (*(encrypt_type)) = hdd_translate_wpa_to_csr_encryption_type((((((((&raw mut (dot11_wpa_ie).unicast_ciphers)) as *mut [u8; 4])).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
            (*(mc_encrypt_type)) = hdd_translate_wpa_to_csr_encryption_type((((&raw mut (dot11_wpa_ie).multicast_cipher)) as *mut u8));
            (*(mfp_capable)) = ((0 as i32)) != 0;
            (*(mfp_required)) = ((0 as i32)) != 0;
        } else {
            if (((((*(gen_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((68 as i32))) {
                if ((((((gen_ie_len) as i32)) < ((12 as i32)))) || (((((gen_ie_len) as i32)) > ((110 as i32))))) {
                    return (16 as i32);
                }
                rsn_ie = (gen_ie).wrapping_offset(((2 as i32)) as isize);
                rsn_ie_len = ((((((gen_ie_len) as i32)).wrapping_sub((2 as i32)))) as u16);
                memset((((((&raw mut (dot11_wapi_ie))) as *mut sDot11fIEWAPI)) as *mut core::ffi::c_void), (0 as i32), (48u64));
                ret = dot11f_unpack_ie_wapi(((MAC_CONTEXT(mac_handle)) as *mut core::ffi::c_void), rsn_ie, ((rsn_ie_len) as u8), (((&raw mut (dot11_wapi_ie))) as *mut sDot11fIEWAPI), ((0 as i32)) != 0);
                if (!(((ret) == ((0 as u32))))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unpack failed, 0x%x\0".as_ptr()) as *const u8), ((b"hdd_softap_unpack_ie\0".as_ptr()) as *const u8), ret);
                    return ((22 as i32)).wrapping_neg();
                }
                __qdf_trace_noop((((51 as i32)) as u32), ((b"WAPI unicast cipher suite count: %d akm count: %d\0".as_ptr()) as *const u8), (((dot11_wapi_ie).unicast_cipher_suite_count) as i32), (((dot11_wapi_ie).akm_suite_count) as i32));
                {
                    i = (0 as u16);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((((dot11_wapi_ie).akm_suite_count) as i32)))) { break '__kf_loop_3; }
                        (*((((&raw mut (*(akm_list)).authType)) as *mut u32)).wrapping_offset((i) as isize)) = hdd_translate_wapi_to_csr_auth_type((((((((&raw mut (dot11_wapi_ie).akm_suites)) as *mut [u8; 4])).wrapping_offset((i) as isize))) as *mut u8));
                    }
                }
                (*(akm_list)).numEntries = (((dot11_wapi_ie).akm_suite_count) as u32);
                (*(encrypt_type)) = hdd_translate_wapi_to_csr_encryption_type((((((((&raw mut (dot11_wapi_ie).unicast_cipher_suites)) as *mut [u8; 4])).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                (*(mc_encrypt_type)) = hdd_translate_wapi_to_csr_encryption_type((((&raw mut (dot11_wapi_ie).multicast_cipher_suite)) as *mut u8));
                (*(mfp_capable)) = ((0 as i32)) != 0;
                (*(mfp_required)) = ((0 as i32)) != 0;
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: gen_ie[0]: %d\0".as_ptr()) as *const u8), ((b"hdd_softap_unpack_ie\0".as_ptr()) as *const u8), (((*(gen_ie).wrapping_offset(((0 as i32)) as isize))) as i32));
                return (16 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 3916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_is_sta_connect_or_link_switch_in_prog(mut hdd_ctx: *mut hdd_context, mut op_mode: u32) -> bool {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut dbgid: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut is_connecting: bool = false;
    let mut is_switching_link: bool = false;
    let mut key_exchng_in_prog: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
                next_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
                dbgid = (((5 as i32)) as u32);
                is_connecting = ((0 as i32)) != 0;
                is_switching_link = ((0 as i32)) != 0;
                key_exchng_in_prog = ((0 as i32)) != 0;
                if (!(!(hdd_ctx).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is NULL\0".as_ptr()) as *const u8), ((b"hdd_is_sta_connect_or_link_switch_in_prog\0".as_ptr()) as *const u8));
                    return ((0 as i32)) != 0;
                }
                { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_is_sta_connect_or_link_switch_in_prog\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!((!((!(!(adapter).is_null())))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (((((*(adapter)).device_mode) != ((0 as u32)))) && ((((*(adapter)).device_mode) != ((((2 as i32)) as u32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                {
                    { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                        if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
                        sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
                        is_connecting = hdd_cm_is_connecting(link_info);
                        if (((!(is_connecting))) && ((((wlan_hdd_is_link_switch_in_progress(link_info)) as i32)) != 0)) {
                            is_switching_link = ((1 as i32)) != 0;
                        }
                        if ((op_mode) == ((((3 as i32)) as u32))) {
                            key_exchng_in_prog = sme_is_sta_key_exchange_in_progress((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id);
                        }
                        if (((((!(is_connecting))) && ((!(is_switching_link))))) && ((!(key_exchng_in_prog)))) {
                            continue '__kf_loop_1;
                        }
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id %d: connecting %d switching link %d key_exchng_in_prog %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((is_connecting) as i32), ((is_switching_link) as i32), ((key_exchng_in_prog) as i32));
                        hdd_adapter_dev_put_debug(adapter, dbgid);
                        if !(next_adapter).is_null() {
                            hdd_adapter_dev_put_debug(next_adapter, dbgid);
                        }
                        return ((1 as i32)) != 0;
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next_adapter
            2 => {
                hdd_adapter_dev_put_debug(adapter, dbgid);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_is_sta_connect_or_link_switch_in_prog\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                return ((0 as i32)) != 0;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    false
}

// source line 3978
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_softap_set_channel_change(mut link_info: *mut wlan_hdd_link_info, mut target_chan_freq: i32, mut ccfs1: u32, mut target_bw: u32, mut punct_bitmap: u32, mut forced: bool, mut allow_blocking: bool) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut beacon: *mut hdd_beacon_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut sta_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut conc_rule1: u8 = 0 as u8;
    let mut sta_sap_scc_on_dfs_chnl: u8 = 0 as u8;
    let mut is_p2p_go_session: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut strict: bool = false;
    let mut sta_cnt: u32 = 0 as u32;
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    let mut rsn_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rsnxe_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut crypto_params: wlan_crypto_params = core::mem::zeroed::<wlan_crypto_params>();
    let mut capable: bool = false;
    let mut is_wps: bool = false;
    let mut keymgmt: i32 = 0 as i32;
    let mut pm_con_mode: u32 = 0 as u32;
    let mut is_ll_lt_sap_vdev: bool = false;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_end: {
        ret = (0 as i32);
        adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
        hdd_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
        sta_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
        conc_rule1 = (0 as u8);
        is_p2p_go_session = ((0 as i32)) != 0;
        sta_cnt = (0 as u32);
        ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
        crypto_params = { let mut __init: wlan_crypto_params = core::mem::zeroed();
__init.authmodeset = (0 as u32);
__init };
        if (!(!(link_info).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        beacon = (((*(link_info)).session).ap).beacon;
        adapter = (*(link_info)).adapter;
        hdd_ctx = (*(adapter)).hdd_ctx;
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            return ret;
        }
        if (((((*(adapter)).device_mode) != ((((1 as i32)) as u32)))) && ((((*(adapter)).device_mode) != ((((3 as i32)) as u32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
        if (!(!(sap_ctx).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
        if (((((hdd_is_sta_connect_or_link_switch_in_prog(hdd_ctx, (*(adapter)).device_mode)) as i32)) != 0) || ((((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))) && ((((ucfg_p2p_is_p2p_go_noa_in_progress((*(hdd_ctx)).pdev, (*(link_info)).vdev_id)) as i32)) != 0)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d Do not allow CSA, STA connect/link switch/eapol/noa is in progress\0".as_ptr()) as *const u8), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
            return ((16 as i32)).wrapping_neg();
        }
        is_ll_lt_sap_vdev = policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, (((*(link_info)).vdev_id) as u32));
        if (((((((is_ll_lt_sap_vdev) as i32)) != 0) && ((((*(sap_ctx)).csa_reason) != ((((10 as i32)) as u32)))))) && ((((*(sap_ctx)).csa_reason) != ((((2 as i32)) as u32))))) {
            wlan_hdd_set_sap_csa_reason((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (((16 as i32)) as u8));
            hdd_dcs_trigger_csa_for_ll_lt_sap((*(hdd_ctx)).psoc, hdd_ctx, (*(link_info)).vdev_id, (0 as u32));
            return ret;
        }
        pm_con_mode = policy_mgr_qdf_opmode_to_pm_con_mode((*(hdd_ctx)).psoc, (*(adapter)).device_mode, (*(link_info)).vdev_id);
        if (!(policy_mgr_ll_lt_sap_allow_csa((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, ((target_chan_freq) as u32), pm_con_mode))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d Reject CSA on %d, due to LL LT SAP concurecny\0".as_ptr()) as *const u8), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), target_chan_freq);
            return ((22 as i32)).wrapping_neg();
        }
        if (((((wlan_reg_is_6ghz_chan_freq(((target_chan_freq) as u16))) as i32)) != 0) && ((!(wlan_reg_is_6ghz_band_set((*(hdd_ctx)).pdev))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 6 GHz band disabled\0".as_ptr()) as *const u8), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        ret = hdd_validate_channel_and_bandwidth(adapter, ((target_chan_freq) as u32), ccfs1, target_bw);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid CH and BW combo\0".as_ptr()) as *const u8), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8));
            return ret;
        }
        if wlan_reg_is_6ghz_chan_freq(((target_chan_freq) as u16)) {
            rsn_ie = wlan_get_ie_ptr_from_eid((((48 as i32)) as u8), (((*(beacon)).tail) as *const u8), (*(beacon)).tail_len);
            rsnxe_ie = wlan_get_ie_ptr_from_eid((((244 as i32)) as u8), (((*(beacon)).tail) as *const u8), (*(beacon)).tail_len);
            if !(rsn_ie).is_null() {
                wlan_crypto_rsnie_check((((&raw mut (crypto_params))) as *mut wlan_crypto_params), rsn_ie);
            }
            keymgmt = wlan_crypto_get_param((*(sap_ctx)).vdev, (((7 as i32)) as u32));
            if ((keymgmt) < ((0 as i32))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid keymgmt\0".as_ptr()) as *const u8), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            is_wps = ((if (((*(adapter)).device_mode) == ((((3 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            capable = wlan_cm_6ghz_allowed_for_akm((*(hdd_ctx)).psoc, ((keymgmt) as u32), (crypto_params).rsn_caps, rsnxe_ie, (0 as u8), is_wps);
            if (!(capable)) {
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 6Ghz channel switch not capable\0".as_ptr()) as *const u8), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                return ((22 as i32)).wrapping_neg();
            }
        }
        sta_adapter = hdd_get_adapter(hdd_ctx, (0 as u32));
        ucfg_policy_mgr_get_conc_rule1((*(hdd_ctx)).psoc, (((&raw mut (conc_rule1))) as *mut u8));
        if ((!(sta_adapter).is_null()) && ((((conc_rule1) as i32)) != 0)) {
            sta_ctx = (((&raw mut ((*((*(sta_adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
            if hdd_cm_is_vdev_associated((*(sta_adapter)).deflink) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel switch not allowed after STA connection with conc_custom_rule1 enabled\0".as_ptr()) as *const u8), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8));
                return ((16 as i32)).wrapping_neg();
            }
        }
        sta_cnt = policy_mgr_mode_specific_connection_count((*(hdd_ctx)).psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
        status = policy_mgr_get_sta_sap_scc_on_dfs_chnl((*(hdd_ctx)).psoc, (((&raw mut (sta_sap_scc_on_dfs_chnl))) as *mut u8));
        if (((0 as u32)) != (status)) {
            return ((status) as i32);
        }
        if (!(policy_mgr_is_sap_go_interface_allowed_on_indoor((*(hdd_ctx)).pdev, (*(link_info)).vdev_id, ((target_chan_freq) as u32)))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Channel switch is not allowed to indoor frequency %d\0".as_ptr()) as *const u8), target_chan_freq);
            return ((22 as i32)).wrapping_neg();
        }
        if (((((((!((sta_cnt) != 0))) && ((!(policy_mgr_is_hw_dbs_capable((*(hdd_ctx)).psoc)))))) && (((((sta_sap_scc_on_dfs_chnl) as i32)) == ((1 as i32)))))) && ((((((wlan_reg_is_dfs_for_freq((*(hdd_ctx)).pdev, ((target_chan_freq) as u32))) as i32)) != 0) || ((((((wlan_reg_is_5ghz_ch_freq(((target_chan_freq) as u32))) as i32)) != 0) && (((target_bw) == ((((3 as i32)) as u32))))))))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Channel switch not allowed for non-DBS HW on DFS channel %d width %d\0".as_ptr()) as *const u8), target_chan_freq, target_bw);
            return ((22 as i32)).wrapping_neg();
        }
        if ((qdf_atomic_inc_return((((&raw mut (*(ap_ctx)).ch_switch_in_progress)) as *mut atomic_t))) > ((1 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel switch in progress!!\0".as_ptr()) as *const u8), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8));
            return ((16 as i32)).wrapping_neg();
        }
        (ch_params).ch_width = target_bw;
        (ch_params).mhz_freq_seg1 = ccfs1;
        wlan_reg_set_input_punc_bitmap((((&raw mut (ch_params))) as *mut ch_params), ((punct_bitmap) as u16));
        target_bw = wlansap_get_csa_chanwidth_from_phymode(sap_ctx, ((target_chan_freq) as u32), (((&raw mut (ch_params))) as *mut ch_params));
        pm_con_mode = policy_mgr_qdf_opmode_to_pm_con_mode((*(hdd_ctx)).psoc, (*(adapter)).device_mode, (*(link_info)).vdev_id);
        if (!(policy_mgr_allow_concurrency_csa((*(hdd_ctx)).psoc, pm_con_mode, ((target_chan_freq) as u32), policy_mgr_get_bw(target_bw), (((*(link_info)).vdev_id) as u32), forced, (*(sap_ctx)).csa_reason))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Channel switch failed due to concurrency check failure\0".as_ptr()) as *const u8), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8));
            qdf_atomic_set((((&raw mut (*(ap_ctx)).ch_switch_in_progress)) as *mut atomic_t), (0 as i32));
            return ((22 as i32)).wrapping_neg();
        }
        status = policy_mgr_ap_csa_request((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (*(sap_ctx)).chan_freq, (*(sap_ctx)).csa_reason, ((target_chan_freq) as u32), target_bw, forced, allow_blocking);
        if ((((status) == ((((24 as i32)) as u32)))) || (((status) != ((0 as u32))))) {
            qdf_atomic_set((((&raw mut (*(ap_ctx)).ch_switch_in_progress)) as *mut atomic_t), (0 as i32));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"defer csa request status %d\0".as_ptr()) as *const u8), status);
            if ((status) == ((((24 as i32)) as u32))) {
                ret = (0 as i32);
            } else {
                if ((status) == ((((8 as i32)) as u32))) {
                    ret = ((16 as i32)).wrapping_neg();
                } else {
                    ret = ((22 as i32)).wrapping_neg();
                }
            }
            return ret;
        }
        if (((((sme_is_any_session_in_middle_of_roaming((*(hdd_ctx)).mac_handle)) as i32)) != 0) || ((((hdd_is_roaming_in_progress(hdd_ctx)) as i32)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Channel switch not allowed as reassoc in progress\0".as_ptr()) as *const u8), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8));
            qdf_atomic_set((((&raw mut (*(ap_ctx)).ch_switch_in_progress)) as *mut atomic_t), (0 as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        wlan_hdd_set_roaming_state(link_info, (((8 as i32)) as u32), ((0 as i32)) != 0);
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            qdf_atomic_set((((&raw mut (*(ap_ctx)).ch_switch_in_progress)) as *mut atomic_t), (0 as i32));
            wlan_hdd_set_roaming_state(link_info, (((8 as i32)) as u32), ((1 as i32)) != 0);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((3 as i32)) as u32))) {
            is_p2p_go_session = ((1 as i32)) != 0;
        } else {
            forced = wlansap_override_csa_strict_for_sap((*(hdd_ctx)).mac_handle, sap_ctx, ((target_chan_freq) as u32), forced);
        }
        __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8));
        strict = is_p2p_go_session;
        strict = (((((strict) as i32)) != 0) || ((((forced) as i32)) != 0));
        hdd_place_marker(adapter, ((b"CHANNEL CHANGE\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
        status = wlansap_set_channel_change_with_csa((*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context, ((target_chan_freq) as u32), ccfs1, target_bw, punct_bitmap, strict);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP set channel failed for channel freq: %d, bw: %d\0".as_ptr()) as *const u8), ((b"hdd_softap_set_channel_change\0".as_ptr()) as *const u8), target_chan_freq, target_bw);
            qdf_atomic_set((((&raw mut (*(ap_ctx)).ch_switch_in_progress)) as *mut atomic_t), (0 as i32));
            wlan_hdd_set_roaming_state(link_info, (((8 as i32)) as u32), ((1 as i32)) != 0);
            ret = ((22 as i32)).wrapping_neg();
        }
    } // label: end
    if (ret) != 0 {
        policy_mgr_ap_csa_end((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, ((1 as i32)) != 0, ((1 as i32)) != 0);
    }
    return ret;
    0 as i32
}

// source line 4317
#[inline(always)]
unsafe extern "C" fn wlan_hdd_get_sap_restriction_mask(mut hdd_ctx: *mut hdd_context) -> u32 {
    return ((*(hdd_ctx)).coex_avoid_freq_list).restriction_mask;
}

// source line 4330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_stop_sap_set_tx_power(mut psoc: *mut wlan_objmgr_psoc, mut link_info: *mut wlan_hdd_link_info) {
    let mut vdev: *mut wlan_objmgr_vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_stop_sap_set_tx_power\0".as_ptr()) as *const u8));
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut psoc_priv_obj: *mut wlan_regulatory_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_regulatory_psoc_priv_obj);
    let mut set_tx_power: i32 = 0 as i32;
    let mut tx_power: i32 = (0 as i32);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut restriction_mask: u32 = 0 as u32;
    let mut ch_loop: i32 = 0 as i32;
    let mut unsafe_chan_count: i32 = 0 as i32;
    let mut unsafe_ch_list: *mut unsafe_ch_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut unsafe_ch_list);
    let mut chan_freq: u32 = 0 as u32;
    let mut is_valid_txpower: bool = ((0 as i32)) != 0;
    if (!(!(vdev).is_null())) {
        return;
    }
    pdev = wlan_vdev_get_pdev(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_stop_sap_set_tx_power\0".as_ptr()) as *const u8));
    psoc_priv_obj = reg_get_psoc_obj(psoc);
    if (!(!(psoc_priv_obj).is_null())) {
        qdf_trace_msg((((81 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg psoc private obj is NULL\0".as_ptr()) as *const u8), ((b"hdd_stop_sap_set_tx_power\0".as_ptr()) as *const u8));
        return;
    }
    restriction_mask = wlan_hdd_get_sap_restriction_mask(hdd_ctx);
    sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sap_ctx\0".as_ptr()) as *const u8), ((b"hdd_stop_sap_set_tx_power\0".as_ptr()) as *const u8));
        return;
    }
    sap_config = (((&raw mut (((*(link_info)).session).ap).sap_config)) as *mut sap_config);
    if (!(!(sap_config).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sap_config\0".as_ptr()) as *const u8), ((b"hdd_stop_sap_set_tx_power\0".as_ptr()) as *const u8));
        return;
    }
    chan_freq = (*(sap_ctx)).chan_freq;
    unsafe_ch_list = (((&raw mut (*(psoc_priv_obj)).unsafe_chan_list)) as *mut unsafe_ch_list);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev id %d Restriction_mask %d CSA reason %d \0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), restriction_mask, (*(sap_ctx)).csa_reason);
    if (((*(sap_ctx)).csa_reason) == ((((6 as i32)) as u32))) {
        if (((((restriction_mask) as u64)) & ((2 as u64)))) != 0 {
            schedule_work((((&raw mut (*(link_info)).sap_stop_bss_work)) as *mut work_struct));
        } else {
            unsafe_chan_count = (((*(unsafe_ch_list)).chan_cnt) as i32);
            qdf_copy_macaddr((((&raw mut (bssid))) as *mut qdf_mac_addr), (((((&raw mut (*(sap_config)).self_macaddr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            set_tx_power = ((wlan_reg_get_channel_reg_power_for_freq(pdev, chan_freq)) as i32);
            {
                ch_loop = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ch_loop; let __nv = (__old).wrapping_add(1); ch_loop = __nv; __old }; }
                    if !(((ch_loop) < (unsafe_chan_count))) { break '__kf_loop_1; }
                    if (((((*((((&raw mut (*(unsafe_ch_list)).chan_freq_list)) as *mut u16)).wrapping_offset((ch_loop) as isize))) as u32)) == (chan_freq)) {
                        tx_power = (*((((&raw mut (*(unsafe_ch_list)).txpower)) as *mut i32)).wrapping_offset((ch_loop) as isize));
                        is_valid_txpower = (*((((&raw mut (*(unsafe_ch_list)).is_valid_txpower)) as *mut bool)).wrapping_offset((ch_loop) as isize));
                        break '__kf_loop_1;
                    }
                }
            }
            if is_valid_txpower {
                set_tx_power = (if ((set_tx_power) < (tx_power)) { set_tx_power } else { tx_power });
            }
            if (((0 as u32)) != (sme_set_tx_power((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, bssid, (*(adapter)).device_mode, set_tx_power))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Setting tx power failed\0".as_ptr()) as *const u8), ((b"hdd_stop_sap_set_tx_power\0".as_ptr()) as *const u8));
            }
        }
    }
}

// source line 4414
unsafe extern "C" fn hdd_is_valid_sap_mode(mut link_info: *mut wlan_hdd_link_info) -> bool {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    if (__hdd_validate_adapter((*(link_info)).adapter, ((b"hdd_is_valid_sap_mode\0".as_ptr()) as *const u8))) != 0 {
        return ((0 as i32)) != 0;
    }
    if (((((*(adapter)).device_mode) != ((((3 as i32)) as u32)))) && ((((*(adapter)).device_mode) != ((((1 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Device mode: %d, is not SAP or P2P_GO\0".as_ptr()) as *const u8), ((b"hdd_is_valid_sap_mode\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 4432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sap_restart_with_channel_switch(mut psoc: *mut wlan_objmgr_psoc, mut link_info: *mut wlan_hdd_link_info, mut target_chan_freq: u32, mut target_bw: u32, mut forced: bool) -> u32 {
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid link_info\0".as_ptr()) as *const u8), ((b"hdd_sap_restart_with_channel_switch\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret = hdd_softap_set_channel_change(link_info, ((target_chan_freq) as i32), (0 as u32), target_bw, (0 as u32), forced, ((0 as i32)) != 0);
    if (((ret) != 0) && (((ret) != (((16 as i32)).wrapping_neg())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d channel switch failed\0".as_ptr()) as *const u8), ((b"hdd_sap_restart_with_channel_switch\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
        if (!(hdd_is_valid_sap_mode(link_info))) {
            return (((4 as i32)) as u32);
        }
        hdd_stop_sap_set_tx_power(psoc, link_info);
    }
    return qdf_status_from_os_return(ret);
}

// source line 4461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sap_restart_chan_switch_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_freq: u32, mut channel_bw: u32, mut forced: bool) -> u32 {
    let mut link_info: *mut wlan_hdd_link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"hdd_sap_restart_chan_switch_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return hdd_sap_restart_with_channel_switch(psoc, link_info, ch_freq, channel_bw, forced);
}

// source line 4477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_check_cc_intf_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_freq: *mut u32) -> u32 {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sap_context: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"wlan_hdd_check_cc_intf_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SOFTAP_BSS_STARTED not set\0".as_ptr()) as *const u8), ((b"wlan_hdd_check_cc_intf_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    sap_context = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    if (!(!(sap_context).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_context is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_check_cc_intf_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((0 as u32)) != (wlansap_context_get(sap_context))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_context is invalid\0".as_ptr()) as *const u8), ((b"wlan_hdd_check_cc_intf_cb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(ch_freq)) = ((wlansap_check_cc_intf(sap_context)) as u32);
    wlansap_context_put(sap_context);
    return (0 as u32);
}

// source line 4511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_set_sap_csa_reason(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reason: u8) {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_sap_csa_reason\0".as_ptr()) as *const u8));
        return;
    }
    sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    if !(sap_ctx).is_null() {
        (*(sap_ctx)).csa_reason = ((reason) as u32);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d CSA reason %d %s\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((reason) as i32), sap_get_csa_reason_str(((reason) as u32)));
}

// source line 4530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_channel_for_sap_restart(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_freq: *mut u32) -> u32 {
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut hdd_ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut mcc_to_scc_switch: u8 = 0 as u8;
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    let mut ap_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sap_ch_freq: u32 = 0 as u32;
    let mut intf_ch_freq: u32 = 0 as u32;
    let mut temp_ch_freq: u32 = 0 as u32;
    let mut sap_context: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut csa_reason: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut use_sap_original_bw: bool = false;
    '__lbl_force_restart_chan: {
        '__lbl_sap_restart: {
            mcc_to_scc_switch = (0 as u8);
            ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
            csa_reason = (((5 as i32)) as u32);
            use_sap_original_bw = ((0 as i32)) != 0;
            if (!(!(ch_freq).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null parameters\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_channel_for_sap_restart\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
            if (!(!(link_info).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_channel_for_sap_restart\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            ap_adapter = (*(link_info)).adapter;
            hdd_ctx = (*(ap_adapter)).hdd_ctx;
            if (!(!(hdd_ctx).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_channel_for_sap_restart\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(ap_adapter)).deflink)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(ap_adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(ap_adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SOFTAP_BSS_STARTED not set\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_channel_for_sap_restart\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            hdd_ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
            mac_handle = (*(hdd_ctx)).mac_handle;
            if (!(!(mac_handle).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac_handle is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_channel_for_sap_restart\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            sap_context = (*(hdd_ap_ctx)).sap_context;
            if (!(!(sap_context).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_context is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_channel_for_sap_restart\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            if (((0 as u32)) != (wlansap_context_get(sap_context))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_context is invalid\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_channel_for_sap_restart\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            policy_mgr_get_original_bw_for_sap_restart(psoc, (((&raw mut (use_sap_original_bw))) as *mut bool));
            if use_sap_original_bw {
                (ch_params).ch_width = (((*(sap_context)).ch_width_orig) as u32);
            } else {
                (ch_params).ch_width = (((9 as i32)) as u32);
            }
            if policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32)) {
                if (!(__policy_mgr_is_ll_lt_sap_restart_required(psoc, (0 as u32), ((b"wlan_hdd_get_channel_for_sap_restart\0".as_ptr()) as *const u8)))) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d freq %d, LL LT SAP dont need Channel change\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(sap_context)).chan_freq);
                    wlansap_context_put(sap_context);
                    return (((16 as i32)) as u32);
                }
                (*(sap_context)).csa_reason = (((16 as i32)) as u32);
                break '__lbl_force_restart_chan;
            } else {
                intf_ch_freq = wlansap_get_chan_band_restrict(sap_context, (((&raw mut (csa_reason))) as *mut u32));
                if (((!((intf_ch_freq) != 0))) && (((((csa_reason) == ((((11 as i32)) as u32)))) || (((csa_reason) == ((((9 as i32)) as u32))))))) {
                    schedule_work((((&raw mut (*(link_info)).sap_stop_bss_work)) as *mut work_struct));
                    wlansap_context_put(sap_context);
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Stop SAP as no valid channel found\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_channel_for_sap_restart\0".as_ptr()) as *const u8));
                    return (((16 as i32)) as u32);
                }
            }
            if (((intf_ch_freq) != 0) && (((intf_ch_freq) != ((*(sap_context)).chan_freq)))) {
                break '__lbl_sap_restart;
            }
            if policy_mgr_is_sap_restart_required_after_sta_disconnect(psoc, ((vdev_id) as u32), (((&raw mut (intf_ch_freq))) as *mut u32), (!((!(((((((*(link_info)).session).ap).sap_config).acs_cfg).acs_mode) != 0))))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Move the sap (vdev %d) to user configured channel %u\0".as_ptr()) as *const u8), ((vdev_id) as i32), intf_ch_freq);
                break '__lbl_sap_restart;
            }
            if (((((*(ap_adapter)).device_mode) == ((((3 as i32)) as u32)))) && ((!(policy_mgr_go_scc_enforced(psoc))))) {
                wlansap_context_put(sap_context);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"p2p go no scc required\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            if (((((((((*(ap_adapter)).device_mode) == ((((3 as i32)) as u32)))) && ((((policy_mgr_go_scc_enforced(psoc)) as i32)) != 0))) && ((!(policy_mgr_is_go_scc_strict(psoc)))))) && (((((wlan_vdev_get_peer_count((*(sap_context)).vdev)) as i32)) == ((1 as i32))))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"p2p go liberal mode enabled. Skipping CSA\0".as_ptr()) as *const u8));
                wlansap_context_put(sap_context);
                return (((16 as i32)) as u32);
            }
            ucfg_policy_mgr_get_mcc_scc_switch((*(hdd_ctx)).psoc, (((&raw mut (mcc_to_scc_switch))) as *mut u8));
            policy_mgr_get_chan_by_session_id(psoc, vdev_id, (((&raw mut (sap_ch_freq))) as *mut u32));
            if (!(policy_mgr_is_restart_sap_required((*(hdd_ctx)).psoc, vdev_id, sap_ch_freq, ((mcc_to_scc_switch) as u32)))) {
                wlansap_context_put(sap_context);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"SAP needn't restart\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            intf_ch_freq = ((wlansap_check_cc_intf(sap_context)) as u32);
            temp_ch_freq = (if (intf_ch_freq) != 0 { intf_ch_freq } else { sap_ch_freq });
            wlansap_get_csa_chanwidth_from_phymode(sap_context, temp_ch_freq, (((&raw mut (ch_params))) as *mut ch_params));
            if (((5 as i32)) != (((mcc_to_scc_switch) as i32))) {
                if (((0 as u32)) != (policy_mgr_valid_sap_conc_channel_check((*(hdd_ctx)).psoc, (((&raw mut (intf_ch_freq))) as *mut u32), sap_ch_freq, vdev_id, (((&raw mut (ch_params))) as *mut ch_params)))) {
                    schedule_work((((&raw mut (*(link_info)).sap_stop_bss_work)) as *mut work_struct));
                    wlansap_context_put(sap_context);
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d can't move sap to chan(freq): %u, stopping SAP\0".as_ptr()) as *const u8), ((vdev_id) as i32), intf_ch_freq);
                    return (((16 as i32)) as u32);
                }
            }
        } // label: sap_restart
        if (!((intf_ch_freq) != 0)) {
            if ((csa_reason) == ((((6 as i32)) as u32))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d Unable to find safe channel, Hence stop the SAP or Set Tx power\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                wlan_hdd_set_sap_csa_reason(psoc, vdev_id, ((csa_reason) as u8));
                hdd_stop_sap_set_tx_power(psoc, link_info);
            } else {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d no channel found to switch\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            }
            wlansap_context_put(sap_context);
            return (((16 as i32)) as u32);
        }
        wlan_hdd_set_sap_csa_reason(psoc, vdev_id, ((csa_reason) as u8));
        if (((ch_params).ch_width) == ((((9 as i32)) as u32))) {
            wlansap_get_csa_chanwidth_from_phymode(sap_context, intf_ch_freq, (((&raw mut (ch_params))) as *mut ch_params));
        }
        if (((((*(sap_context)).csa_reason) == ((((6 as i32)) as u32)))) && ((!(policy_mgr_check_bw_with_unsafe_chan_freq((*(hdd_ctx)).psoc, (ch_params).mhz_freq_seg0, (ch_params).ch_width))))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"SAP bw shrink to 20M for unsafe from %d\0".as_ptr()) as *const u8), (ch_params).ch_width);
            (ch_params).ch_width = (0 as u32);
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"SAP CSA vdev %d, Freq: %d -> %d bw %d freq0 %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((*(hdd_ap_ctx)).sap_config).chan_freq, intf_ch_freq, (ch_params).ch_width, (ch_params).mhz_freq_seg0);
        (*(hdd_ap_ctx)).bss_stop_reason = (((1 as i32)) as u32);
        (*(ch_freq)) = intf_ch_freq;
    } // label: force_restart_chan
    status = hdd_sap_restart_chan_switch_cb(psoc, vdev_id, (*(ch_freq)), (ch_params).ch_width, ((0 as i32)) != 0);
    wlansap_context_put(sap_context);
    return status;
    0 as u32
}

// source line 4728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_sap_acs_band(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut acs_band: *mut u32) -> u32 {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
    if (((!(!(link_info).is_null()))) || ((((((*((*(link_info)).adapter)).device_mode) != ((((3 as i32)) as u32)))) && ((((*((*(link_info)).adapter)).device_mode) != ((((1 as i32)) as u32))))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev or device mode\0".as_ptr()) as *const u8), ((b"wlan_get_sap_acs_band\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    sap_config = (((&raw mut (((*(link_info)).session).ap).sap_config)) as *mut sap_config);
    if (!((((*(sap_config)).acs_cfg).acs_mode) != 0)) {
        (*(acs_band)) = (((4 as i32)) as u32);
    } else {
        (*(acs_band)) = ((*(sap_config)).acs_cfg).band;
    }
    return (0 as u32);
}

// source line 4754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_ap_prefer_conc_ch_params(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut chan_freq: u32, mut ch_params: *mut ch_params) -> u32 {
    let mut hdd_ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut sap_context: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut link_info: *mut wlan_hdd_link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
    if (((!(!(link_info).is_null()))) || ((((((*((*(link_info)).adapter)).device_mode) != ((((3 as i32)) as u32)))) && ((((*((*(link_info)).adapter)).device_mode) != ((((1 as i32)) as u32))))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev or device mode\0".as_ptr()) as *const u8), ((b"wlan_get_ap_prefer_conc_ch_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    hdd_ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    sap_context = (*(hdd_ap_ctx)).sap_context;
    if (!(!(sap_context).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_context is null\0".as_ptr()) as *const u8), ((b"wlan_get_ap_prefer_conc_ch_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((0 as u32)) != (wlansap_context_get(sap_context))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_context is invalid\0".as_ptr()) as *const u8), ((b"wlan_get_ap_prefer_conc_ch_params\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlansap_get_csa_chanwidth_from_phymode(sap_context, chan_freq, ch_params);
    wlansap_context_put(sap_context);
    return (0 as u32);
}

// source line 4789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_ap_6ghz_capable(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut keymgmt: i32 = 0 as i32;
    let mut ap_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut sap_context: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut capable: u32 = (0 as u32);
    let mut __loc_con_mode: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"hdd_get_ap_6ghz_capable\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((5 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL %d\0".as_ptr()) as *const u8), ((b"hdd_get_ap_6ghz_capable\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (0 as u32);
    }
    link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev %d\0".as_ptr()) as *const u8), ((b"hdd_get_ap_6ghz_capable\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((5 as i32)) as u32));
        return (0 as u32);
    }
    ap_adapter = (*(link_info)).adapter;
    __loc_con_mode = policy_mgr_qdf_opmode_to_pm_con_mode(psoc, (*(ap_adapter)).device_mode, vdev_id);
    if (((!(policy_mgr_is_beaconing_mode(__loc_con_mode)))) || ((!(policy_mgr_is_6ghz_conc_mode_supported(psoc, __loc_con_mode))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected device mode %d\0".as_ptr()) as *const u8), ((b"hdd_get_ap_6ghz_capable\0".as_ptr()) as *const u8), (*(ap_adapter)).device_mode);
        wlan_objmgr_vdev_release_ref(vdev, (((5 as i32)) as u32));
        return (0 as u32);
    }
    ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    sap_config = (((&raw mut (*(ap_ctx)).sap_config)) as *mut sap_config);
    sap_context = (*(ap_ctx)).sap_context;
    if (((0 as u32)) != (wlansap_context_get(sap_context))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_context is get failed %d\0".as_ptr()) as *const u8), ((b"hdd_get_ap_6ghz_capable\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((5 as i32)) as u32));
        return (0 as u32);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if wlan_reg_is_6ghz_chan_freq((((*(ap_ctx)).operating_chan_freq) as u16)) {
            { let __old = capable; let __nv = (__old | ((((2 as i32)) as u32))); capable = __nv; __nv };
        }
    } else {
        if wlan_reg_is_6ghz_chan_freq((((*(sap_config)).chan_freq) as u16)) {
            { let __old = capable; let __nv = (__old | ((((2 as i32)) as u32))); capable = __nv; __nv };
        } else {
            if ((!(sap_context).is_null()) && ((((wlan_reg_is_6ghz_chan_freq((((*(sap_context)).chan_freq) as u16))) as i32)) != 0)) {
                { let __old = capable; let __nv = (__old | ((((2 as i32)) as u32))); capable = __nv; __nv };
            }
        }
    }
    if wlansap_is_6ghz_included_in_acs_range(sap_context) {
        { let __old = capable; let __nv = (__old | ((((2 as i32)) as u32))); capable = __nv; __nv };
    }
    keymgmt = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    if ((keymgmt) < ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mgmt cipher\0".as_ptr()) as *const u8), ((b"hdd_get_ap_6ghz_capable\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((5 as i32)) as u32));
        return (0 as u32);
    }
    if (((!((*(cfg_psoc_get_values(psoc))).__CFG_CHECK_6GHZ_SECURITY_internal))) && ((((!((keymgmt) != 0))) || ((((keymgmt) & ((4 as i32)))) != 0)))) {
        { let __old = capable; let __nv = (__old | ((((4 as i32)) as u32))); capable = __nv; __nv };
    }
    if (((keymgmt) & ((138609664 as i32)))) != 0 {
        { let __old = capable; let __nv = (__old | ((((4 as i32)) as u32))); capable = __nv; __nv };
    }
    { let __old = capable; let __nv = (__old | ((((1 as i32)) as u32))); capable = __nv; __nv };
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id %d keymgmt 0x%08x capable 0x%x\0".as_ptr()) as *const u8), ((vdev_id) as i32), keymgmt, capable);
    wlansap_context_put(sap_context);
    wlan_objmgr_vdev_release_ref(vdev, (((5 as i32)) as u32));
    return capable;
}

// source line 4926
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_ap_ops(mut dev: *mut net_device) {
    (*(dev)).netdev_ops = (((&raw const (net_ops_struct))) as *const net_device_ops);
}

// source line 4932
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sap_create_ctx(mut link_info: *mut wlan_hdd_link_info) -> bool {
    __qdf_trace_noop((((51 as i32)) as u32), ((b"creating sap context\0".as_ptr()) as *const u8));
    (((*(link_info)).session).ap).sap_context = sap_create_ctx(((link_info) as *mut core::ffi::c_void));
    if !((((*(link_info)).session).ap).sap_context).is_null() {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 4942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sap_destroy_ctx(mut link_info: *mut wlan_hdd_link_info) -> bool {
    let mut sap_ctx: *mut sap_context = (((*(link_info)).session).ap).sap_context;
    if !((((*(link_info)).session).ap).beacon).is_null() {
        __qdf_mem_free((((((*(link_info)).session).ap).beacon) as *mut core::ffi::c_void));
        (((*(link_info)).session).ap).beacon = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    }
    if (!(!(sap_ctx).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"sap context is NULL\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"destroying sap context\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (sap_destroy_ctx(sap_ctx))) {
        return ((0 as i32)) != 0;
    }
    (((*(link_info)).session).ap).sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    return ((1 as i32)) != 0;
}

// source line 4966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sap_destroy_ctx_all(mut hdd_ctx: *mut hdd_context, mut is_ssr: bool) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if is_ssr {
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"destroying all the sap context\0".as_ptr()) as *const u8));
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_sap_destroy_ctx_all\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, (((6 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((6 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_sap_destroy_ctx_all\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), (((6 as i32)) as u32)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((6 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            if (((*(adapter)).device_mode) == ((((1 as i32)) as u32))) {
                {
                    { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                        if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_2; }
                        hdd_sap_destroy_ctx(link_info);
                    }
                }
            }
            hdd_adapter_dev_put_debug(adapter, (((6 as i32)) as u32));
        }
    }
}

// source line 4991
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_indicate_peers_deleted(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc obj is NULL\0".as_ptr()) as *const u8), ((b"hdd_indicate_peers_deleted\0".as_ptr()) as *const u8));
        return;
    }
    link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
    if (((!(!(link_info).is_null()))) || ((__hdd_validate_adapter((*(link_info)).adapter, ((b"hdd_indicate_peers_deleted\0".as_ptr()) as *const u8))) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev or adapter\0".as_ptr()) as *const u8), ((b"hdd_indicate_peers_deleted\0".as_ptr()) as *const u8));
        return;
    }
    hdd_sap_indicate_disconnect_for_sta((*(link_info)).adapter);
}

// source line 5009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_init_ap_mode(mut link_info: *mut wlan_hdd_link_info, mut reinit: bool) -> u32 {
    let mut phostapdBuf: *mut hdd_hostapd_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_hostapd_state);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut ret: i32 = 0 as i32;
    let mut acs_dfs_mode: u32 = 0 as u32;
    let mut enable_sifs_burst: u8 = 0 as u8;
    let mut is_6g_sap_fd_enabled: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error_release_vdev: {
        '__lbl_error_deinit_sap_session: {
            adapter = (*(link_info)).adapter;
            hdd_ctx = (*(adapter)).hdd_ctx;
            status = (((16 as i32)) as u32);
            enable_sifs_burst = (0 as u8);
            is_6g_sap_fd_enabled = ((0 as i32)) != 0;
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"SSR in progress: %d\0".as_ptr()) as *const u8), ((reinit) as i32));
            qdf_atomic_init((((&raw mut (((*(link_info)).session).ap).acs_in_progress)) as *mut atomic_t));
            sap_ctx = hdd_hostapd_init_sap_session(link_info, reinit);
            if (!(!(sap_ctx).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sap_ctx\0".as_ptr()) as *const u8), ((b"hdd_init_ap_mode\0".as_ptr()) as *const u8));
                break '__lbl_error_release_vdev;
            }
            if (!(reinit)) {
                ((((*(link_info)).session).ap).sap_config).chan_freq = ((*(hdd_ctx)).acs_policy).acs_chan_freq;
                acs_dfs_mode = ((*(hdd_ctx)).acs_policy).acs_dfs_mode;
                ((((*(link_info)).session).ap).sap_config).acs_dfs_mode = wlan_hdd_get_dfs_mode(acs_dfs_mode);
            }
            if (((*(adapter)).device_mode) == ((((1 as i32)) as u32))) {
                status = hdd_vdev_configure_rtt_params((*(sap_ctx)).vdev);
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev rtt configure failed\0".as_ptr()) as *const u8), ((b"hdd_init_ap_mode\0".as_ptr()) as *const u8));
                    break '__lbl_error_deinit_sap_session;
                }
            }
            phostapdBuf = (((&raw mut (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).hostapd_state)) as *mut hdd_hostapd_state);
            memset(((phostapdBuf) as *mut core::ffi::c_void), (0 as i32), (176u64));
            status = qdf_event_create((((&raw mut (*(phostapdBuf)).qdf_event)) as *mut qdf_evt));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Hostapd HDD qdf event init failed!!\0".as_ptr()) as *const u8), ((b"hdd_init_ap_mode\0".as_ptr()) as *const u8));
                break '__lbl_error_deinit_sap_session;
            }
            status = qdf_event_create((((&raw mut (*(phostapdBuf)).qdf_stop_bss_event)) as *mut qdf_evt));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Hostapd HDD stop bss event init failed!!\0".as_ptr()) as *const u8), ((b"hdd_init_ap_mode\0".as_ptr()) as *const u8));
                break '__lbl_error_deinit_sap_session;
            }
            status = qdf_event_create((((&raw mut (*(phostapdBuf)).qdf_sta_disassoc_event)) as *mut qdf_evt));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Hostapd HDD sta disassoc event init failed!!\0".as_ptr()) as *const u8), ((b"hdd_init_ap_mode\0".as_ptr()) as *const u8));
                break '__lbl_error_deinit_sap_session;
            }
            status = qdf_event_create((((&raw mut (*(phostapdBuf)).qdf_sta_eap_frm_done_event)) as *mut qdf_evt));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Hostapd HDD sta eap frm done event init failed!!\0".as_ptr()) as *const u8), ((b"hdd_init_ap_mode\0".as_ptr()) as *const u8));
                break '__lbl_error_deinit_sap_session;
            }
            status = ucfg_get_enable_sifs_burst((*(hdd_ctx)).psoc, (((&raw mut (enable_sifs_burst))) as *mut u8));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get sifs burst value, use default\0".as_ptr()) as *const u8), ((b"hdd_init_ap_mode\0".as_ptr()) as *const u8));
            }
            ret = wma_cli_set_command((((*(link_info)).vdev_id) as i32), (48 as i32), ((enable_sifs_burst) as u32), (2 as i32));
            if (((0 as i32)) != (ret)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_pdev_param_burst_enable set failed: %d\0".as_ptr()) as *const u8), ((b"hdd_init_ap_mode\0".as_ptr()) as *const u8), ret);
            }
            vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_init_ap_mode\0".as_ptr()) as *const u8));
            ucfg_mlme_is_6g_sap_fd_enabled((*(hdd_ctx)).psoc, (((&raw mut (is_6g_sap_fd_enabled))) as *mut bool));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"6g sap fd enabled %d\0".as_ptr()) as *const u8), ((is_6g_sap_fd_enabled) as i32));
            if (((((is_6g_sap_fd_enabled) as i32)) != 0) && (!(vdev).is_null())) {
                wlan_vdev_mlme_feat_ext_cap_set(vdev, (2147483648 as u32));
            }
            if !(vdev).is_null() {
                __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_init_ap_mode\0".as_ptr()) as *const u8));
            }
            if (!(reinit)) {
                (((((*(link_info)).session).ap).sap_config).acs_cfg).acs_mode = (0 as u8);
                wlansap_dcs_set_vdev_wlan_interference_mitigation(sap_ctx, ((0 as i32)) != 0);
                wlansap_dcs_set_vdev_starting(sap_ctx, ((0 as i32)) != 0);
                qdf_mem_zero((((((&raw mut ((((*(link_info)).session).ap).sap_config).acs_cfg)) as *mut sap_acs_cfg)) as *mut core::ffi::c_void), (((616u64)) as u32));
                qdf_atomic_init((((&raw mut (((*(link_info)).session).ap).is_ap_suspend)) as *mut atomic_t));
            }
            {
                {
                    __init_work((((&raw mut (*(link_info)).sap_stop_bss_work)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*(link_info)).sap_stop_bss_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(link_info)).sap_stop_bss_work)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*(link_info)).sap_stop_bss_work)) as *mut work_struct))).func = Some(hdd_stop_sap_due_to_invalid_channel);
                }
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
            return status;
        } // label: error_deinit_sap_session
        hdd_hostapd_deinit_sap_session(link_info);
    } // label: error_release_vdev
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 5127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_deinit_ap_mode(mut link_info: *mut wlan_hdd_link_info) {
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(adapter)).dev)).name)) as *mut u8));
    ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        hdd_wmm_adapter_close(adapter);
        clear_bit((((1 as i32)) as i64), (((((&raw mut (*(adapter)).event_flags)) as *mut u64)) as *mut u64));
    }
    qdf_atomic_set((((&raw mut (*(ap_ctx)).acs_in_progress)) as *mut atomic_t), (0 as i32));
    if (qdf_atomic_read((((&raw mut (*(ap_ctx)).ch_switch_in_progress)) as *mut atomic_t))) != 0 {
        qdf_atomic_set((((&raw mut (*(ap_ctx)).ch_switch_in_progress)) as *mut atomic_t), (0 as i32));
        policy_mgr_set_chan_switch_complete_evt((*((*(adapter)).hdd_ctx)).psoc);
        wlan_hdd_set_roaming_state(link_info, (((8 as i32)) as u32), ((1 as i32)) != 0);
    }
    qdf_atomic_set((((&raw mut (*(ap_ctx)).is_ap_suspend)) as *mut atomic_t), (0 as i32));
    if (hdd_hostapd_deinit_sap_session(link_info)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed:hdd_hostapd_deinit_sap_session\0".as_ptr()) as *const u8), ((b"hdd_deinit_ap_mode\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 5171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_wlan_create_ap_dev(mut hdd_ctx: *mut hdd_context, mut mac_addr: *mut u8, mut name_assign_type: u8, mut iface_name: *mut u8) -> *mut hdd_adapter {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"iface_name = %s\0".as_ptr()) as *const u8), iface_name);
    dev = alloc_netdev_mqs((((71480u64)) as i32), ((iface_name) as *const u8), name_assign_type, Some(ether_setup), (((17 as i32)) as u32), (((5 as i32)) as u32));
    if (!(!(dev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    ether_setup(dev);
    qdf_mem_zero(((adapter) as *mut core::ffi::c_void), (((71480u64)) as u32));
    (*(adapter)).dev = dev;
    (*(adapter)).deflink = (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info);
    (*(adapter)).hdd_ctx = hdd_ctx;
    (*(adapter)).magic = (((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32);
    qdf_atomic_set_bit((0 as i32), (((((&raw mut (*(adapter)).active_links)) as *mut u64)) as *mut u64));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"dev = %pK, adapter = %pK, concurrency_mode=0x%x\0".as_ptr()) as *const u8), dev, adapter, ((policy_mgr_get_concurrency_mode((*(hdd_ctx)).psoc)) as i32));
    sized_strscpy((((&raw mut (*(dev)).name)) as *mut u8), ((iface_name) as *const u8), (((16 as i32)) as u64));
    hdd_set_ap_ops(dev);
    (*(dev)).watchdog_timeo = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i32);
    (*(dev)).mtu = (((1500 as i32)) as u32);
    (*(dev)).tx_queue_len = (((3000 as i32)) as u32);
    qdf_net_update_net_device_dev_addr(dev, ((mac_addr) as *const core::ffi::c_void), (6u64));
    qdf_mem_copy((((((&raw mut ((*(adapter)).mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6u64)) as u32));
    hdd_update_dynamic_tsf_sync(adapter);
    hdd_dev_setup_destructor(dev);
    (*(dev)).ieee80211_ptr = (((&raw mut (*(adapter)).wdev)) as *mut wireless_dev);
    ((*(adapter)).wdev).wiphy = (*(hdd_ctx)).wiphy;
    ((*(adapter)).wdev).netdev = dev;
    ((*(dev)).dev).parent = (*(hdd_ctx)).parent_dev;
    {
        spinlock_check((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock));
        (*((((&raw mut (*(adapter)).pause_map_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    (*(adapter)).start_time = { let __lp = ((&raw mut (*(adapter)).last_time)) as *mut u64; let __v: u64 = qdf_system_ticks(); *__lp = __v; __v };
    qdf_atomic_init((((&raw mut (((*((*(adapter)).deflink)).session).ap).ch_switch_in_progress)) as *mut atomic_t));
    return adapter;
}

// source line 5240
unsafe extern "C" fn wlan_hdd_rate_is_11g(mut rate: u8) -> bool {
    static gRateArray: [u8; 8] = unsafe { { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (((12 as i32)) as u8);
__init[1] = (((18 as i32)) as u8);
__init[2] = (((24 as i32)) as u8);
__init[3] = (((36 as i32)) as u8);
__init[4] = (((48 as i32)) as u8);
__init[5] = (((72 as i32)) as u8);
__init[6] = (((96 as i32)) as u8);
__init[7] = (((108 as i32)) as u8);
__init } };
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if ((((rate) as i32)) == ((((*((((&raw const (gRateArray))) as *const u8)).wrapping_offset((i) as isize))) as i32))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 5260
unsafe extern "C" fn wlan_hdd_get_sap_obss(mut link_info: *mut wlan_hdd_link_info) -> bool {
    let mut ret: u32 = 0 as u32;
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ht_cap_ie: [u8; 58] = core::mem::zeroed::<[u8; 58]>();
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut dot11_ht_cap_ie: sDot11fIEHTCaps = { let mut __init: sDot11fIEHTCaps = core::mem::zeroed();
__init.present = (0 as u8);
__init };
    let mut beacon: *mut hdd_beacon_data = (((*(link_info)).session).ap).beacon;
    mac_handle = hdd_adapter_get_mac_handle((*(link_info)).adapter);
    if (!(!(mac_handle).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"NULL MAC context\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    ie = wlan_get_ie_ptr_from_eid((((45 as i32)) as u8), (((*(beacon)).tail) as *const u8), (*(beacon)).tail_len);
    if ((((!(ie).is_null()) && (((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0))) && ((((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)) <= ((58 as i32))))) {
        qdf_mem_copy((((((&raw mut (ht_cap_ie))) as *mut u8)) as *mut core::ffi::c_void), ((((((ie).wrapping_offset(((2 as i32)) as isize))) as *const u8)) as *const core::ffi::c_void), (((*(ie).wrapping_offset(((1 as i32)) as isize))) as u32));
        ret = dot11f_unpack_ie_ht_caps(((MAC_CONTEXT(mac_handle)) as *mut core::ffi::c_void), (((&raw mut (ht_cap_ie))) as *mut u8), (*(ie).wrapping_offset(((1 as i32)) as isize)), (((&raw mut (dot11_ht_cap_ie))) as *mut sDot11fIEHTCaps), ((0 as i32)) != 0);
        if (((ret) & ((((268435456 as i32)) as u32)))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unpack failed, ret: 0x%x\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_sap_obss\0".as_ptr()) as *const u8), ret);
            return ((0 as i32)) != 0;
        }
        return (sDot11fIEHTCaps::__bf_get_supportedChannelWidthSet((((&raw mut (dot11_ht_cap_ie))) as *const sDot11fIEHTCaps))) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 5298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_set_channel(mut link_info: *mut wlan_hdd_link_info, mut wiphy: *mut wiphy, mut dev: *mut net_device, mut chandef: *mut cfg80211_chan_def, mut channel_type: u32) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut num_ch: u32 = (0 as u32);
    let mut channel_seg2: i32 = (0 as i32);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: i32 = 0 as i32;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut sme_config: *mut sme_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_config_params);
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    if (!(!(dev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Called with dev = NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_channel\0".as_ptr()) as *const u8));
        return ((19 as i32)).wrapping_neg();
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((38 as i32)) as u16), (*(link_info)).vdev_id, channel_type);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Dev_mode %s(%d) freq %d, ch_bw %d ccfs1 %d ccfs2 %d\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode, (*((*(chandef)).chan)).center_freq, (*(chandef)).width, (*(chandef)).center_freq1, (*(chandef)).center_freq2);
    hdd_ctx = (*(adapter)).hdd_ctx;
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_set_channel\0".as_ptr()) as *const u8));
    if (status) != 0 {
        return status;
    }
    mac_handle = (*(hdd_ctx)).mac_handle;
    if ((((wlan_reg_min_chan_freq()) > ((*((*(chandef)).chan)).center_freq))) || (((wlan_reg_max_chan_freq()) < ((*((*(chandef)).chan)).center_freq)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel: %d is outside valid freq range\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_channel\0".as_ptr()) as *const u8), (*((*(chandef)).chan)).center_freq);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((4 as i32)) as u32)) == ((*(chandef)).width)) {
        if ((((wlan_reg_min_chan_freq()) > ((*(chandef)).center_freq2))) || (((wlan_reg_max_chan_freq()) < ((*(chandef)).center_freq2)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: center_freq2: %d is outside valid freq range\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_channel\0".as_ptr()) as *const u8), (*(chandef)).center_freq2);
            return ((22 as i32)).wrapping_neg();
        }
        channel_seg2 = ieee80211_frequency_to_channel((((*(chandef)).center_freq2) as i32));
    }
    num_ch = (((100 as i32)) as u32);
    if (((0 as u32)) != (wlan_hdd_validate_operation_channel(hdd_ctx, (*((*(chandef)).chan)).center_freq))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid freq: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_channel\0".as_ptr()) as *const u8), (*((*(chandef)).chan)).center_freq);
        return ((22 as i32)).wrapping_neg();
    }
    ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    sap_config = (((&raw mut (*(ap_ctx)).sap_config)) as *mut sap_config);
    (*(sap_config)).chan_freq = (*((*(chandef)).chan)).center_freq;
    if (((((4 as i32)) as u32)) == ((*(chandef)).width)) {
        ((*(sap_config)).ch_params).center_freq_seg1 = ((channel_seg2) as u8);
        ((*(sap_config)).ch_params).center_freq_seg0 = ((ieee80211_frequency_to_channel((((*(chandef)).center_freq1) as i32))) as u8);
    } else {
        ((*(sap_config)).ch_params).mhz_freq_seg1 = (*(chandef)).center_freq1;
        ((*(sap_config)).ch_params).center_freq_seg0 = (0 as u8);
    }
    if (((((1 as i32)) as u32)) == ((*(adapter)).device_mode)) {
        (*(sap_config)).chan_freq = (*((*(chandef)).chan)).center_freq;
        ((*(sap_config)).ch_params).center_freq_seg1 = ((channel_seg2) as u8);
        sme_config = ((__qdf_mem_malloc((1252u64), ((b"wlan_hdd_set_channel\0".as_ptr()) as *const u8), (((5383 as i32)) as u32))) as *mut sme_config_params);
        if (!(!(sme_config).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        sme_get_config_param(mac_handle, sme_config);
        match ((channel_type) as i128) {
            1 | 0 => '__kf_sw_1: {
                ((*(sme_config)).csr_config).obssEnabled = ((0 as i32)) != 0;
                (*(sap_config)).sec_ch_freq = (0 as u32);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                (*(sap_config)).sec_ch_freq = (((*(sap_config)).chan_freq).wrapping_sub((((20 as i32)) as u32)));
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                (*(sap_config)).sec_ch_freq = (((*(sap_config)).chan_freq).wrapping_add((((20 as i32)) as u32)));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error!!! Invalid HT20/40 mode !\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_channel\0".as_ptr()) as *const u8));
                __qdf_mem_free(((sme_config) as *mut core::ffi::c_void));
                return ((22 as i32)).wrapping_neg();
            },
        }
        ((*(sme_config)).csr_config).obssEnabled = wlan_hdd_get_sap_obss(link_info);
        sme_update_config(mac_handle, sme_config);
        __qdf_mem_free(((sme_config) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 5429
unsafe extern "C" fn wlan_hdd_check_11gmode(mut ie: *const u8, mut require_ht: *mut u8, mut require_vht: *mut u8, mut pCheckRatesfor11g: *mut u8, mut pSapHw_mode: *mut u32) {
    let mut i: u8 = 0 as u8;
    let mut num_rates: u8 = (*(ie).wrapping_offset(((0 as i32)) as isize));
    { let __old = ie; let __nv = __old.wrapping_offset(((1 as i32)) as isize); ie = __nv; __nv };
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_rates) as i32)))) { break '__kf_loop_1; }
            if ((((((*(pCheckRatesfor11g))) as i32)) != 0) && ((((1 as i32)) == (((wlan_hdd_rate_is_11g((((((((*(ie).wrapping_offset((i) as isize))) as i32)) & ((127 as i32)))) as u8))) as i32))))) {
                (*(pSapHw_mode)) = (((8 as i32)) as u32);
                if ((((((*(ie).wrapping_offset((i) as isize))) as i32)) & ((128 as i32)))) != 0 {
                    (*(pSapHw_mode)) = (((32 as i32)) as u32);
                    (*(pCheckRatesfor11g)) = (0 as u8);
                }
            } else {
                if (((255 as i32)) == ((((*(ie).wrapping_offset((i) as isize))) as i32))) {
                    (*(require_ht)) = (((1 as i32)) as u8);
                } else {
                    if (((254 as i32)) == ((((*(ie).wrapping_offset((i) as isize))) as i32))) {
                        (*(require_vht)) = (((1 as i32)) as u8);
                    }
                }
            }
        }
    }
}

// source line 5468
unsafe extern "C" fn wlan_hdd_check_h2e(mut rs: *const sSirMacRateSet, mut require_h2e: *mut bool) {
    let mut i: u8 = 0 as u8;
    if (((!(!(rs).is_null()))) || ((!(!(require_h2e).is_null())))) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((core::ptr::read_unaligned(((&raw const (*(rs)).numRates)) as *const u8)) as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw const (*(rs)).rate)) as *const u8)).wrapping_offset((i) as isize))) as i32)) == ((251 as i32))) {
                (*(require_h2e)) = ((1 as i32)) != 0;
            }
        }
    }
}

// source line 5493
unsafe extern "C" fn wlan_hdd_add_extn_ie(mut link_info: *mut wlan_hdd_link_info, mut genie: *mut u8, mut total_ielen: *mut u16, mut oui: *mut u8, mut oui_size: u8) -> i32 {
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ielen: u16 = (0 as u16);
    let mut beacon: *mut hdd_beacon_data = (((*(link_info)).session).ap).beacon;
    ie = wlan_get_ext_ie_ptr_from_ext_id(((oui) as *const u8), oui_size, (((*(beacon)).tail) as *const u8), (((*(beacon)).tail_len) as u16));
    if !(ie).is_null() {
        ielen = (((((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16);
        if (((((((*(total_ielen))) as i32)).wrapping_add(((ielen) as i32)))) <= ((512 as i32))) {
            qdf_mem_copy(((((((genie).wrapping_offset(((*(total_ielen))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((ie) as *const core::ffi::c_void), ((ielen) as u32));
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: **Ie Length is too big***\0".as_ptr()) as *const u8), ((b"wlan_hdd_add_extn_ie\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        { let __lp = (total_ielen) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((((ielen) as i32)) as u16)); *__lp = __nv; __nv };
    }
    return (0 as i32);
}

// source line 5526
unsafe extern "C" fn wlan_hdd_add_hostapd_conf_vsie(mut link_info: *mut wlan_hdd_link_info, mut genie: *mut u8, mut total_ielen: *mut u16) {
    let mut beacon: *mut hdd_beacon_data = (((*(link_info)).session).ap).beacon;
    let mut left: i32 = (*(beacon)).tail_len;
    let mut ptr: *mut u8 = (*(beacon)).tail;
    let mut elem_id: u8 = 0 as u8;
    let mut elem_len: u8 = 0 as u8;
    let mut ielen: u16 = (0 as u16);
    let mut skip_ie: bool = false;
    if (((!(!(ptr).is_null()))) || ((((0 as i32)) == (left)))) {
        return;
    }
    '__kf_loop_1: while ((left) >= ((2 as i32))) {
        elem_id = (*(ptr).wrapping_offset(((0 as i32)) as isize));
        elem_len = (*(ptr).wrapping_offset(((1 as i32)) as isize));
        { let __old = left; let __nv = __old.wrapping_sub((2 as i32)); left = __nv; __nv };
        if ((((elem_len) as i32)) > (left)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: **Invalid IEs eid: %d elem_len: %d left: %d**\0".as_ptr()) as *const u8), ((b"wlan_hdd_add_hostapd_conf_vsie\0".as_ptr()) as *const u8), ((elem_id) as i32), ((elem_len) as i32), left);
            return;
        }
        if (((221 as i32)) == (((elem_id) as i32))) {
            if ((((((elem_len) as i32)) >= ((4 as i32)))) && ((((((((!((qdf_mem_cmp(((((((ptr).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"\x00P\x00\x01\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0))) || ((!((qdf_mem_cmp(((((((ptr).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"\x00P\x00\x00\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0))))) || ((!((qdf_mem_cmp(((((((ptr).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"\x00P\xef\xbf\xbd\x02\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0))))) || ((!((qdf_mem_cmp(((((((ptr).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"\x00P\xef\xbf\xbd\x01\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)))))) {
                skip_ie = ((1 as i32)) != 0;
            } else {
                skip_ie = ((0 as i32)) != 0;
            }
            if (!(skip_ie)) {
                ielen = (((((((*(ptr).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16);
                if (((((((*(total_ielen))) as i32)).wrapping_add(((ielen) as i32)))) <= ((512 as i32))) {
                    qdf_mem_copy(((((((genie).wrapping_offset(((*(total_ielen))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((ptr) as *const core::ffi::c_void), ((ielen) as u32));
                    { let __lp = (total_ielen) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((((ielen) as i32)) as u16)); *__lp = __nv; __nv };
                } else {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: IE Length is too big IEs eid: %d elem_len: %d total_ie_lent: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_add_hostapd_conf_vsie\0".as_ptr()) as *const u8), ((elem_id) as i32), ((elem_len) as i32), (((*(total_ielen))) as i32));
                }
            }
        }
        { let __old = left; let __nv = __old.wrapping_sub(((elem_len) as i32)); left = __nv; __nv };
        { let __old = ptr; let __nv = __old.wrapping_offset((((((elem_len) as i32)).wrapping_add((2 as i32)))) as isize); ptr = __nv; __nv };
    }
}

// source line 5594
unsafe extern "C" fn wlan_hdd_add_extra_ie(mut link_info: *mut wlan_hdd_link_info, mut genie: *mut u8, mut total_ielen: *mut u16, mut temp_ie_id: u8) {
    let mut beacon: *mut hdd_beacon_data = (((*(link_info)).session).ap).beacon;
    let mut left: i32 = (*(beacon)).tail_len;
    let mut ptr: *mut u8 = (*(beacon)).tail;
    let mut elem_id: u8 = 0 as u8;
    let mut elem_len: u8 = 0 as u8;
    let mut ielen: u16 = (0 as u16);
    if (((!(!(ptr).is_null()))) || ((((0 as i32)) == (left)))) {
        return;
    }
    '__kf_loop_1: while ((left) >= ((2 as i32))) {
        elem_id = (*(ptr).wrapping_offset(((0 as i32)) as isize));
        elem_len = (*(ptr).wrapping_offset(((1 as i32)) as isize));
        { let __old = left; let __nv = __old.wrapping_sub((2 as i32)); left = __nv; __nv };
        if ((((elem_len) as i32)) > (left)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: **Invalid IEs eid: %d elem_len: %d left: %d**\0".as_ptr()) as *const u8), ((b"wlan_hdd_add_extra_ie\0".as_ptr()) as *const u8), ((elem_id) as i32), ((elem_len) as i32), left);
            return;
        }
        if ((((temp_ie_id) as i32)) == (((elem_id) as i32))) {
            ielen = (((((((*(ptr).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16);
            if (((((((*(total_ielen))) as i32)).wrapping_add(((ielen) as i32)))) <= ((512 as i32))) {
                qdf_mem_copy(((((((genie).wrapping_offset(((*(total_ielen))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((ptr) as *const core::ffi::c_void), ((ielen) as u32));
                { let __lp = (total_ielen) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((((ielen) as i32)) as u16)); *__lp = __nv; __nv };
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: IE Length is too big IEs eid: %d elem_len: %d total_ie_len: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_add_extra_ie\0".as_ptr()) as *const u8), ((elem_id) as i32), ((elem_len) as i32), (((*(total_ielen))) as i32));
            }
        }
        { let __old = left; let __nv = __old.wrapping_sub(((elem_len) as i32)); left = __nv; __nv };
        { let __old = ptr; let __nv = __old.wrapping_offset((((((elem_len) as i32)).wrapping_add((2 as i32)))) as isize); ptr = __nv; __nv };
    }
}

// source line 5643
unsafe extern "C" fn wlan_hdd_cfg80211_alloc_new_beacon(mut link_info: *mut wlan_hdd_link_info, mut out_beacon: *mut *mut hdd_beacon_data, mut params: *mut cfg80211_beacon_data, mut dtim_period: i32) -> i32 {
    let mut size: i32 = 0 as i32;
    let mut beacon: *mut hdd_beacon_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    let mut old: *mut hdd_beacon_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    let mut head_len: i32 = 0 as i32;
    let mut tail_len: i32 = 0 as i32;
    let mut proberesp_ies_len: i32 = 0 as i32;
    let mut assocresp_ies_len: i32 = 0 as i32;
    let mut head: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut tail: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut proberesp_ies: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut assocresp_ies: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if ((!((*(params)).head).is_null()) && ((!(((*(params)).head_len) != 0)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: head_len is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_alloc_new_beacon\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    old = (((*(link_info)).session).ap).beacon;
    if (((!(!((*(params)).head).is_null()))) && ((!(!(old).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: session: %d old and new heads points to NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_alloc_new_beacon\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    if !((*(params)).head).is_null() {
        head_len = (((*(params)).head_len) as i32);
        head = (*(params)).head;
    } else {
        head_len = (*(old)).head_len;
        head = (((*(old)).head) as *const u8);
    }
    if ((!((*(params)).tail).is_null()) || ((!(!(old).is_null())))) {
        tail_len = (((*(params)).tail_len) as i32);
        tail = (*(params)).tail;
    } else {
        tail_len = (*(old)).tail_len;
        tail = (((*(old)).tail) as *const u8);
    }
    if ((!((*(params)).proberesp_ies).is_null()) || ((!(!(old).is_null())))) {
        proberesp_ies_len = (((*(params)).proberesp_ies_len) as i32);
        proberesp_ies = (*(params)).proberesp_ies;
    } else {
        proberesp_ies_len = (*(old)).proberesp_ies_len;
        proberesp_ies = (((*(old)).proberesp_ies) as *const u8);
    }
    if ((!((*(params)).assocresp_ies).is_null()) || ((!(!(old).is_null())))) {
        assocresp_ies_len = (((*(params)).assocresp_ies_len) as i32);
        assocresp_ies = (*(params)).assocresp_ies;
    } else {
        assocresp_ies_len = (*(old)).assocresp_ies_len;
        assocresp_ies = (((*(old)).assocresp_ies) as *const u8);
    }
    size = (((((((((((56u64)).wrapping_add(((head_len) as u64)))).wrapping_add(((tail_len) as u64)))).wrapping_add(((proberesp_ies_len) as u64)))).wrapping_add(((assocresp_ies_len) as u64)))) as i32);
    beacon = ((__qdf_mem_malloc(((size) as u64), ((b"wlan_hdd_cfg80211_alloc_new_beacon\0".as_ptr()) as *const u8), (((5702 as i32)) as u32))) as *mut hdd_beacon_data);
    if (!(!(beacon).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (dtim_period) != 0 {
        (*(beacon)).dtim_period = dtim_period;
    } else {
        if !(old).is_null() {
            (*(beacon)).dtim_period = (*(old)).dtim_period;
        }
    }
    (*(beacon)).head = (((beacon) as *mut u8)).wrapping_offset(((56u64)) as isize);
    (*(beacon)).tail = ((*(beacon)).head).wrapping_offset((head_len) as isize);
    (*(beacon)).proberesp_ies = ((*(beacon)).tail).wrapping_offset((tail_len) as isize);
    (*(beacon)).assocresp_ies = ((*(beacon)).proberesp_ies).wrapping_offset((proberesp_ies_len) as isize);
    (*(beacon)).head_len = head_len;
    (*(beacon)).tail_len = tail_len;
    (*(beacon)).proberesp_ies_len = proberesp_ies_len;
    (*(beacon)).assocresp_ies_len = assocresp_ies_len;
    if ((!(head).is_null()) && ((head_len) != 0)) {
        memcpy((((*(beacon)).head) as *mut core::ffi::c_void), ((head) as *const core::ffi::c_void), ((head_len) as u64));
    }
    if ((!(tail).is_null()) && ((tail_len) != 0)) {
        memcpy((((*(beacon)).tail) as *mut core::ffi::c_void), ((tail) as *const core::ffi::c_void), ((tail_len) as u64));
    }
    if ((!(proberesp_ies).is_null()) && ((proberesp_ies_len) != 0)) {
        memcpy((((*(beacon)).proberesp_ies) as *mut core::ffi::c_void), ((proberesp_ies) as *const core::ffi::c_void), ((proberesp_ies_len) as u64));
    }
    if ((!(assocresp_ies).is_null()) && ((assocresp_ies_len) != 0)) {
        memcpy((((*(beacon)).assocresp_ies) as *mut core::ffi::c_void), ((assocresp_ies) as *const core::ffi::c_void), ((assocresp_ies_len) as u64));
    }
    (*(out_beacon)) = beacon;
    (((*(link_info)).session).ap).beacon = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    __qdf_mem_free(((old) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 5743
unsafe extern "C" fn wlan_hdd_add_sap_obss_scan_ie(mut link_info: *mut wlan_hdd_link_info, mut ie_buf: *mut u8, mut ie_len: *mut u16) {
    if (((((((1 as i32)) as u32)) != ((*((*(link_info)).adapter)).device_mode))) || ((!(wlan_hdd_get_sap_obss(link_info))))) {
        return;
    }
    wlan_hdd_add_extra_ie(link_info, ie_buf, ie_len, (((74 as i32)) as u8));
}

// source line 5771
unsafe extern "C" fn hdd_update_11ax_apies(mut link_info: *mut wlan_hdd_link_info, mut genie: *mut u8, mut total_ielen: *mut u16) -> i32 {
    if (wlan_hdd_add_extn_ie(link_info, genie, total_ielen, ((b"#\0".as_ptr()) as *mut u8), (((1 as i32)) as u8))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Adding HE Cap ie failed\0".as_ptr()) as *const u8), ((b"hdd_update_11ax_apies\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_hdd_add_extn_ie(link_info, genie, total_ielen, ((b"$\0".as_ptr()) as *mut u8), (((1 as i32)) as u8))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Adding HE Op ie failed\0".as_ptr()) as *const u8), ((b"hdd_update_11ax_apies\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5797
unsafe extern "C" fn hdd_update_11be_apies(mut link_info: *mut wlan_hdd_link_info, mut genie: *mut u8, mut total_ielen: *mut u16) -> i32 {
    if (wlan_hdd_add_extn_ie(link_info, genie, total_ielen, ((b"j\0".as_ptr()) as *mut u8), (((1 as i32)) as u8))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Adding EHT Cap IE failed\0".as_ptr()) as *const u8), ((b"hdd_update_11be_apies\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_hdd_add_extn_ie(link_info, genie, total_ielen, ((b"l\0".as_ptr()) as *mut u8), (((1 as i32)) as u8))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Adding EHT Op IE failed\0".as_ptr()) as *const u8), ((b"hdd_update_11be_apies\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_update_apies(mut link_info: *mut wlan_hdd_link_info) -> i32 {
    let mut genie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut total_ielen: u16 = 0 as u16;
    let mut ret: i32 = 0 as i32;
    let mut config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut update_ie: sSirUpdateIE = core::mem::zeroed::<sSirUpdateIE>();
    let mut beacon: *mut hdd_beacon_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    let mut proberesp_ies_len: u16 = 0 as u16;
    let mut proberesp_ies: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    '__lbl_done: {
        total_ielen = (0 as u16);
        ret = (0 as i32);
        beacon = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
        proberesp_ies = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        adapter = (*(link_info)).adapter;
        config = (((&raw mut (((*(link_info)).session).ap).sap_config)) as *mut sap_config);
        beacon = (((*(link_info)).session).ap).beacon;
        if (!(!(beacon).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Beacon is NULL !\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_update_apies\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mac_handle = hdd_adapter_get_mac_handle(adapter);
        if (!(!(mac_handle).is_null())) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"NULL MAC context\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        genie = ((__qdf_mem_malloc((((512 as i32)) as u64), ((b"wlan_hdd_cfg80211_update_apies\0".as_ptr()) as *const u8), (((5849 as i32)) as u32))) as *mut u8);
        if (!(!(genie).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        wlan_hdd_add_extra_ie(link_info, genie, (((&raw mut (total_ielen))) as *mut u16), (((127 as i32)) as u8));
        wlan_hdd_add_extra_ie(link_info, genie, (((&raw mut (total_ielen))) as *mut u16), (((107 as i32)) as u8));
        wlan_hdd_add_extra_ie(link_info, genie, (((&raw mut (total_ielen))) as *mut u16), (((108 as i32)) as u8));
        wlan_hdd_add_extra_ie(link_info, genie, (((&raw mut (total_ielen))) as *mut u16), (((244 as i32)) as u8));
        wlan_hdd_add_extra_ie(link_info, genie, (((&raw mut (total_ielen))) as *mut u16), (((54 as i32)) as u8));
        if (((((1 as i32)) as u32)) == ((*(adapter)).device_mode)) {
            wlan_hdd_add_extra_ie(link_info, genie, (((&raw mut (total_ielen))) as *mut u16), (((68 as i32)) as u8));
        }
        wlan_hdd_add_extra_ie(link_info, genie, (((&raw mut (total_ielen))) as *mut u16), (((70 as i32)) as u8));
        wlan_hdd_add_hostapd_conf_vsie(link_info, genie, (((&raw mut (total_ielen))) as *mut u16));
        ret = hdd_update_11ax_apies(link_info, genie, (((&raw mut (total_ielen))) as *mut u16));
        if (ret) != 0 {
            break '__lbl_done;
        }
        ret = hdd_update_11be_apies(link_info, genie, (((&raw mut (total_ielen))) as *mut u16));
        if (ret) != 0 {
            break '__lbl_done;
        }
        wlan_hdd_add_sap_obss_scan_ie(link_info, genie, (((&raw mut (total_ielen))) as *mut u16));
        if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) && ((((wlan_vdev_mlme_is_mlo_vdev((*((*(adapter)).deflink)).vdev)) as i32)) != 0)) {
            qdf_mem_copy((((((&raw mut (update_ie).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        } else {
            qdf_mem_copy((((((&raw mut (update_ie).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(adapter)).mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        }
        (update_ie).vdev_id = (((*(link_info)).vdev_id) as u16);
        proberesp_ies = ((__qdf_mem_malloc((((((*(beacon)).proberesp_ies_len).wrapping_add((512 as i32)))) as u64), ((b"wlan_hdd_cfg80211_update_apies\0".as_ptr()) as *const u8), (((5900 as i32)) as u32))) as *mut u8);
        if (!(!(proberesp_ies).is_null())) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        qdf_mem_copy(((proberesp_ies) as *mut core::ffi::c_void), (((*(beacon)).proberesp_ies) as *const core::ffi::c_void), (((*(beacon)).proberesp_ies_len) as u32));
        proberesp_ies_len = (((*(beacon)).proberesp_ies_len) as u16);
        wlan_hdd_add_sap_obss_scan_ie(link_info, proberesp_ies, (((&raw mut (proberesp_ies_len))) as *mut u16));
        wlan_hdd_add_extra_ie(link_info, proberesp_ies, (((&raw mut (proberesp_ies_len))) as *mut u16), (((244 as i32)) as u8));
        wlan_hdd_add_extra_ie(link_info, proberesp_ies, (((&raw mut (proberesp_ies_len))) as *mut u16), (((54 as i32)) as u8));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (update_ie).ieBufferlength = proberesp_ies_len;
            (update_ie).pAdditionIEBuffer = proberesp_ies;
            (update_ie).append = ((0 as i32)) != 0;
            (update_ie).notify = ((0 as i32)) != 0;
            if ((sme_update_add_ie(mac_handle, (((&raw mut (update_ie))) as *mut sSirUpdateIE), (((2 as i32)) as u32))) == ((((16 as i32)) as u32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not pass on PROBE_RESP add Ie data\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_update_apies\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_done;
            }
            wlansap_reset_sap_config_add_ie(config, (((2 as i32)) as u32));
        } else {
            wlansap_update_sap_config_add_ie(config, ((proberesp_ies) as *const u8), proberesp_ies_len, (((2 as i32)) as u32));
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (update_ie).ieBufferlength = (((*(beacon)).assocresp_ies_len) as u16);
            (update_ie).pAdditionIEBuffer = (*(beacon)).assocresp_ies;
            (update_ie).append = ((0 as i32)) != 0;
            (update_ie).notify = ((0 as i32)) != 0;
            if ((sme_update_add_ie(mac_handle, (((&raw mut (update_ie))) as *mut sSirUpdateIE), (((3 as i32)) as u32))) == ((((16 as i32)) as u32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not pass on Add Ie Assoc Response data\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_update_apies\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_done;
            }
            wlansap_reset_sap_config_add_ie(config, (((3 as i32)) as u32));
        } else {
            wlansap_update_sap_config_add_ie(config, (((*(beacon)).assocresp_ies) as *const u8), (((*(beacon)).assocresp_ies_len) as u16), (((3 as i32)) as u32));
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (update_ie).ieBufferlength = total_ielen;
            (update_ie).pAdditionIEBuffer = genie;
            (update_ie).append = ((0 as i32)) != 0;
            (update_ie).notify = ((1 as i32)) != 0;
            if ((sme_update_add_ie(mac_handle, (((&raw mut (update_ie))) as *mut sSirUpdateIE), (((1 as i32)) as u32))) == ((((16 as i32)) as u32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not pass on Add Ie probe beacon data\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_update_apies\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_done;
            }
            wlansap_reset_sap_config_add_ie(config, (((1 as i32)) as u32));
        } else {
            wlansap_update_sap_config_add_ie(config, ((genie) as *const u8), total_ielen, (((1 as i32)) as u32));
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (update_ie).ieBufferlength = (((*(beacon)).tail_len) as u16);
            (update_ie).pAdditionIEBuffer = (*(beacon)).tail;
            (update_ie).append = ((0 as i32)) != 0;
            (update_ie).notify = ((0 as i32)) != 0;
            if ((sme_update_add_ie(mac_handle, (((&raw mut (update_ie))) as *mut sSirUpdateIE), (((4 as i32)) as u32))) == ((((16 as i32)) as u32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not pass on Add Ie Assoc Response data\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_update_apies\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_done;
            }
        }
    } // label: done
    __qdf_mem_free(((genie) as *mut core::ffi::c_void));
    __qdf_mem_free(((proberesp_ies) as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 6004
unsafe extern "C" fn wlan_hdd_set_sap_hwmode(mut link_info: *mut wlan_hdd_link_info) {
    let mut config: *mut sap_config = (((&raw mut (((*(link_info)).session).ap).sap_config)) as *mut sap_config);
    let mut beacon: *mut hdd_beacon_data = (((*(link_info)).session).ap).beacon;
    let mut mgmt_frame: *mut ieee80211_mgmt = (((*(beacon)).head) as *mut ieee80211_mgmt);
    let mut checkRatesfor11g: u8 = (((1 as i32)) as u8);
    let mut require_ht: u8 = (0 as u8);
    let mut require_vht: u8 = (0 as u8);
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut size: i64 = 0 as i64;
    (*(config)).SapHw_mode = (((4 as i32)) as u32);
    size = (((((((((*(beacon)).head_len) as u64)).wrapping_sub((12u64)))).wrapping_sub((24 as u64)))) as i64);
    if ((size) <= ((0 as i64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length: %zu\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_sap_hwmode\0".as_ptr()) as *const u8), size);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    ie = wlan_get_ie_ptr_from_eid((((1 as i32)) as u8), (((((((((&raw mut (*(((&raw mut (*(((&raw mut (*(mgmt_frame)).u)) as *mut __anon_rec_917472d50c86)).beacon)) as *mut __anon_rec_63ac52469803)).variable)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8), ((size) as i32));
    if !(ie).is_null() {
        { let __old = ie; let __nv = __old.wrapping_offset(((1 as i32)) as isize); ie = __nv; __nv };
        wlan_hdd_check_11gmode(ie, (((&raw mut (require_ht))) as *mut u8), (((&raw mut (require_vht))) as *mut u8), (((&raw mut (checkRatesfor11g))) as *mut u8), (((&raw mut (*(config)).SapHw_mode)) as *mut u32));
    }
    ie = wlan_get_ie_ptr_from_eid((((50 as i32)) as u8), (((*(beacon)).tail) as *const u8), (*(beacon)).tail_len);
    if !(ie).is_null() {
        { let __old = ie; let __nv = __old.wrapping_offset(((1 as i32)) as isize); ie = __nv; __nv };
        wlan_hdd_check_11gmode(ie, (((&raw mut (require_ht))) as *mut u8), (((&raw mut (require_vht))) as *mut u8), (((&raw mut (checkRatesfor11g))) as *mut u8), (((&raw mut (*(config)).SapHw_mode)) as *mut u32));
    }
    if wlan_reg_is_5ghz_ch_freq((*(config)).chan_freq) {
        (*(config)).SapHw_mode = (((2 as i32)) as u32);
    }
    ie = wlan_get_ie_ptr_from_eid((((45 as i32)) as u8), (((*(beacon)).tail) as *const u8), (*(beacon)).tail_len);
    if !(ie).is_null() {
        (*(config)).SapHw_mode = (((16 as i32)) as u32);
        if (require_ht) != 0 {
            (*(config)).SapHw_mode = (((64 as i32)) as u32);
        }
    }
    ie = wlan_get_ie_ptr_from_eid((((191 as i32)) as u8), (((*(beacon)).tail) as *const u8), (*(beacon)).tail_len);
    if !(ie).is_null() {
        (*(config)).SapHw_mode = (((256 as i32)) as u32);
        if (require_vht) != 0 {
            (*(config)).SapHw_mode = (((512 as i32)) as u32);
        }
    }
    wlan_hdd_check_11ax_support(beacon, config);
    wlan_hdd_check_11be_support(beacon, config);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"SAP hw_mode: %d\0".as_ptr()) as *const u8), (*(config)).SapHw_mode);
}

// source line 6078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_config_acs(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) -> u32 {
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut ini_config: *mut hdd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_config);
    let mut mac_handle: *mut opaque_mac_handle = (*(hdd_ctx)).mac_handle;
    sap_config = (((&raw mut (((*((*(adapter)).deflink)).session).ap).sap_config)) as *mut sap_config);
    ini_config = (*(hdd_ctx)).config;
    return (0 as u32);
}

// source line 6230
unsafe extern "C" fn wlan_hdd_sap_p2p_11ac_overrides(mut ap_adapter: *mut hdd_adapter) -> i32 {
    let mut sap_cfg: *mut sap_config = (((&raw mut (((*((*(ap_adapter)).deflink)).session).ap).sap_config)) as *mut sap_config);
    let mut hdd_ctx: *mut hdd_context = (*(ap_adapter)).hdd_ctx;
    let mut ch_width: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut sap_force_11n_for_11ac: bool = ((0 as i32)) != 0;
    let mut go_force_11n_for_11ac: bool = ((0 as i32)) != 0;
    let mut channel_bonding_mode: u32 = 0 as u32;
    let mut go_11ac_override: bool = ((0 as i32)) != 0;
    let mut sap_11ac_override: bool = ((0 as i32)) != 0;
    if wlan_reg_is_6ghz_chan_freq((((*(sap_cfg)).chan_freq) as u16)) {
        return (0 as i32);
    }
    ucfg_mlme_get_sap_force_11n_for_11ac((*(hdd_ctx)).psoc, (((&raw mut (sap_force_11n_for_11ac))) as *mut bool));
    ucfg_mlme_get_go_force_11n_for_11ac((*(hdd_ctx)).psoc, (((&raw mut (go_force_11n_for_11ac))) as *mut bool));
    ucfg_mlme_is_go_11ac_override((*(hdd_ctx)).psoc, (((&raw mut (go_11ac_override))) as *mut bool));
    ucfg_mlme_is_sap_11ac_override((*(hdd_ctx)).psoc, (((&raw mut (sap_11ac_override))) as *mut bool));
    if (((((!(cds_is_sub_20_mhz_enabled()))) && ((((((((((((*(sap_cfg)).SapHw_mode) == ((((16 as i32)) as u32)))) || ((((*(sap_cfg)).SapHw_mode) == ((((256 as i32)) as u32)))))) || ((((*(sap_cfg)).SapHw_mode) == ((((512 as i32)) as u32)))))) || ((((*(sap_cfg)).SapHw_mode) == ((((2048 as i32)) as u32)))))) || ((((*(sap_cfg)).SapHw_mode) == ((((4096 as i32)) as u32)))))))) && ((((((((((*(ap_adapter)).device_mode) == ((((1 as i32)) as u32)))) && ((!(sap_force_11n_for_11ac))))) && ((((sap_11ac_override) as i32)) != 0))) || ((((((((*(ap_adapter)).device_mode) == ((((3 as i32)) as u32)))) && ((!(go_force_11n_for_11ac))))) && ((((go_11ac_override) as i32)) != 0)))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"** Driver force 11AC override for SAP/Go **\0".as_ptr()) as *const u8));
        if (((*(sap_cfg)).SapHw_mode) == ((((16 as i32)) as u32))) {
            (*(sap_cfg)).SapHw_mode = (((256 as i32)) as u32);
        }
        if (!(wlan_reg_is_24ghz_ch_freq((*(sap_cfg)).chan_freq))) {
            status = ucfg_mlme_get_vht_channel_width((*(hdd_ctx)).psoc, (((&raw mut (ch_width))) as *mut u8));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set channel_width\0".as_ptr()) as *const u8), ((b"wlan_hdd_sap_p2p_11ac_overrides\0".as_ptr()) as *const u8));
            }
            (*(sap_cfg)).ch_width_orig = ((ch_width) as u32);
        } else {
            ucfg_mlme_get_channel_bonding_24ghz((*(hdd_ctx)).psoc, (((&raw mut (channel_bonding_mode))) as *mut u32));
            if (((((*(sap_cfg)).ch_width_orig) >= ((((1 as i32)) as u32)))) && ((channel_bonding_mode) != 0)) {
                (*(sap_cfg)).ch_width_orig = (((1 as i32)) as u32);
            } else {
                (*(sap_cfg)).ch_width_orig = (0 as u32);
            }
        }
    }
    return (0 as i32);
}

// source line 6333
unsafe extern "C" fn wlan_hdd_setup_driver_overrides(mut ap_adapter: *mut hdd_adapter) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (*(ap_adapter)).hdd_ctx;
    let mut qdf_status: u32 = 0 as u32;
    let mut is_vendor_acs_support: bool = ((0 as i32)) != 0;
    qdf_status = ucfg_mlme_get_vendor_acs_support((*(hdd_ctx)).psoc, (((&raw mut (is_vendor_acs_support))) as *mut bool));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_vendor_acs_support failed, set default\0".as_ptr()) as *const u8), ((b"wlan_hdd_setup_driver_overrides\0".as_ptr()) as *const u8));
    }
    if (!(is_vendor_acs_support)) {
        return wlan_hdd_sap_p2p_11ac_overrides(ap_adapter);
    } else {
        return (0 as i32);
    }
    0 as i32
}

// source line 6352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_check_and_disconnect_sta_on_invalid_channel(mut hdd_ctx: *mut hdd_context, mut reason: u32) {
    let mut sta_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut sta_chan_freq: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    sta_adapter = hdd_get_adapter(hdd_ctx, (0 as u32));
    if (!(!(sta_adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA adapter does not exist\0".as_ptr()) as *const u8), ((b"hdd_check_and_disconnect_sta_on_invalid_channel\0".as_ptr()) as *const u8));
        return;
    }
    {
        { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(sta_adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(sta_adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
            if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
            sta_chan_freq = hdd_get_link_info_home_channel(link_info);
            if (!((sta_chan_freq) != 0)) {
                continue '__kf_loop_1;
            }
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV-%d STA connected on %d\0".as_ptr()) as *const u8), ((b"hdd_check_and_disconnect_sta_on_invalid_channel\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), sta_chan_freq);
            if sme_is_channel_valid((*(hdd_ctx)).mac_handle, sta_chan_freq) {
                continue '__kf_loop_1;
            }
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: chan %d not valid, issue disconnect\0".as_ptr()) as *const u8), ((b"hdd_check_and_disconnect_sta_on_invalid_channel\0".as_ptr()) as *const u8), sta_chan_freq);
            wlan_hdd_cm_issue_disconnect(link_info, reason, ((0 as i32)) != 0);
        }
    }
}

// source line 6398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_handle_acs_2g_preferred_sap_conc(mut psoc: *mut wlan_objmgr_psoc, mut adapter: *mut hdd_adapter, mut sap_config: *mut sap_config) {
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut ch_freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut acs_cfg: *mut sap_acs_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_acs_cfg);
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_num: u8 = 0 as u8;
    let mut sta_vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut sta_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut sta_vdev_num: u8 = 0 as u8;
    let mut hostapd_state: *mut hdd_hostapd_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_hostapd_state);
    let mut go_vdev_id: u8 = (((255 as i32)) as u8);
    let mut go_ch_freq: u32 = (0 as u32);
    let mut go_new_ch_freq: u32 = (0 as u32);
    let mut go_link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut go_bw: u32 = 0 as u32;
    if (((*(adapter)).device_mode) != ((((1 as i32)) as u32))) {
        return;
    }
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        return;
    }
    acs_cfg = (((&raw mut (*(sap_config)).acs_cfg)) as *mut sap_acs_cfg);
    if (!(((*(acs_cfg)).master_ch_list_count) != 0)) {
        return;
    }
    ch_freq_list = (*(acs_cfg)).master_freq_list;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(acs_cfg)).master_ch_list_count) as u32)))) { break '__kf_loop_1; }
            if (!(wlan_reg_is_24ghz_ch_freq((*(ch_freq_list).wrapping_offset((i) as isize))))) {
                return;
            }
        }
    }
    vdev_num = ((policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (((3 as i32)) as u32))) as u8);
    if (((!((vdev_num) != 0))) || (((((vdev_num) as i32)) > ((1 as i32))))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((vdev_num) as u32)))) { break '__kf_loop_2; }
            if wlan_reg_is_24ghz_ch_freq((*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize))) {
                go_vdev_id = (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize));
                go_ch_freq = (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize));
                break '__kf_loop_2;
            }
        }
    }
    if (!((go_ch_freq) != 0)) {
        return;
    }
    sta_vdev_num = ((policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (sta_freq_list))) as *mut u32), (((&raw mut (sta_vdev_id_list))) as *mut u8), (0 as u32))) as u8);
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((sta_vdev_num) as u32)))) { break '__kf_loop_3; }
            if ((go_ch_freq) == ((*((((&raw mut (sta_freq_list))) as *mut u32)).wrapping_offset((i) as isize)))) {
                return;
            }
            if wlan_reg_is_24ghz_ch_freq((*((((&raw mut (sta_freq_list))) as *mut u32)).wrapping_offset((i) as isize))) {
                go_new_ch_freq = (*((((&raw mut (sta_freq_list))) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
    }
    if (!((go_new_ch_freq) != 0)) {
        return;
    }
    go_link_info = hdd_get_link_info_by_vdev((*(adapter)).hdd_ctx, ((go_vdev_id) as u32));
    if (((!(!(go_link_info).is_null()))) || ((__hdd_validate_adapter((*(go_link_info)).adapter, ((b"hdd_handle_acs_2g_preferred_sap_conc\0".as_ptr()) as *const u8))) != 0)) {
        return;
    }
    wlan_hdd_set_sap_csa_reason(psoc, go_vdev_id, (((14 as i32)) as u8));
    hostapd_state = (((&raw mut (*((((&raw mut ((*(go_link_info)).session).ap)) as *mut hdd_ap_ctx))).hostapd_state)) as *mut hdd_hostapd_state);
    qdf_event_reset((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt));
    go_bw = wlansap_get_chan_width((*((((&raw mut ((*(go_link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context);
    ret = hdd_softap_set_channel_change(go_link_info, ((go_new_ch_freq) as i32), (0 as u32), go_bw, (0 as u32), ((0 as i32)) != 0, ((1 as i32)) != 0);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSA failed to %d, ret %d\0".as_ptr()) as *const u8), ((b"hdd_handle_acs_2g_preferred_sap_conc\0".as_ptr()) as *const u8), go_new_ch_freq, ret);
        return;
    }
    status = qdf_wait_for_event_completion((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt), (((13000 as i32)) as u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait for qdf_event failed!!\0".as_ptr()) as *const u8), ((b"hdd_handle_acs_2g_preferred_sap_conc\0".as_ptr()) as *const u8));
    }
}

// source line 6496
unsafe extern "C" fn hdd_handle_p2p_go_for_3rd_ap_conc(mut hdd_ctx: *mut hdd_context, mut sap_ch_freq: u32) -> bool {
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (*(hdd_ctx)).psoc;
    let mut go_vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut go_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut go_vdev_num: u8 = 0 as u8;
    let mut sta_vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut sta_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut sta_vdev_num: u8 = 0 as u8;
    let mut hostapd_state: *mut hdd_hostapd_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_hostapd_state);
    let mut go_vdev_id: u8 = 0 as u8;
    let mut go_ch_freq: u32 = 0 as u32;
    let mut go_new_ch_freq: u32 = 0 as u32;
    let mut go_link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        return ((0 as i32)) != 0;
    }
    go_vdev_num = ((policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (go_freq_list))) as *mut u32), (((&raw mut (go_vdev_id_list))) as *mut u8), (((3 as i32)) as u32))) as u8);
    if (((!((go_vdev_num) != 0))) || (((((go_vdev_num) as i32)) > ((1 as i32))))) {
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (go_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), sap_ch_freq))) {
        return ((0 as i32)) != 0;
    }
    sta_vdev_num = ((policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (sta_freq_list))) as *mut u32), (((&raw mut (sta_vdev_id_list))) as *mut u8), (0 as u32))) as u8);
    if (!((sta_vdev_num) != 0)) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((sta_vdev_num) as u32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (go_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != ((*((((&raw mut (sta_freq_list))) as *mut u32)).wrapping_offset((i) as isize))))) && ((((policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (go_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (sta_freq_list))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == (((sta_vdev_num) as u32))) {
        return ((0 as i32)) != 0;
    }
    go_ch_freq = (*((((&raw mut (go_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    go_vdev_id = (*((((&raw mut (go_vdev_id_list))) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
    go_new_ch_freq = policy_mgr_get_alternate_channel_for_sap(psoc, go_vdev_id, go_ch_freq, (((3 as i32)) as u32));
    if (!((go_new_ch_freq) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"no alternate GO channel\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((go_new_ch_freq) != ((*((((&raw mut (sta_freq_list))) as *mut u32)).wrapping_offset((i) as isize))))) && ((((policy_mgr_3_freq_always_on_same_mac(psoc, sap_ch_freq, go_new_ch_freq, (*((((&raw mut (sta_freq_list))) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"no alternate GO channel to avoid 3vif MCC\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    go_link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((go_vdev_id) as u32));
    if (((!(!(go_link_info).is_null()))) || ((__hdd_validate_adapter((*(go_link_info)).adapter, ((b"hdd_handle_p2p_go_for_3rd_ap_conc\0".as_ptr()) as *const u8))) != 0)) {
        return ((0 as i32)) != 0;
    }
    wlan_hdd_set_sap_csa_reason(psoc, go_vdev_id, (((15 as i32)) as u8));
    hostapd_state = (((&raw mut (*((((&raw mut ((*(go_link_info)).session).ap)) as *mut hdd_ap_ctx))).hostapd_state)) as *mut hdd_hostapd_state);
    qdf_event_reset((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt));
    ret = hdd_softap_set_channel_change(go_link_info, ((go_new_ch_freq) as i32), (0 as u32), (((2 as i32)) as u32), (0 as u32), ((0 as i32)) != 0, ((1 as i32)) != 0);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CSA failed to %d, ret %d\0".as_ptr()) as *const u8), ((b"hdd_handle_p2p_go_for_3rd_ap_conc\0".as_ptr()) as *const u8), go_new_ch_freq, ret);
        return ((0 as i32)) != 0;
    }
    status = qdf_wait_for_event_completion((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt), (((13000 as i32)) as u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait for qdf_event failed!!\0".as_ptr()) as *const u8), ((b"hdd_handle_p2p_go_for_3rd_ap_conc\0".as_ptr()) as *const u8));
    }
    return ((1 as i32)) != 0;
}

// source line 6590
unsafe extern "C" fn wlan_hdd_get_wiphy_channel(mut wiphy: *mut wiphy, mut freq: u32) -> *mut ieee80211_channel {
    let mut band_num: u32 = 0 as u32;
    let mut channel_num: u32 = 0 as u32;
    let mut wiphy_channel: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    {
        band_num = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = band_num; let __nv = (__old).wrapping_add(1); band_num = __nv; __old }; }
            if !(((band_num) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band_num) as isize))).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Band %d not part of wiphy\0".as_ptr()) as *const u8), band_num);
                continue '__kf_loop_1;
            }
            {
                channel_num = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = channel_num; let __nv = (__old).wrapping_add(1); channel_num = __nv; __old }; }
                    if !(((channel_num) < ((((*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band_num) as isize)))).n_channels) as u32)))) { break '__kf_loop_2; }
                    wiphy_channel = (((((*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band_num) as isize)))).channels).wrapping_offset((channel_num) as isize))) as *mut ieee80211_channel);
                    if (((*(wiphy_channel)).center_freq) == (freq)) {
                        return wiphy_channel;
                    }
                }
            }
        }
    }
    return wiphy_channel;
}

// source line 6614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_restore_channels(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut cache_chann: *mut hdd_cache_channels = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_cache_channels);
    let mut wiphy: *mut wiphy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy);
    let mut freq: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut wiphy_channel: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD Context is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_restore_channels\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wiphy = (*(hdd_ctx)).wiphy;
    if (!(!(wiphy).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wiphy is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_restore_channels\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
    cache_chann = (*(hdd_ctx)).original_channels;
    if (((!(!(cache_chann).is_null()))) || ((!(((*(cache_chann)).num_channels) != 0)))) {
        qdf_mutex_release((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"channel list is NULL or num channels are zero\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cache_chann)).num_channels))) { break '__kf_loop_1; }
            freq = ((((*((*(cache_chann)).channel_info).wrapping_offset((i) as isize))).freq) as i32);
            if (!((freq) != 0)) {
                continue '__kf_loop_1;
            }
            wiphy_channel = wlan_hdd_get_wiphy_channel(wiphy, ((freq) as u32));
            if (!(!(wiphy_channel).is_null())) {
                continue '__kf_loop_1;
            }
            (*(wiphy_channel)).flags = ((*((*(cache_chann)).channel_info).wrapping_offset((i) as isize))).wiphy_status;
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Restore channel_freq %d reg_stat %d wiphy_stat 0x%x\0".as_ptr()) as *const u8), ((*((*(cache_chann)).channel_info).wrapping_offset((i) as isize))).freq, ((*((*(cache_chann)).channel_info).wrapping_offset((i) as isize))).reg_status, (*(wiphy_channel)).flags);
        }
    }
    qdf_mutex_release((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
    ucfg_reg_restore_cached_channels((*(hdd_ctx)).pdev);
    status = ((sme_update_channel_list((*(hdd_ctx)).mac_handle)) as i32);
    if (status) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't Restore channel list\0".as_ptr()) as *const u8), ((b"wlan_hdd_restore_channels\0".as_ptr()) as *const u8));
    } else {
        wlan_hdd_free_cache_channels(hdd_ctx);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 6682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_disable_channels(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut cache_chann: *mut hdd_cache_channels = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_cache_channels);
    let mut wiphy: *mut wiphy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy);
    let mut freq: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut wiphy_channel: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD Context is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_disable_channels\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wiphy = (*(hdd_ctx)).wiphy;
    if (!(!(wiphy).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wiphy is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_disable_channels\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
    cache_chann = (*(hdd_ctx)).original_channels;
    if (((!(!(cache_chann).is_null()))) || ((!(((*(cache_chann)).num_channels) != 0)))) {
        qdf_mutex_release((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel list is NULL or num channels are zero\0".as_ptr()) as *const u8), ((b"wlan_hdd_disable_channels\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cache_chann)).num_channels))) { break '__kf_loop_1; }
            freq = ((((*((*(cache_chann)).channel_info).wrapping_offset((i) as isize))).freq) as i32);
            if (!((freq) != 0)) {
                continue '__kf_loop_1;
            }
            wiphy_channel = wlan_hdd_get_wiphy_channel(wiphy, ((freq) as u32));
            if (!(!(wiphy_channel).is_null())) {
                continue '__kf_loop_1;
            }
            ((*((*(cache_chann)).channel_info).wrapping_offset((i) as isize))).reg_status = wlan_reg_get_channel_state_from_secondary_list_for_freq((*(hdd_ctx)).pdev, ((freq) as u32));
            ((*((*(cache_chann)).channel_info).wrapping_offset((i) as isize))).wiphy_status = (*(wiphy_channel)).flags;
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Disable channel_freq %d reg_stat %d wiphy_stat 0x%x\0".as_ptr()) as *const u8), ((*((*(cache_chann)).channel_info).wrapping_offset((i) as isize))).freq, ((*((*(cache_chann)).channel_info).wrapping_offset((i) as isize))).reg_status, (*(wiphy_channel)).flags);
            { let __lp = ((&raw mut (*(wiphy_channel)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        }
    }
    qdf_mutex_release((((&raw mut (*(hdd_ctx)).cache_channel_lock)) as *mut qdf_lock_s));
    ucfg_reg_disable_cached_channels((*(hdd_ctx)).pdev);
    status = ((sme_update_channel_list((*(hdd_ctx)).mac_handle)) as i32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
}

// source line 6836
#[inline(always)]
unsafe extern "C" fn wlan_hdd_dhcp_offload_enable(mut link_info: *mut wlan_hdd_link_info) {
}

// source line 6854
unsafe extern "C" fn wlan_hdd_set_sap_mcc_chnl_avoid(mut hdd_ctx: *mut hdd_context) {
}

// source line 6891
unsafe extern "C" fn wlan_hdd_mlo_update(mut link_info: *mut wlan_hdd_link_info) -> u32 {
    let mut is_ml_ap: bool = false;
    let mut link_id: u8 = (0 as u8);
    let mut num_link: u8 = (0 as u8);
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut config: *mut sap_config = (((&raw mut (((*(link_info)).session).ap).sap_config)) as *mut sap_config);
    let mut beacon: *mut hdd_beacon_data = (((*(link_info)).session).ap).beacon;
    if (((((*(config)).SapHw_mode) == ((((8192 as i32)) as u32)))) || ((((*(config)).SapHw_mode) == ((((16384 as i32)) as u32))))) {
        wlan_hdd_get_mlo_link_id(beacon, (((&raw mut (link_id))) as *mut u8), (((&raw mut (num_link))) as *mut u8));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"MLO SAP vdev id %d, link id %d total link %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((link_id) as i32), ((num_link) as i32));
        if (((((!((num_link) != 0))) || ((!(!((*((*(link_info)).vdev)).mlo_dev_ctx).is_null()))))) || ((!(!((*((*((*(link_info)).vdev)).mlo_dev_ctx)).ap_ctx).is_null())))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"start 11be AP without mlo\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        if (!(mlo_ap_vdev_attach((*(link_info)).vdev, link_id, ((num_link) as u16)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO SAP attach fails\0".as_ptr()) as *const u8), ((b"wlan_hdd_mlo_update\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        (*(config)).mlo_sap = ((1 as i32)) != 0;
        (*(config)).link_id = link_id;
        (*(config)).num_link = num_link;
    }
    is_ml_ap = wlan_vdev_mlme_is_mlo_ap((*(link_info)).vdev);
    if (!(policy_mgr_is_mlo_sap_concurrency_allowed((*(hdd_ctx)).psoc, is_ml_ap, wlan_vdev_get_id((*(link_info)).vdev)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLO SAP concurrency check fails\0".as_ptr()) as *const u8), ((b"wlan_hdd_mlo_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 6931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_mlo_reset(mut link_info: *mut wlan_hdd_link_info) {
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_err: {
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"wlan_hdd_mlo_reset\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return;
        }
        if (!(wlan_vdev_mlme_is_mlo_ap(vdev))) {
            break '__lbl_err;
        }
        sap_config = (((&raw mut (((*(link_info)).session).ap).sap_config)) as *mut sap_config);
        (*(sap_config)).mlo_sap = ((0 as i32)) != 0;
        (*(sap_config)).link_id = (0 as u8);
        (*(sap_config)).num_link = (0 as u8);
        mlo_ap_vdev_detach(vdev);
    } // label: err
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"wlan_hdd_mlo_reset\0".as_ptr()) as *const u8));
}

// source line 6960
unsafe extern "C" fn wlan_hdd_update_rnrie(mut beacon: *mut hdd_beacon_data, mut config: *mut sap_config, mut link_info: *mut wlan_hdd_link_info) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut update_ie: ssirupdaternrie = core::mem::zeroed::<ssirupdaternrie>();
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    '__lbl_fail: {
        '__lbl_clean_rnrie: {
            ret = (0 as i32);
            ie = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
            adapter = (*(link_info)).adapter;
            mac_handle = hdd_adapter_get_mac_handle(adapter);
            if (!(!(mac_handle).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"NULL MAC context and reset rnrie buf\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            (*(config)).rnrielen = (0 as u16);
            qdf_mem_zero((((((((((&raw mut (*(config)).rnrie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((257u64)) as u32));
            ie = wlan_get_ie_ptr_from_eid((((201 as i32)) as u8), (((*(beacon)).tail) as *const u8), (*(beacon)).tail_len);
            if (((!(!(ie).is_null()))) || ((!(((*(ie).wrapping_offset(((1 as i32)) as isize))) != 0)))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"No rnr ie\0".as_ptr()) as *const u8));
                break '__lbl_clean_rnrie;
            }
            (*(config)).rnrielen = (((((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"RNR IEs length %d, vdev id %d\0".as_ptr()) as *const u8), (((*(config)).rnrielen) as i32), (((*(link_info)).vdev_id) as i32));
            if (((((*(config)).rnrielen) as u64)) > ((257u64))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"RNR IEs too large\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            qdf_mem_copy((((((((((&raw mut (*(config)).rnrie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((ie) as *const core::ffi::c_void), (((*(config)).rnrielen) as u32));
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                return ret;
            }
            (update_ie).vdev_id = (((*(link_info)).vdev_id) as u16);
            (update_ie).iebufferlength = (*(config)).rnrielen;
            (update_ie).piebuffer = ((__qdf_mem_malloc((((update_ie).iebufferlength) as u64), ((b"wlan_hdd_update_rnrie\0".as_ptr()) as *const u8), (((7009 as i32)) as u32))) as *mut u8);
            if (!(!((update_ie).piebuffer).is_null())) {
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            qdf_mem_copy((((update_ie).piebuffer) as *mut core::ffi::c_void), (((((((((&raw mut (*(config)).rnrie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((update_ie).iebufferlength) as u32));
            if ((sme_update_rnr_ie(mac_handle, (((&raw mut (update_ie))) as *mut ssirupdaternrie))) == ((((16 as i32)) as u32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Update rnrie failure\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_rnrie\0".as_ptr()) as *const u8));
                __qdf_mem_free((((update_ie).piebuffer) as *mut core::ffi::c_void));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            __qdf_mem_free((((update_ie).piebuffer) as *mut core::ffi::c_void));
            return ret;
        } // label: clean_rnrie
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"clean up rnrie while softap is running\0".as_ptr()) as *const u8));
            (update_ie).vdev_id = (((*(link_info)).vdev_id) as u16);
            (update_ie).iebufferlength = (*(config)).rnrielen;
            (update_ie).piebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            if ((sme_update_rnr_ie(mac_handle, (((&raw mut (update_ie))) as *mut ssirupdaternrie))) == ((((16 as i32)) as u32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Update rnrie failure\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_rnrie\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
        }
        return ret;
    } // label: fail
    (*(config)).rnrielen = (0 as u16);
    qdf_mem_zero((((((((((&raw mut (*(config)).rnrie)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((257u64)) as u32));
    return ret;
    0 as i32
}

// source line 7070
unsafe extern "C" fn hdd_softap_update_pasn_vdev_params(mut hdd_ctx: *mut hdd_context, mut vdev_id: u8, mut beacon: *mut hdd_beacon_data, mut mfp_capable: bool, mut mfp_required: bool) {
    let mut pasn_vdev_param: u32 = (0 as u32);
    let mut rsnx_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rsnxe_cap: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ext_caps: *mut s_ext_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut s_ext_cap);
    let mut ie_len: u8 = 0 as u8;
    let mut rsnxe_len: u8 = 0 as u8;
    if mfp_capable {
        { let __old = pasn_vdev_param; let __nv = (__old | ((((2 as i32)) as u32))); pasn_vdev_param = __nv; __nv };
    }
    if mfp_required {
        { let __old = pasn_vdev_param; let __nv = (__old | ((((4 as i32)) as u32))); pasn_vdev_param = __nv; __nv };
    }
    rsnx_ie = wlan_get_ie_ptr_from_eid((((244 as i32)) as u8), (((*(beacon)).tail) as *const u8), (*(beacon)).tail_len);
    if (!(!(rsnx_ie).is_null())) {
        return;
    }
    rsnxe_len = (*(rsnx_ie).wrapping_offset(((1 as i32)) as isize));
    if (((!((rsnxe_len) != 0))) || (((((rsnxe_len) as i32)) < ((2 as i32))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev:%d RSNXE len:%d less than expected\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((rsnxe_len) as i32));
        return;
    }
    rsnxe_cap = (((rsnx_ie).wrapping_offset(((2 as i32)) as isize)).wrapping_offset(((2 as i32)) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg());
    if ((((((*(rsnxe_cap))) as i32)) & ((5 as i32)))) != 0 {
        { let __old = pasn_vdev_param; let __nv = (__old | ((((8 as i32)) as u32))); pasn_vdev_param = __nv; __nv };
    }
    if ((((((*(rsnxe_cap))) as i32)) & ((128 as i32)))) != 0 {
        { let __old = pasn_vdev_param; let __nv = (__old | ((((1 as i32)) as u32))); pasn_vdev_param = __nv; __nv };
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id:%d RSNXE Cap: 0x%x\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(rsnxe_cap))) as i32));
    ie = wlan_get_ie_ptr_from_eid((((127 as i32)) as u8), (((*(beacon)).tail) as *const u8), (*(beacon)).tail_len);
    if !(ie).is_null() {
        ext_caps = ((__qdf_mem_malloc((14u64), ((b"hdd_softap_update_pasn_vdev_params\0".as_ptr()) as *const u8), (((7128 as i32)) as u32))) as *mut s_ext_cap);
        if (!(!(ext_caps).is_null())) {
            return;
        }
        ie_len = (((if (((((*(ie).wrapping_offset(((1 as i32)) as isize))) as u64)) > ((14u64))) { (14u64) } else { (((*(ie).wrapping_offset(((1 as i32)) as isize))) as u64) })) as u8);
        qdf_mem_copy(((ext_caps) as *mut core::ffi::c_void), ((((((ie).wrapping_offset(((2 as i32)) as isize))) as *const u8)) as *const core::ffi::c_void), ((ie_len) as u32));
        if (s_ext_cap::__bf_get_i2r_lmr_feedback_policy(((ext_caps) as *const s_ext_cap))) != 0 {
            { let __old = pasn_vdev_param; let __nv = (__old | ((((16 as i32)) as u32))); pasn_vdev_param = __nv; __nv };
        }
        __qdf_mem_free(((ext_caps) as *mut core::ffi::c_void));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"pasn_vdev_param:0x%x\0".as_ptr()) as *const u8), pasn_vdev_param);
    wlan_crypto_vdev_set_param((*(hdd_ctx)).psoc, ((vdev_id) as u32), (((171 as i32)) as u32), pasn_vdev_param);
}

// source line 7149
unsafe extern "C" fn wlan_hdd_set_multipass(mut vdev: *mut wlan_objmgr_vdev) {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wlan_hdd_set_multipass\0".as_ptr()) as *const u8));
    let mut vdev_param: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    (vdev_param).cdp_vdev_param_update_multipass = ((1 as i32)) != 0;
    cdp_txrx_set_vdev_param(((soc) as *mut cdp_soc_t), vdev_id, (((11 as i32)) as u32), vdev_param);
}

// source line 7166
unsafe extern "C" fn wlan_hdd_update_ll_lt_sap_configs(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut config: *mut sap_config) {
    if (!(policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32)))) {
        return;
    }
    (*(config)).SapHw_mode = (((16 as i32)) as u32);
    (*(config)).ch_width_orig = (0 as u32);
}

// source line 7259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ssr_restart_sap_cac_link(mut adapter: *mut hdd_adapter, mut link_info: *mut wlan_hdd_link_info) -> bool {
    return ((0 as i32)) != 0;
}

// source line 7277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_start_bss(mut link_info: *mut wlan_hdd_link_info, mut params: *mut cfg80211_beacon_data, mut ssid: *const u8, mut ssid_len: u64, mut hidden_ssid: u32, mut check_for_concurrency: bool) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut beacon: *mut hdd_beacon_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    let mut mgmt_frame: *mut ieee80211_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_mgmt);
    let mut mgmt: ieee80211_mgmt = core::mem::zeroed::<ieee80211_mgmt>();
    let mut ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rsn_encrypt_type: u32 = 0 as u32;
    let mut mc_rsn_encrypt_type: u32 = 0 as u32;
    let mut capab_info: u16 = 0 as u16;
    let mut status: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut qdf_status: i32 = 0 as i32;
    let mut sap_event_callback: Option<unsafe extern "C" fn(*mut sap_context, *mut sap_event) -> u32> = (Option::<unsafe extern "C" fn(*mut sap_context, *mut sap_event) -> u32>::None);
    let mut hostapd_state: *mut hdd_hostapd_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_hostapd_state);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut i: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut mcc_to_scc_switch: u8 = 0 as u8;
    let mut conc_rule1: u8 = 0 as u8;
    let mut sme_config: *mut sme_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_config_params);
    let mut mfp_capable: bool = false;
    let mut mfp_required: bool = false;
    let mut prev_rsn_length: u16 = 0 as u16;
    let mut mode: u32 = 0 as u32;
    let mut ignore_cac: bool = false;
    let mut beacon_fixed_len: u8 = 0 as u8;
    let mut indoor_chnl_marking: u8 = 0 as u8;
    let mut sap_force_11n_for_11ac: bool = false;
    let mut go_force_11n_for_11ac: bool = false;
    let mut bval: bool = false;
    let mut enable_dfs_scan: bool = false;
    let mut deliver_start_evt: bool = false;
    let mut reg_phy_mode: u32 = 0 as u32;
    let mut updated_phy_mode: u32 = 0 as u32;
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut user_config_freq: u32 = 0 as u32;
    let mut new_freq: u32 = 0 as u32;
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut pm_con_mode: u32 = 0 as u32;
    let mut link_mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut beacon_data_len: u16 = 0 as u16;
    let mut evt_data: if_mgr_event_data = core::mem::zeroed::<if_mgr_event_data>();
    '__lbl_objmgr_vdev_put: {
        '__lbl_free: {
            '__lbl_error: {
                adapter = (*(link_info)).adapter;
                beacon = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
                ie = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                status = (0 as i32);
                qdf_status = (0 as i32);
                hdd_ctx = (*(adapter)).hdd_ctx;
                mcc_to_scc_switch = (0 as u8);
                conc_rule1 = (0 as u8);
                sme_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_config_params);
                mfp_capable = ((0 as i32)) != 0;
                mfp_required = ((0 as i32)) != 0;
                prev_rsn_length = (0 as u16);
                ignore_cac = ((0 as i32)) != 0;
                indoor_chnl_marking = (0 as u8);
                sap_force_11n_for_11ac = ((0 as i32)) != 0;
                go_force_11n_for_11ac = ((0 as i32)) != 0;
                bval = ((0 as i32)) != 0;
                enable_dfs_scan = ((1 as i32)) != 0;
                deliver_start_evt = ((1 as i32)) != 0;
                user_config_freq = (0 as u32);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
                ret = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                if ((ret) != ((0 as i32))) {
                    return ret;
                }
                if policy_mgr_is_sta_mon_concurrency((*(hdd_ctx)).psoc) {
                    return ((22 as i32)).wrapping_neg();
                }
                vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((5 as i32)) as u32), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                if (!(!(vdev).is_null())) {
                    return ((22 as i32)).wrapping_neg();
                }
                link_mac = hdd_adapter_get_link_mac_addr(link_info);
                if (!(!(link_mac).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid link_mac\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_objmgr_vdev_put;
                }
                ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
                ucfg_mlme_get_sap_force_11n_for_11ac((*(hdd_ctx)).psoc, (((&raw mut (sap_force_11n_for_11ac))) as *mut bool));
                ucfg_mlme_get_go_force_11n_for_11ac((*(hdd_ctx)).psoc, (((&raw mut (go_force_11n_for_11ac))) as *mut bool));
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    deliver_start_evt = ((0 as i32)) != 0;
                }
                if deliver_start_evt {
                    status = ((ucfg_if_mgr_deliver_event(vdev, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut if_mgr_event_data))) as i32);
                    if (!((((0 as i32)) == (status)))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: start bss failed!!\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_objmgr_vdev_put;
                    }
                }
                hdd_abort_ongoing_sta_sae_connection(hdd_ctx);
                mac_handle = (*(hdd_ctx)).mac_handle;
                sme_config = ((__qdf_mem_malloc((1252u64), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((7377 as i32)) as u32))) as *mut sme_config_params);
                if (!(!(sme_config).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_free;
                }
                hostapd_state = (((&raw mut (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).hostapd_state)) as *mut hdd_hostapd_state);
                config = (((&raw mut (*(ap_ctx)).sap_config)) as *mut sap_config);
                if (!(((*(config)).chan_freq) != 0)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_free;
                }
                user_config_freq = (*(config)).chan_freq;
                if (((0 as u32)) != (ucfg_policy_mgr_get_indoor_chnl_marking((*(hdd_ctx)).psoc, (((&raw mut (indoor_chnl_marking))) as *mut u8)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get indoor channel marking, using default\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                }
                if (((((indoor_chnl_marking) as i32)) != 0) && ((((*(adapter)).device_mode) == ((((1 as i32)) as u32))))) {
                    hdd_update_indoor_channel(hdd_ctx, ((1 as i32)) != 0);
                    if (((0 as u32)) != (sme_update_channel_list(mac_handle))) {
                        hdd_update_indoor_channel(hdd_ctx, ((0 as i32)) != 0);
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d Can't start BSS: update channel list failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_free;
                    }
                    if policy_mgr_is_force_scc((*(hdd_ctx)).psoc) {
                        hdd_check_and_disconnect_sta_on_invalid_channel(hdd_ctx, (((65523 as i32)) as u32));
                    }
                }
                beacon = (*(ap_ctx)).beacon;
                beacon_fixed_len = (((36 as u64)) as u8);
                if (((*(beacon)).head_len) < (((beacon_fixed_len) as i32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid beacon head len\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                mgmt_frame = (((*(beacon)).head) as *mut ieee80211_mgmt);
                (*(config)).beacon_int = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(mgmt_frame)).u)) as *mut __anon_rec_917472d50c86)).beacon)) as *mut __anon_rec_63ac52469803)).beacon_int)) as *const u16)) as u32);
                (*(config)).dtim_period = (((*(beacon)).dtim_period) as u8);
                if ((((((*(config)).acs_cfg).acs_mode) as i32)) == ((1 as i32))) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"acs_chan_freq %u, acs_dfs_mode %u\0".as_ptr()) as *const u8), ((*(hdd_ctx)).acs_policy).acs_chan_freq, ((*(hdd_ctx)).acs_policy).acs_dfs_mode);
                    if (((*(hdd_ctx)).acs_policy).acs_chan_freq) != 0 {
                        (*(config)).chan_freq = ((*(hdd_ctx)).acs_policy).acs_chan_freq;
                    }
                    mode = ((*(hdd_ctx)).acs_policy).acs_dfs_mode;
                    (*(config)).acs_dfs_mode = wlan_hdd_get_dfs_mode(mode);
                }
                ucfg_util_vdev_mgr_set_acs_mode_for_vdev(vdev, (((*(config)).acs_cfg).acs_mode) != 0);
                ucfg_policy_mgr_get_mcc_scc_switch((*(hdd_ctx)).psoc, (((&raw mut (mcc_to_scc_switch))) as *mut u8));
                wlan_hdd_set_sap_beacon_protection(hdd_ctx, link_info, beacon);
                ret = (0 as i32);
                if (((!(policy_mgr_is_hw_dbs_capable((*(hdd_ctx)).psoc)))) || ((!(wlan_reg_is_24ghz_ch_freq((*(config)).chan_freq))))) {
                    ret = wlan_hdd_sap_cfg_dfs_override(adapter);
                    if ((ret) < ((0 as i32))) {
                        break '__lbl_error;
                    }
                }
                (*(config)).chan_freq = wlan_ll_lt_sap_override_freq((*(hdd_ctx)).psoc, (((*(link_info)).vdev_id) as u32), (*(config)).chan_freq);
                if (((((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) && ((((wlan_nan_is_sta_sap_nan_allowed((*(hdd_ctx)).psoc)) as i32)) != 0))) && ((policy_mgr_mode_specific_connection_count((*(hdd_ctx)).psoc, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)) {
                    new_freq = wlan_nan_sap_override_freq((*(hdd_ctx)).psoc, (((*(link_info)).vdev_id) as u32), (*(config)).chan_freq);
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d, update SAP freq from %d to %d due to NAN\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (*(config)).chan_freq, new_freq);
                    (*(config)).chan_freq = new_freq;
                }
                if (!(((*(config)).chan_freq) != 0)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d invalid ch_freq: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (*(config)).chan_freq);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                if (((!((ret) != 0))) && ((((wlan_reg_is_dfs_for_freq((*(hdd_ctx)).pdev, (*(config)).chan_freq)) as i32)) != 0)) {
                    (*(hdd_ctx)).dev_dfs_cac_status = (0 as u8);
                }
                if (((0 as u32)) != (wlan_hdd_validate_operation_channel(hdd_ctx, (*(config)).chan_freq))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Ch_freq: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (*(config)).chan_freq);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                ucfg_scan_cfg_get_dfs_chan_scan_allowed((*(hdd_ctx)).psoc, (((&raw mut (enable_dfs_scan))) as *mut bool));
                if (((!(enable_dfs_scan))) && ((((((2 as i32)) as u32)) == (wlan_reg_get_channel_state_from_secondary_list_for_freq((*(hdd_ctx)).pdev, (*(config)).chan_freq))))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No SAP start on DFS channel\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                    ret = ((95 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                status = ((ucfg_mlme_get_dfs_ignore_cac((*(hdd_ctx)).psoc, (((&raw mut (ignore_cac))) as *mut bool))) as i32);
                if (!((((0 as i32)) == (status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get ignore cac flag\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                }
                wlansap_set_dfs_ignore_cac(mac_handle, ((ignore_cac) as u8));
                wlansap_set_dfs_preferred_channel_location(mac_handle);
                wlan_hdd_set_sap_mcc_chnl_avoid(hdd_ctx);
                tgt_dfs_set_tx_leakage_threshold((*(hdd_ctx)).pdev);
                capab_info = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(mgmt_frame)).u)) as *mut __anon_rec_917472d50c86)).beacon)) as *mut __anon_rec_63ac52469803)).capab_info)) as *const u16);
                (*(config)).privacy = ((if (((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(mgmt_frame)).u)) as *mut __anon_rec_917472d50c86)).beacon)) as *mut __anon_rec_63ac52469803)).capab_info)) as *const u16)) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
                (*(ap_ctx)).privacy = (((*(config)).privacy) as u8);
                ie = wlan_get_vendor_ie_ptr_from_oui(((b"\x00P\xef\xbf\xbd\x04\0".as_ptr()) as *const u8), (((4 as i32)) as u8), (((*(beacon)).tail) as *const u8), (((*(beacon)).tail_len) as u16));
                if !(ie).is_null() {
                    if (((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)) < ((14 as i32))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wps Ie Length(%hhu) is too small\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_error;
                    } else {
                        if ((memcmp(((((((ie).wrapping_offset(((2 as i32)) as isize))) as *const u8)) as *const core::ffi::c_void), ((b"\x00P\xef\xbf\xbd\x04\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) == ((0 as i32))) {
                            __qdf_trace_noop((((51 as i32)) as u32), ((b"WPS IE(len %d)\0".as_ptr()) as *const u8), (((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32))));
                            if (((1 as i32)) == ((((*(ie).wrapping_offset(((15 as i32)) as isize))) as i32))) {
                                (*(config)).wps_state = (((1 as i32)) as u8);
                            } else {
                                if (((2 as i32)) == ((((*(ie).wrapping_offset(((15 as i32)) as isize))) as i32))) {
                                    (*(config)).wps_state = (((2 as i32)) as u8);
                                }
                            }
                        }
                    }
                } else {
                    (*(config)).wps_state = (0 as u8);
                }
                (*(ap_ctx)).encryption_type = (0 as u32);
                (*(config)).RSNWPAReqIELength = (0 as u16);
                memset((((((((((&raw mut (*(config)).RSNWPAReqIE)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (514u64));
                ie = wlan_get_ie_ptr_from_eid((((48 as i32)) as u8), (((*(beacon)).tail) as *const u8), (*(beacon)).tail_len);
                if (!(!(ie).is_null())) {
                    ie = wlan_get_ie_ptr_from_eid((((68 as i32)) as u8), (((*(beacon)).tail) as *const u8), (*(beacon)).tail_len);
                }
                if ((!(ie).is_null()) && (((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0)) {
                    (*(config)).RSNWPAReqIELength = (((((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16);
                    if (((((*(config)).RSNWPAReqIELength) as u64)) < ((514u64))) {
                        memcpy((((((((((&raw mut (*(config)).RSNWPAReqIE)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((ie) as *const core::ffi::c_void), (((*(config)).RSNWPAReqIELength) as u64));
                    } else {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RSN/WPA/WAPI IE MAX Length exceeded; length =%d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(config)).RSNWPAReqIELength) as i32));
                    }
                    status = hdd_softap_unpack_ie(((__cds_get_context((((52 as i32)) as u32), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8))) as *mut opaque_mac_handle), (((&raw mut (rsn_encrypt_type))) as *mut u32), (((&raw mut (mc_rsn_encrypt_type))) as *mut u32), (((&raw mut (*(config)).akm_list)) as *mut tagCsrAuthList), (((&raw mut (mfp_capable))) as *mut bool), (((&raw mut (mfp_required))) as *mut bool), (((((((*((((&raw mut (*(config)).RSNWPAReqIE)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16), (((&raw mut (*(config)).RSNWPAReqIE)) as *mut u8));
                    if ((status) != ((0 as i32))) {
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_error;
                    } else {
                        (*(ap_ctx)).encryption_type = rsn_encrypt_type;
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"CSR Encryption: %d mcEncryption: %d num_akm_suites:%d\0".as_ptr()) as *const u8), rsn_encrypt_type, mc_rsn_encrypt_type, ((*(config)).akm_list).numEntries);
                        qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut ((*(config)).akm_list).authType)) as *mut u32)) as *mut core::ffi::c_void), ((((*(config)).akm_list).numEntries) as i32));
                        hdd_softap_update_pasn_vdev_params(hdd_ctx, (*(link_info)).vdev_id, beacon, mfp_capable, mfp_required);
                    }
                }
                ie = wlan_get_vendor_ie_ptr_from_oui(((b"\x00P\xef\xbf\xbd\x01\0".as_ptr()) as *const u8), (((4 as i32)) as u8), (((*(beacon)).tail) as *const u8), (((*(beacon)).tail_len) as u16));
                if ((((!(ie).is_null()) && (((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0))) && ((((((*(ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((221 as i32))))) {
                    if ((*((((&raw mut (*(config)).RSNWPAReqIE)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0 {
                        prev_rsn_length = (*(config)).RSNWPAReqIELength;
                        { let __lp = ((&raw mut (*(config)).RSNWPAReqIELength)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16)); *__lp = __nv; __nv };
                        if (((((*(config)).RSNWPAReqIELength) as u64)) < ((514u64))) {
                            memcpy(((((((((((&raw mut (*(config)).RSNWPAReqIE)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)).wrapping_offset((((prev_rsn_length) as i32)) as isize)) as *mut core::ffi::c_void), ((ie) as *const core::ffi::c_void), (((((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u64));
                        } else {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RSNWPA IE MAX Length exceeded; length: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(config)).RSNWPAReqIELength) as i32));
                        }
                    } else {
                        (*(config)).RSNWPAReqIELength = (((((((*(ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16);
                        if (((((*(config)).RSNWPAReqIELength) as u64)) < ((514u64))) {
                            memcpy((((((((((&raw mut (*(config)).RSNWPAReqIE)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((ie) as *const core::ffi::c_void), (((*(config)).RSNWPAReqIELength) as u64));
                        } else {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RSNWPA IE MAX Length exceeded; length: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(config)).RSNWPAReqIELength) as i32));
                        }
                        status = hdd_softap_unpack_ie(((__cds_get_context((((52 as i32)) as u32), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8))) as *mut opaque_mac_handle), (((&raw mut (rsn_encrypt_type))) as *mut u32), (((&raw mut (mc_rsn_encrypt_type))) as *mut u32), (((&raw mut (*(config)).akm_list)) as *mut tagCsrAuthList), (((&raw mut (mfp_capable))) as *mut bool), (((&raw mut (mfp_required))) as *mut bool), (((((((*((((&raw mut (*(config)).RSNWPAReqIE)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u16), (((&raw mut (*(config)).RSNWPAReqIE)) as *mut u8));
                        if ((status) != ((0 as i32))) {
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_error;
                        } else {
                            (*(ap_ctx)).encryption_type = rsn_encrypt_type;
                            __qdf_trace_noop((((51 as i32)) as u32), ((b"CSR Encryption: %d mcEncryption: %d num_akm_suites:%d\0".as_ptr()) as *const u8), rsn_encrypt_type, mc_rsn_encrypt_type, ((*(config)).akm_list).numEntries);
                            qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut ((*(config)).akm_list).authType)) as *mut u32)) as *mut core::ffi::c_void), ((((*(config)).akm_list).numEntries) as i32));
                        }
                    }
                }
                if (((((*(config)).RSNWPAReqIELength) as u64)) > ((514u64))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RSNWPAReqIELength is too large\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                core::ptr::write_unaligned(((&raw mut ((*(config)).SSIDinfo).ssidHidden)) as *mut u8, (0 as u8));
                if !(ssid).is_null() {
                    qdf_mem_copy((((((&raw mut (*(((&raw mut ((*(config)).SSIDinfo).ssid)) as *mut sap_SSID)).ssId)) as *mut u8)) as *mut core::ffi::c_void), ((ssid) as *const core::ffi::c_void), ((ssid_len) as u32));
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*(config)).SSIDinfo).ssid)) as *mut sap_SSID)).length)) as *mut u8, ((ssid_len) as u8));
                    match ((hidden_ssid) as i128) {
                        0 => '__kf_sw_1: {
                            core::ptr::write_unaligned(((&raw mut ((*(config)).SSIDinfo).ssidHidden)) as *mut u8, (0 as u8));
                            break '__kf_sw_1;
                        },
                        1 => '__kf_sw_1: {
                            __qdf_trace_noop((((51 as i32)) as u32), ((b"HIDDEN_SSID_ZERO_LEN\0".as_ptr()) as *const u8));
                            core::ptr::write_unaligned(((&raw mut ((*(config)).SSIDinfo).ssidHidden)) as *mut u8, (((1 as i32)) as u8));
                            break '__kf_sw_1;
                        },
                        2 => '__kf_sw_1: {
                            __qdf_trace_noop((((51 as i32)) as u32), ((b"HIDDEN_SSID_ZERO_CONTENTS\0".as_ptr()) as *const u8));
                            core::ptr::write_unaligned(((&raw mut ((*(config)).SSIDinfo).ssidHidden)) as *mut u8, (((2 as i32)) as u8));
                            break '__kf_sw_1;
                        },
                        _ => '__kf_sw_1: {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wrong hidden_ssid param: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), hidden_ssid);
                            break '__kf_sw_1;
                        },
                    }
                }
                wlan_hdd_set_multipass(vdev);
                qdf_mem_copy((((((&raw mut ((*(config)).self_macaddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(link_mac)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                (*(config)).SapMacaddr_acl = (0 as u32);
                (*(config)).num_accept_mac = (0 as u16);
                (*(config)).num_deny_mac = (0 as u16);
                status = ((ucfg_policy_mgr_get_conc_rule1((*(hdd_ctx)).psoc, (((&raw mut (conc_rule1))) as *mut u8))) as i32);
                if (!((((0 as i32)) == (status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get ucfg_policy_mgr_get_conc_rule1, use def\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                }
                if (((((0 as i32)) == (((conc_rule1) as i32)))) || ((((((conc_rule1) as i32)) != 0) && ((((((1 as i32)) as u32)) == ((*(adapter)).device_mode)))))) {
                    (*(config)).cc_switch_mode = mcc_to_scc_switch;
                }
                if (!(((((!(ssid).is_null()) && (((qdf_str_len(((b"pre_cac_ssid\0".as_ptr()) as *const u8))) == (ssid_len))))) && ((((0 as i32)) == (qdf_mem_cmp(((ssid) as *const core::ffi::c_void), ((b"pre_cac_ssid\0".as_ptr()) as *const core::ffi::c_void), ssid_len))))))) {
                    beacon_data_len = (((((*(beacon)).head_len).wrapping_sub(((beacon_fixed_len) as i32)))) as u16);
                    ie = wlan_get_ie_ptr_from_eid((((1 as i32)) as u8), (((((((((&raw mut (*(((&raw mut (*(((&raw mut (*(mgmt_frame)).u)) as *mut __anon_rec_917472d50c86)).beacon)) as *mut __anon_rec_63ac52469803)).variable)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8), ((beacon_data_len) as i32));
                    if !(ie).is_null() {
                        { let __old = ie; let __nv = (__old).wrapping_offset(1); ie = __nv; __old };
                        if (((((*(ie).wrapping_offset(((0 as i32)) as isize))) as i32)) > ((12 as i32))) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid supported rates %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(ie).wrapping_offset(((0 as i32)) as isize))) as i32));
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_error;
                        }
                        core::ptr::write_unaligned(((&raw mut ((*(config)).supported_rates).numRates)) as *mut u8, (*(ie).wrapping_offset(((0 as i32)) as isize)));
                        { let __old = ie; let __nv = (__old).wrapping_offset(1); ie = __nv; __old };
                        {
                            i = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < (((core::ptr::read_unaligned(((&raw mut ((*(config)).supported_rates).numRates)) as *const u8)) as i32)))) { break '__kf_loop_2; }
                                if ((*(ie).wrapping_offset((i) as isize))) != 0 {
                                    (*((((&raw mut ((*(config)).supported_rates).rate)) as *mut u8)).wrapping_offset((i) as isize)) = (*(ie).wrapping_offset((i) as isize));
                                }
                            }
                        }
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Configured Num Supported rates: %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut ((*(config)).supported_rates).numRates)) as *const u8)) as i32));
                        qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut ((*(config)).supported_rates).rate)) as *mut u8)) as *mut core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((*(config)).supported_rates).numRates)) as *const u8)) as i32));
                    }
                    ie = wlan_get_ie_ptr_from_eid((((50 as i32)) as u8), (((*(beacon)).tail) as *const u8), (*(beacon)).tail_len);
                    if !(ie).is_null() {
                        { let __old = ie; let __nv = (__old).wrapping_offset(1); ie = __nv; __old };
                        if (((((*(ie).wrapping_offset(((0 as i32)) as isize))) as i32)) > ((12 as i32))) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid supported rates %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(ie).wrapping_offset(((0 as i32)) as isize))) as i32));
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_error;
                        }
                        core::ptr::write_unaligned(((&raw mut ((*(config)).extended_rates).numRates)) as *mut u8, (*(ie).wrapping_offset(((0 as i32)) as isize)));
                        { let __old = ie; let __nv = (__old).wrapping_offset(1); ie = __nv; __old };
                        {
                            i = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < (((core::ptr::read_unaligned(((&raw mut ((*(config)).extended_rates).numRates)) as *const u8)) as i32)))) { break '__kf_loop_3; }
                                if ((*(ie).wrapping_offset((i) as isize))) != 0 {
                                    (*((((&raw mut ((*(config)).extended_rates).rate)) as *mut u8)).wrapping_offset((i) as isize)) = (*(ie).wrapping_offset((i) as isize));
                                }
                            }
                        }
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Configured Num Extended rates: %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut ((*(config)).extended_rates).numRates)) as *const u8)) as i32));
                        qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut ((*(config)).extended_rates).rate)) as *mut u8)) as *mut core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((*(config)).extended_rates).numRates)) as *const u8)) as i32));
                    }
                    (*(config)).require_h2e = ((0 as i32)) != 0;
                    wlan_hdd_check_h2e((((((&raw mut (*(config)).supported_rates)) as *mut sSirMacRateSet)) as *const sSirMacRateSet), (((&raw mut (*(config)).require_h2e)) as *mut bool));
                    wlan_hdd_check_h2e((((((&raw mut (*(config)).extended_rates)) as *mut sSirMacRateSet)) as *const sSirMacRateSet), (((&raw mut (*(config)).require_h2e)) as *mut bool));
                }
                ret = wlan_hdd_update_rnrie(beacon, config, link_info);
                if ((ret) != ((0 as i32))) {
                    break '__lbl_error;
                }
                if (!(cds_is_sub_20_mhz_enabled())) {
                    wlan_hdd_set_sap_hwmode(link_info);
                }
                qdf_status = ((wlan_hdd_mlo_update(link_info)) as i32);
                if (((0 as i32)) != (qdf_status)) {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                qdf_status = ((ucfg_mlme_get_vht_for_24ghz((*(hdd_ctx)).psoc, (((&raw mut (bval))) as *mut bool))) as i32);
                if (((0 as i32)) != (qdf_status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vht_for_24ghz\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                }
                if (((((((wlan_reg_is_24ghz_ch_freq((*(config)).chan_freq)) as i32)) != 0) && ((((bval) as i32)) != 0))) && ((((((*(config)).SapHw_mode) == ((((16 as i32)) as u32)))) || ((((*(config)).SapHw_mode) == ((((64 as i32)) as u32))))))) {
                    (*(config)).SapHw_mode = (((256 as i32)) as u32);
                }
                if (((((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) && ((((sap_force_11n_for_11ac) as i32)) != 0))) || ((((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))) && ((((go_force_11n_for_11ac) as i32)) != 0)))) {
                    if (((((*(config)).SapHw_mode) == ((((256 as i32)) as u32)))) || ((((*(config)).SapHw_mode) == ((((512 as i32)) as u32))))) {
                        (*(config)).SapHw_mode = (((16 as i32)) as u32);
                    }
                }
                wlan_hdd_update_ll_lt_sap_configs((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, config);
                (*(config)).sap_orig_hw_mode = (*(config)).SapHw_mode;
                reg_phy_mode = csr_convert_to_reg_phy_mode((*(config)).SapHw_mode, (*(config)).chan_freq);
                updated_phy_mode = wlan_reg_get_max_phymode((*(hdd_ctx)).pdev, reg_phy_mode, (*(config)).chan_freq);
                (*(config)).SapHw_mode = csr_convert_from_reg_phy_mode(updated_phy_mode);
                if (((*(config)).sap_orig_hw_mode) != ((*(config)).SapHw_mode)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Vdev %d orig phymode %d new phymode %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (*(config)).sap_orig_hw_mode, (*(config)).SapHw_mode);
                }
                qdf_mem_zero(((sme_config) as *mut core::ffi::c_void), (((1252u64)) as u32));
                sme_get_config_param(mac_handle, sme_config);
                ((*(sme_config)).csr_config).WMMSupportMode = (0 as u32);
                ie = wlan_get_vendor_ie_ptr_from_oui(((b"\x00P\xef\xbf\xbd\x02\x01\0".as_ptr()) as *const u8), (((5 as i32)) as u8), (((*(beacon)).tail) as *const u8), (((*(beacon)).tail_len) as u16));
                if (((!(!(ie).is_null()))) && ((((((((*(config)).SapHw_mode) == ((((2 as i32)) as u32)))) || ((((*(config)).SapHw_mode) == ((((8 as i32)) as u32)))))) || ((((*(config)).SapHw_mode) == ((((4 as i32)) as u32))))))) {
                    ((*(sme_config)).csr_config).WMMSupportMode = (((2 as i32)) as u32);
                }
                sme_update_config(mac_handle, sme_config);
                if (((((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) && ((((sap_force_11n_for_11ac) as i32)) != 0))) || ((((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))) && ((((go_force_11n_for_11ac) as i32)) != 0)))) {
                    if (((*(config)).ch_width_orig) > ((((1 as i32)) as u32))) {
                        (*(config)).ch_width_orig = (((1 as i32)) as u32);
                    }
                }
                if (wlan_hdd_setup_driver_overrides(adapter)) != 0 {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                ((*(config)).ch_params).ch_width = (*(config)).ch_width_orig;
                if sap_phymode_is_eht((*(config)).SapHw_mode) {
                    wlan_reg_set_create_punc_bitmap((((&raw mut (*(config)).ch_params)) as *mut ch_params), ((1 as i32)) != 0);
                }
                if ((((((*(config)).ch_params).ch_width) == ((((4 as i32)) as u32)))) && ((((ucfg_mlme_get_restricted_80p80_bw_supp((*(hdd_ctx)).psoc)) as i32)) != 0)) {
                    if (!(((((((((((*(config)).ch_params).center_freq_seg0) as i32)) == ((138 as i32)))) && (((((((*(config)).ch_params).center_freq_seg1) as i32)) == ((155 as i32)))))) || (((((((((*(config)).ch_params).center_freq_seg1) as i32)) == ((138 as i32)))) && (((((((*(config)).ch_params).center_freq_seg0) as i32)) == ((155 as i32))))))))) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Falling back to 80 from 80p80 as non supported freq_seq0 %d and freq_seq1 %d\0".as_ptr()) as *const u8), ((*(config)).ch_params).mhz_freq_seg0, ((*(config)).ch_params).mhz_freq_seg1);
                        ((*(config)).ch_params).center_freq_seg1 = (0 as u8);
                        ((*(config)).ch_params).mhz_freq_seg1 = (0 as u32);
                        (*(config)).ch_width_orig = (((2 as i32)) as u32);
                        ((*(config)).ch_params).ch_width = (*(config)).ch_width_orig;
                    }
                }
                wlan_reg_set_channel_params_for_pwrmode((*(hdd_ctx)).pdev, (*(config)).chan_freq, (*(config)).sec_ch_freq, (((&raw mut (*(config)).ch_params)) as *mut ch_params), (0 as i32));
                if (((0 as i32)) != (wlan_hdd_cfg80211_update_apies(link_info))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP Not able to set AP IEs\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d SAP mac:%pM SSID: %.*s BCNINTV:%d Freq:%d freq_seg0:%d freq_seg1:%d ch_width:%d HW mode:%d privacy:%d akm:%d acs_mode:%d acs_dfs_mode %d dtim period:%d MFPC %d, MFPR %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (((&raw mut ((*(adapter)).mac_addr).bytes)) as *mut u8), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(config)).SSIDinfo).ssid)) as *mut sap_SSID)).length)) as *const u8)) as i32), (((&raw mut (*(((&raw mut ((*(config)).SSIDinfo).ssid)) as *mut sap_SSID)).ssId)) as *mut u8), (((*(config)).beacon_int) as i32), (*(config)).chan_freq, ((*(config)).ch_params).mhz_freq_seg0, ((*(config)).ch_params).mhz_freq_seg1, ((*(config)).ch_params).ch_width, (*(config)).SapHw_mode, (((*(config)).privacy) as i32), (*(config)).authType, ((((*(config)).acs_cfg).acs_mode) as i32), (*(config)).acs_dfs_mode, (((*(config)).dtim_period) as i32), ((mfp_capable) as i32), ((mfp_required) as i32));
                mutex_lock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
                if cds_is_driver_unloading() {
                    mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: The driver is unloading, ignore the bss starting\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
                    wlansap_reset_sap_config_add_ie(config, (((5 as i32)) as u32));
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d Bss Already started...Ignore the request\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
                    ret = (0 as i32);
                    break '__lbl_free;
                }
                pm_con_mode = policy_mgr_qdf_opmode_to_pm_con_mode((*(hdd_ctx)).psoc, (*(adapter)).device_mode, (*(link_info)).vdev_id);
                if (((((check_for_concurrency) as i32)) != 0) && ((!((policy_mgr_mode_specific_connection_count((*(hdd_ctx)).psoc, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)))) {
                    if (!(policy_mgr_allow_concurrency((*(hdd_ctx)).psoc, pm_con_mode, (*(config)).chan_freq, (((3 as i32)) as u32), policy_mgr_get_conc_ext_flags(vdev, ((0 as i32)) != 0), (*(link_info)).vdev_id))) {
                        mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: This concurrency combination is not allowed\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_error;
                    }
                }
                if (!(hdd_set_connection_in_progress(((1 as i32)) != 0))) {
                    mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d Can't start BSS: set connection in progress failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                (*(config)).persona = (*(adapter)).device_mode;
                sap_event_callback = Some(hdd_hostapd_sap_event_cb);
                (*(ap_ctx)).dfs_cac_block_tx = ((1 as i32)) != 0;
                set_bit((((2 as i32)) as i64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *mut u64));
                ucfg_dp_set_dfs_cac_tx(vdev, ((1 as i32)) != 0);
                qdf_event_reset((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt));
                sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
                if (!(!(sap_ctx).is_null())) {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                if (!(policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, (((*(link_info)).vdev_id) as u32)))) {
                    hdd_abort_non_sap_scan_all_adapters(hdd_ctx);
                }
                status = ((wlansap_start_bss(sap_ctx, sap_event_callback, config)) as i32);
                if (!((((0 as i32)) == (status)))) {
                    mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
                    hdd_set_connection_in_progress(((0 as i32)) != 0);
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP (%d) Start Bss fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                qdf_status = ((qdf_wait_single_event((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt), (((13000 as i32)) as u32))) as i32);
                wlansap_reset_sap_config_add_ie(config, (((5 as i32)) as u32));
                if (((((0 as i32)) != (qdf_status))) || ((((0 as u32)) != ((*(hostapd_state)).qdf_status)))) {
                    mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
                    if (((0 as i32)) != (qdf_status)) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d, Wait for start BSS failed status %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), qdf_status);
                    } else {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d Start BSS failed status %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (*(hostapd_state)).qdf_status);
                    }
                    hdd_set_connection_in_progress(((0 as i32)) != 0);
                    sme_get_command_q_status(mac_handle);
                    wlansap_stop_bss((*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context);
                    if (((!(cds_is_driver_recovering()))) && ((((0 as i32)) != (qdf_status)))) {
                        {
                        }
                    }
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                set_bit((((1 as i32)) as i64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *mut u64));
                mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
                hdd_wmm_dscp_initial_state(adapter);
                if (((*(hostapd_state)).bss_state) == ((((1 as i32)) as u32))) {
                    policy_mgr_incr_active_session((*(hdd_ctx)).psoc, (*(adapter)).device_mode, (*(link_info)).vdev_id, ((1 as i32)) != 0);
                    hdd_green_ap_start_state_mc(hdd_ctx, (*(adapter)).device_mode, ((1 as i32)) != 0);
                    wlan_set_sap_user_config_freq(vdev, user_config_freq);
                }
                wlan_hdd_dhcp_offload_enable(link_info);
                ucfg_p2p_status_start_bss(vdev);
                hdd_unsafe_channel_restart_sap(hdd_ctx);
                ucfg_ftm_time_sync_update_bss_state(vdev, (0 as u32));
                hdd_set_connection_in_progress(((0 as i32)) != 0);
                policy_mgr_process_force_scc_for_nan((*(hdd_ctx)).psoc);
                ret = (0 as i32);
                break '__lbl_free;
            } // label: error
            wlan_hdd_mlo_reset(link_info);
            if (((((indoor_chnl_marking) as i32)) != 0) && ((((*(adapter)).device_mode) == ((((1 as i32)) as u32))))) {
                hdd_update_indoor_channel(hdd_ctx, ((0 as i32)) != 0);
                sme_update_channel_list(mac_handle);
            }
            clear_bit((((2 as i32)) as i64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *mut u64));
            qdf_atomic_set((((&raw mut (*(ap_ctx)).acs_in_progress)) as *mut atomic_t), (0 as i32));
            wlansap_reset_sap_config_add_ie(config, (((5 as i32)) as u32));
        } // label: free
        wlan_twt_concurrency_update(hdd_ctx);
        if deliver_start_evt {
            (evt_data).status = (0 as u32);
            if ((ret) < ((0 as i32))) {
                (evt_data).status = (((16 as i32)) as u32);
            }
            status = ((ucfg_if_mgr_deliver_event(vdev, (((6 as i32)) as u32), (((&raw mut (evt_data))) as *mut if_mgr_event_data))) as i32);
            if (!((((0 as i32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: start bss complete failed!!\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
            }
        }
        __qdf_mem_free(((sme_config) as *mut core::ffi::c_void));
    } // label: objmgr_vdev_put
    __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"wlan_hdd_cfg80211_start_bss\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 8074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_destroy_acs_timer(mut adapter: *mut hdd_adapter) -> i32 {
    let mut ap_ctx: *mut hdd_ap_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx);
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    if (!((*(ap_ctx)).vendor_acs_timer_initialized)) {
        return (0 as i32);
    }
    (*(ap_ctx)).vendor_acs_timer_initialized = ((0 as i32)) != 0;
    clear_bit((((3 as i32)) as i64), (((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as *mut u64));
    if (((((21 as i32)) as u32)) == (((*(ap_ctx)).vendor_acs_timer).state)) {
        qdf_status = qdf_mc_timer_stop((((&raw mut (*(ap_ctx)).vendor_acs_timer)) as *mut qdf_mc_timer_s));
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to stop ACS timer\0".as_ptr()) as *const u8), ((b"hdd_destroy_acs_timer\0".as_ptr()) as *const u8));
        }
    }
    if !(((*(ap_ctx)).vendor_acs_timer).user_data).is_null() {
        __qdf_mem_free(((*(ap_ctx)).vendor_acs_timer).user_data);
    }
    qdf_mc_timer_destroy((((&raw mut (*(ap_ctx)).vendor_acs_timer)) as *mut qdf_mc_timer_s));
    return (0 as i32);
}

// source line 8100
unsafe extern "C" fn hdd_check_ap_assist_dfs_group_start_req(mut link_info: *mut wlan_hdd_link_info, mut ie: *const u8, mut ie_len: u16, mut freq: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut is_dfs_master: bool = false;
    let mut is_fw_cap: bool = false;
    let mut is_valid_ap_assist: bool = false;
    let mut is_go_dfs_owner: bool = false;
    let mut ap_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_vdev_ref: {
        is_dfs_master = ((0 as i32)) != 0;
        is_fw_cap = ((0 as i32)) != 0;
        is_valid_ap_assist = ((0 as i32)) != 0;
        is_go_dfs_owner = ((0 as i32)) != 0;
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_check_ap_assist_dfs_group_start_req\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return (((4 as i32)) as u32);
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            status = (((4 as i32)) as u32);
            break '__lbl_vdev_ref;
        }
        psoc = wlan_pdev_get_psoc(pdev);
        ucfg_mlme_get_dfs_master_capability(psoc, (((&raw mut (is_dfs_master))) as *mut bool));
        if is_dfs_master {
            __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Driver is DFS Master Cap so ignore checks\0".as_ptr()) as *const u8));
            status = (0 as u32);
            break '__lbl_vdev_ref;
        }
        is_fw_cap = ucfg_p2p_fw_support_ap_assist_dfs_group(psoc);
        status = ucfg_p2p_extract_ap_assist_dfs_params(vdev, ie, ie_len, ((1 as i32)) != 0, freq, ((1 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Error parsing P2P2 IE\0".as_ptr()) as *const u8));
            break '__lbl_vdev_ref;
        }
        status = ucfg_p2p_get_ap_assist_dfs_params(vdev, (((&raw mut (is_go_dfs_owner))) as *mut bool), (((&raw mut (is_valid_ap_assist))) as *mut bool), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (((&raw mut (ap_bssid))) as *mut qdf_mac_addr), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
        if (((((((is_go_dfs_owner) as i32)) != 0) || ((!(is_valid_ap_assist))))) || ((!(is_fw_cap)))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"error GO DFS owner %d, FW CAP %d\0".as_ptr()) as *const u8), ((is_go_dfs_owner) as i32), ((is_fw_cap) as i32));
            status = (((16 as i32)) as u32);
            break '__lbl_vdev_ref;
        }
        status = ucfg_p2p_check_ap_assist_dfs_group_go(vdev);
    } // label: vdev_ref
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_check_ap_assist_dfs_group_start_req\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 8166
unsafe extern "C" fn __wlan_hdd_cfg80211_stop_ap(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut link_id: i32) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    let mut update_ie: sSirUpdateIE = core::mem::zeroed::<sSirUpdateIE>();
    let mut ret: i32 = 0 as i32;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut hostapd_state: *mut hdd_hostapd_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_hostapd_state);
    '__lbl_exit: {
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        status = (((16 as i32)) as u32);
        qdf_status = (((16 as i32)) as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
        link_info = hdd_get_link_info_by_link_id(adapter, link_id);
        if (!(!(link_info).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid link_info\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            break '__lbl_exit;
        }
        if (*(hdd_ctx)).is_wiphy_suspended {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"wiphy is suspended\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if (((*(hdd_ctx)).driver_status) == ((((2 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Driver module is closed; dropping request\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"__wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8))) != 0 {
            break '__lbl_exit;
        }
        qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((28 as i32)) as u16), (*(link_info)).vdev_id, (*(adapter)).device_mode);
        if (!((((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: stop ap is given on device modes other than SAP/GO. Hence return\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        status = policy_mgr_reset_sap_mandatory_channels((*(hdd_ctx)).psoc);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to reset mandatory channels\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
        }
        hdd_abort_ongoing_sta_sae_connection(hdd_ctx);
        clear_bit((((2 as i32)) as i64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *mut u64));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Event flags 0x%lx(%s) Device_mode %s(%d)\0".as_ptr()) as *const u8), (*(adapter)).event_flags, (((&raw mut (*((*(adapter)).dev)).name)) as *mut u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
        if (((*(adapter)).device_mode) == ((((1 as i32)) as u32))) {
            if policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, (((*(link_info)).vdev_id) as u32)) {
                wlan_ll_sap_switch_bearer_on_stop_ap((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
            }
            wlan_hdd_del_station(adapter, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
            mac_handle = (*(hdd_ctx)).mac_handle;
            status = wlan_hdd_flush_pmksa_cache(link_info);
        }
        policy_mgr_flush_deferred_csa((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
        cds_flush_work((((((&raw mut (*(link_info)).sap_stop_bss_work)) as *mut work_struct)) as *mut core::ffi::c_void));
        (((*(ap_ctx)).sap_config).acs_cfg).acs_mode = (0 as u8);
        hdd_dcs_clear(adapter);
        qdf_atomic_set((((&raw mut (*(ap_ctx)).acs_in_progress)) as *mut atomic_t), (0 as i32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d Disabling queues\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
        wlan_hdd_netif_queue_control(adapter, (((4 as i32)) as u32), (((1 as i32)) as u32));
        wlan_hdd_cleanup_actionframe(link_info);
        wlan_hdd_cleanup_remain_on_channel_ctx(link_info);
        if (((((!(policy_mgr_is_hw_dbs_capable((*(hdd_ctx)).psoc)))) && ((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))))) && ((!(policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, (((*(link_info)).vdev_id) as u32)))))) {
            ucfg_twt_cfg_reset_responder((*(hdd_ctx)).psoc);
        }
        mutex_lock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            hostapd_state = (((&raw mut (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).hostapd_state)) as *mut hdd_hostapd_state);
            hdd_place_marker(adapter, ((b"TRY TO STOP\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            qdf_event_reset((((&raw mut (*(hostapd_state)).qdf_stop_bss_event)) as *mut qdf_evt));
            status = wlansap_stop_bss((*(ap_ctx)).sap_context);
            if (((0 as u32)) == (status)) {
                qdf_status = qdf_wait_single_event((((&raw mut (*(hostapd_state)).qdf_stop_bss_event)) as *mut qdf_evt), (((18000 as i32)) as u32));
                if (!((((0 as u32)) == (qdf_status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf wait for single_event failed!!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
                    hdd_place_marker(adapter, ((b"STOP with FAILURE\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
                    hdd_sap_indicate_disconnect_for_sta(adapter);
                    {
                        {
                        }
                    }
                }
            }
            clear_bit((((1 as i32)) as i64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *mut u64));
            policy_mgr_decr_session_set_pcl((*(hdd_ctx)).psoc, (*(adapter)).device_mode, (*(link_info)).vdev_id);
            hdd_green_ap_start_state_mc(hdd_ctx, (*(adapter)).device_mode, ((0 as i32)) != 0);
            wlan_twt_concurrency_update(hdd_ctx);
            wlan_set_sap_user_config_freq((*(link_info)).vdev, (0 as u32));
            status = ucfg_if_mgr_deliver_event((*(link_info)).vdev, (((8 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut if_mgr_event_data));
            if (!((((0 as u32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Stopping the BSS failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
                break '__lbl_exit;
            }
            __qdf_mem_free((((*(ap_ctx)).beacon) as *mut core::ffi::c_void));
            (*(ap_ctx)).beacon = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
        } else {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"SAP already down\0".as_ptr()) as *const u8));
            mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
            break '__lbl_exit;
        }
        mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
        mac_handle = (*(hdd_ctx)).mac_handle;
        if ucfg_pre_cac_is_active((*(hdd_ctx)).psoc) {
            ucfg_pre_cac_clean_up((*(hdd_ctx)).psoc);
        }
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Stopping the BSS\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        qdf_copy_macaddr((((&raw mut (update_ie).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        (update_ie).vdev_id = (((*(link_info)).vdev_id) as u16);
        (update_ie).ieBufferlength = (0 as u16);
        (update_ie).pAdditionIEBuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (update_ie).append = ((1 as i32)) != 0;
        (update_ie).notify = ((1 as i32)) != 0;
        if ((sme_update_add_ie(mac_handle, (((&raw mut (update_ie))) as *mut sSirUpdateIE), (((1 as i32)) as u32))) == ((((16 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not pass on PROBE_RSP_BCN data to PE\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
        }
        if ((sme_update_add_ie(mac_handle, (((&raw mut (update_ie))) as *mut sSirUpdateIE), (((3 as i32)) as u32))) == ((((16 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not pass on ASSOC_RSP data to PE\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
        }
        wlan_hdd_reset_prob_rspies(link_info);
        hdd_destroy_acs_timer(adapter);
        ucfg_p2p_status_stop_bss((*(link_info)).vdev);
        ucfg_ftm_time_sync_update_bss_state((*(link_info)).vdev, (((1 as i32)) as u32));
    } // label: exit
    __qdf_mem_free((((*(ap_ctx)).beacon) as *mut core::ffi::c_void));
    (*(ap_ctx)).beacon = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    if (((0 as u32)) == (status)) {
        hdd_place_marker(adapter, ((b"STOP with SUCCESS\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    } else {
        hdd_place_marker(adapter, ((b"STOP with FAILURE\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 8395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_stop_ap(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut link_id: u32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return (0 as i32);
    }
    errno = __wlan_hdd_cfg80211_stop_ap(wiphy, dev, ((link_id) as i32));
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_stop_ap\0".as_ptr()) as *const u8));
    return errno;
}

// source line 8451
#[inline(always)]
unsafe extern "C" fn ieee80211_channel_band(mut chan: *const ieee80211_channel) -> u32 {
    return (*(chan)).band;
}

// source line 8484
unsafe extern "C" fn hdd_get_data_rate_from_rate_mask(mut wiphy: *mut wiphy, mut band: u32, mut bit_rate_mask: *mut cfg80211_bitrate_mask) -> u16 {
    let mut sband: *mut ieee80211_supported_band = (*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band) as isize));
    let mut sband_n_bitrates: i32 = 0 as i32;
    let mut sband_bitrates: *mut ieee80211_rate = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_rate);
    let mut i: i32 = 0 as i32;
    if !(sband).is_null() {
        sband_bitrates = (*(sband)).bitrates;
        sband_n_bitrates = (*(sband)).n_bitrates;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (sband_n_bitrates))) { break '__kf_loop_1; }
                if ((((*((((&raw mut (*(bit_rate_mask)).control)) as *mut __anon_rec_0f34f16f0982)).wrapping_offset((band) as isize))).legacy) == ((((((1 as i32)) << ((i) as u32))) as u32))) {
                    return ((*(sband_bitrates).wrapping_offset((i) as isize))).bitrate;
                }
            }
        }
    }
    return (0 as u16);
}

// source line 8517
unsafe extern "C" fn hdd_update_beacon_rate(mut link_info: *mut wlan_hdd_link_info, mut wiphy: *mut wiphy, mut params: *mut cfg80211_ap_settings) {
    let mut ap_ctx: *mut hdd_ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    let mut beacon_rate_mask: *mut cfg80211_bitrate_mask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_bitrate_mask);
    let mut band: u32 = ieee80211_channel_band(((((*(params)).chandef).chan) as *const ieee80211_channel));
    beacon_rate_mask = (((&raw mut (*(params)).beacon_rate)) as *mut cfg80211_bitrate_mask);
    if (((*((((&raw mut (*(beacon_rate_mask)).control)) as *mut __anon_rec_0f34f16f0982)).wrapping_offset((band) as isize))).legacy) != 0 {
        ((*(ap_ctx)).sap_config).beacon_tx_rate = hdd_get_data_rate_from_rate_mask(wiphy, band, beacon_rate_mask);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"beacon mask value %u, rate %hu\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(params)).beacon_rate).control)) as *mut __anon_rec_0f34f16f0982)).wrapping_offset(((0 as i32)) as isize))).legacy, ((((*(ap_ctx)).sap_config).beacon_tx_rate) as i32));
    }
}

// source line 8555
unsafe extern "C" fn wlan_hdd_get_sap_ch_params(mut hdd_ctx: *mut hdd_context, mut vdev_id: u8, mut freq: u32, mut ch_params: *mut ch_params) -> u32 {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (((!(!(hdd_ctx).is_null()))) || ((!(!(ch_params).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid hdd_ctx or ch_params\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_sap_ch_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (!(!(link_info).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (!(wlan_sap_get_ch_params((*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context, ch_params))) {
        wlan_reg_set_channel_params_for_pwrmode((*(hdd_ctx)).pdev, freq, (0 as u32), ch_params, (0 as i32));
    }
    return (0 as u32);
}

// source line 8590
unsafe extern "C" fn wlan_hdd_is_ap_ap_force_scc_override(mut link_info: *mut wlan_hdd_link_info, mut chandef: *mut cfg80211_chan_def, mut new_chandef: *mut cfg80211_chan_def) -> bool {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut channel_type: u32 = 0 as u32;
    let mut con_vdev_id: u8 = (((255 as i32)) as u8);
    let mut con_freq: u32 = (0 as u32);
    let mut ieee_chan: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    let mut freq: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut opmode: u32 = 0 as u32;
    if (((!(!(hdd_ctx).is_null()))) || ((!(!(chandef).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd context or chandef is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_is_ap_ap_force_scc_override\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    freq = (*((*(chandef)).chan)).center_freq;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"wlan_hdd_is_ap_ap_force_scc_override\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get vdev\0".as_ptr()) as *const u8), ((b"wlan_hdd_is_ap_ap_force_scc_override\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if policy_mgr_is_ap_ap_mcc_allow((*(hdd_ctx)).psoc, (*(hdd_ctx)).pdev, vdev, freq, hdd_map_nl_chan_width((*(chandef)).width), (((&raw mut (con_vdev_id))) as *mut u8), (((&raw mut (con_freq))) as *mut u32)) {
        __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"wlan_hdd_is_ap_ap_force_scc_override\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"wlan_hdd_is_ap_ap_force_scc_override\0".as_ptr()) as *const u8));
    if ((((opmode) == ((((1 as i32)) as u32)))) && ((((hdd_handle_p2p_go_for_3rd_ap_conc(hdd_ctx, freq)) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    if (!((con_freq) != 0)) {
        return ((0 as i32)) != 0;
    }
    ieee_chan = ieee80211_get_channel((*(hdd_ctx)).wiphy, ((con_freq) as i32));
    if (!(!(ieee_chan).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel conversion failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_is_ap_ap_force_scc_override\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    status = wlan_hdd_get_sap_ch_params(hdd_ctx, con_vdev_id, con_freq, (((&raw mut (ch_params))) as *mut ch_params));
    if (((0 as u32)) != (status)) {
        return ((0 as i32)) != 0;
    }
    match (((((ch_params).sec_ch_offset) as i32)) as i128) {
        0 => '__kf_sw_1: {
            channel_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            channel_type = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            channel_type = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            channel_type = (0 as u32);
            break '__kf_sw_1;
        },
    }
    cfg80211_chandef_create(new_chandef, ieee_chan, channel_type);
    match (((ch_params).ch_width) as i128) {
        2 => '__kf_sw_2: {
            (*(new_chandef)).width = (((3 as i32)) as u32);
            break '__kf_sw_2;
        },
        4 => '__kf_sw_2: {
            (*(new_chandef)).width = (((4 as i32)) as u32);
            if ((ch_params).mhz_freq_seg1) != 0 {
                (*(new_chandef)).center_freq2 = (ch_params).mhz_freq_seg1;
            }
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            (*(new_chandef)).width = (((5 as i32)) as u32);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            break '__kf_sw_2;
        },
    }
    wlan_hdd_set_chandef_width(new_chandef, (ch_params).ch_width);
    if (((((((((ch_params).ch_width) == ((((2 as i32)) as u32)))) || ((((ch_params).ch_width) == ((((4 as i32)) as u32)))))) || ((((ch_params).ch_width) == ((((3 as i32)) as u32)))))) || ((((wlan_hdd_is_chwidth_320mhz((ch_params).ch_width)) as i32)) != 0)) {
        if ((ch_params).mhz_freq_seg0) != 0 {
            (*(new_chandef)).center_freq1 = (ch_params).mhz_freq_seg0;
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"override AP freq %d to first AP(vdev_id %d) center_freq:%d width:%d freq1:%d freq2:%d \0".as_ptr()) as *const u8), freq, ((con_vdev_id) as i32), (*((*(new_chandef)).chan)).center_freq, (*(new_chandef)).width, (*(new_chandef)).center_freq1, (*(new_chandef)).center_freq2);
    return ((1 as i32)) != 0;
}

// source line 8694
unsafe extern "C" fn wlan_hdd_post_start_ap_failed(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut params: *mut cfg80211_ap_settings) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (*(adapter)).deflink;
    let mut status: i32 = 0 as i32;
    if (((*(adapter)).magic) != ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD adapter magic is invalid\0".as_ptr()) as *const u8), ((b"wlan_hdd_post_start_ap_failed\0".as_ptr()) as *const u8));
        return ((19 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_post_start_ap_failed\0".as_ptr()) as *const u8));
    if (status) != 0 {
        return status;
    }
    if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"wlan_hdd_post_start_ap_failed\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    ucfg_policy_mgr_post_ap_start_failed((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
    return (0 as i32);
}

// source line 8748
#[inline(always)]
unsafe extern "C" fn hdd_sap_nan_check_and_disable_unsupported_ndi(mut psoc: *mut wlan_objmgr_psoc, mut force: bool) -> u32 {
    return ucfg_nan_check_and_disable_unsupported_ndi(psoc, force);
}

// source line 8759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_configure_twt_responder(mut hdd_ctx: *mut hdd_context, mut twt_responder: bool, mut vdev_id: u8) {
    let mut twt_res_svc_cap: bool = false;
    let mut enable_twt: bool = false;
    let mut twt_res_cfg: bool = false;
    let mut reason: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    enable_twt = ucfg_twt_cfg_is_twt_enabled((*(hdd_ctx)).psoc);
    ucfg_twt_get_responder((*(hdd_ctx)).psoc, (((&raw mut (twt_res_svc_cap))) as *mut bool));
    mode = wlan_get_opmode_from_vdev_id((*(hdd_ctx)).pdev, vdev_id);
    if (((((!(policy_mgr_is_hw_dbs_capable((*(hdd_ctx)).psoc)))) && (((mode) == ((((1 as i32)) as u32)))))) && ((!(policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, ((vdev_id) as u32)))))) {
        ucfg_twt_cfg_set_responder((*(hdd_ctx)).psoc, ((0 as i32)) != 0);
    }
    ucfg_twt_cfg_get_responder((*(hdd_ctx)).psoc, (((&raw mut (twt_res_cfg))) as *mut bool));
    if (((!(twt_res_cfg))) && ((!(twt_responder)))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"TWT responder already disable, skip\0".as_ptr()) as *const u8));
        return;
    }
    ucfg_twt_cfg_set_responder((*(hdd_ctx)).psoc, ((if ((((twt_res_svc_cap) as i32)) < ((((((((((enable_twt) as i32)) != 0) && ((((twt_responder) as i32)) != 0))) && ((((twt_res_cfg) as i32)) != 0))) as i32))) { ((twt_res_svc_cap) as i32) } else { (((((((((enable_twt) as i32)) != 0) && ((((twt_responder) as i32)) != 0))) && ((((twt_res_cfg) as i32)) != 0))) as i32) })) != 0);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"cfg80211 TWT responder: %d, enable twt: %d, twt_res_cfg: %d\0".as_ptr()) as *const u8), ((twt_responder) as i32), ((enable_twt) as i32), ((twt_res_cfg) as i32));
    if (((((((enable_twt) as i32)) != 0) && ((((twt_responder) as i32)) != 0))) && ((((twt_res_cfg) as i32)) != 0)) {
        hdd_send_twt_responder_enable_cmd(hdd_ctx, vdev_id);
    } else {
        reason = (0 as u32);
        hdd_send_twt_responder_disable_cmd(hdd_ctx, reason, vdev_id);
    }
}

// source line 8802
unsafe extern "C" fn wlan_hdd_update_twt_responder(mut adapter: *mut hdd_adapter, mut params: *mut cfg80211_ap_settings) {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    ((((*((*(adapter)).deflink)).session).ap).sap_config).cfg80211_twt_responder = (*(params)).twt_responder;
    wlan_hdd_configure_twt_responder(hdd_ctx, (*(params)).twt_responder, (*((*(adapter)).deflink)).vdev_id);
}

// source line 8881
unsafe extern "C" fn hdd_update_he_obss_pd(mut link_info: *mut wlan_hdd_link_info, mut params: *mut cfg80211_ap_settings) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut obss_pd: *mut ieee80211_he_obss_pd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_he_obss_pd);
    let mut sr_device_modes: u8 = 0 as u8;
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    ucfg_mlme_get_sr_enable_modes((*(hdd_ctx)).psoc, (((&raw mut (sr_device_modes))) as *mut u8));
    if (!((((((sr_device_modes) as i32)) & ((((1 as i32)) << (((*((*(link_info)).adapter)).device_mode) as u32))))) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"SR operation not allowed for mode %d\0".as_ptr()) as *const u8), (*((*(link_info)).adapter)).device_mode);
        return;
    }
    if (((!(!(params).is_null()))) || ((!(((*(params)).he_obss_pd).enable)))) {
        return;
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"hdd_update_he_obss_pd\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return;
    }
    obss_pd = (((&raw mut (*(params)).he_obss_pd)) as *mut ieee80211_he_obss_pd);
    ucfg_spatial_reuse_set_sr_config(vdev, (*(obss_pd)).sr_ctrl, (*(obss_pd)).non_srg_max_offset);
    ucfg_spatial_reuse_set_sr_enable(vdev, (*(obss_pd)).enable);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"obss_pd_enable: %d, sr_ctrl: %d, non_srg_max_offset: %d\0".as_ptr()) as *const u8), (((*(obss_pd)).enable) as i32), (((*(obss_pd)).sr_ctrl) as i32), (((*(obss_pd)).non_srg_max_offset) as i32));
    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"hdd_update_he_obss_pd\0".as_ptr()) as *const u8));
}

// source line 8919
unsafe extern "C" fn hdd_update_param_chandef(mut link_info: *mut wlan_hdd_link_info, mut chandef: *mut cfg80211_chan_def) {
    let mut chan: *mut wlan_channel = wlan_vdev_get_active_channel((*(link_info)).vdev);
    if (!(!(chan).is_null())) {
        return;
    }
    hdd_create_chandef((*(link_info)).adapter, chan, chandef);
}

// source line 8944
unsafe extern "C" fn wlan_hdd_go_5ghz_mcc_160_bw_override(mut link_info: *mut wlan_hdd_link_info, mut chandef: *mut cfg80211_chan_def, mut new_chandef: *mut cfg80211_chan_def) -> bool {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut freq: u32 = 0 as u32;
    let mut channel_type: u32 = 0 as u32;
    let mut ieee_chan: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    if (((((((!(!(hdd_ctx).is_null()))) || ((!(!(chandef).is_null()))))) || ((!(!(new_chandef).is_null()))))) || ((!(!((*(chandef)).chan).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd context or chandef is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_go_5ghz_mcc_160_bw_override\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    freq = (*((*(chandef)).chan)).center_freq;
    if (((!(wlan_reg_is_5ghz_ch_freq(freq)))) || ((((((*(chandef)).width) != ((((4 as i32)) as u32)))) && ((((*(chandef)).width) != ((((5 as i32)) as u32))))))) {
        return ((0 as i32)) != 0;
    }
    if wlan_reg_is_dfs_for_freq((*(hdd_ctx)).pdev, freq) {
        return ((0 as i32)) != 0;
    }
    if policy_mgr_go_scc_enforced((*(hdd_ctx)).psoc) {
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_will_freq_lead_to_mcc((*(hdd_ctx)).psoc, freq))) {
        return ((0 as i32)) != 0;
    }
    ieee_chan = ieee80211_get_channel((*(hdd_ctx)).wiphy, ((freq) as i32));
    if (!(!(ieee_chan).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d, freq %d get channel failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_go_5ghz_mcc_160_bw_override\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), freq);
        return ((0 as i32)) != 0;
    }
    qdf_mem_copy(((new_chandef) as *mut core::ffi::c_void), ((chandef) as *const core::ffi::c_void), (((48u64)) as u32));
    (ch_params).ch_width = (((2 as i32)) as u32);
    wlan_reg_set_channel_params_for_pwrmode((*(hdd_ctx)).pdev, freq, (0 as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
    match (((((ch_params).sec_ch_offset) as i32)) as i128) {
        0 => '__kf_sw_1: {
            channel_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            channel_type = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            channel_type = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            channel_type = (0 as u32);
            break '__kf_sw_1;
        },
    }
    cfg80211_chandef_create(new_chandef, ieee_chan, channel_type);
    if (((ch_params).ch_width) == ((((2 as i32)) as u32))) {
        (*(new_chandef)).width = (((3 as i32)) as u32);
        (*(new_chandef)).center_freq1 = (ch_params).mhz_freq_seg0;
        (*(new_chandef)).center_freq2 = (0 as u32);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Vdev %d, override SAP/GO freq %d's BW %d (f1 %d, f2 %d) to BW %d (f1 %d, f2 %d)\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (*((*(new_chandef)).chan)).center_freq, (*(chandef)).width, (*(chandef)).center_freq1, (*(chandef)).center_freq2, (*(new_chandef)).width, (*(new_chandef)).center_freq1, (*(new_chandef)).center_freq2);
    return ((1 as i32)) != 0;
}

// source line 9033
unsafe extern "C" fn __wlan_hdd_cfg80211_start_ap(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut params: *mut cfg80211_ap_settings) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut channel_width: u32 = 0 as u32;
    let mut status: i32 = 0 as i32;
    let mut sta_inactivity_timer: *mut sme_sta_inactivity_timeout = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_sta_inactivity_timeout);
    let mut mandt_chnl_list: u8 = 0 as u8;
    let mut freq: u32 = 0 as u32;
    let mut sta_cnt: u16 = 0 as u16;
    let mut sap_cnt: u16 = 0 as u16;
    let mut val: bool = false;
    let mut new_chandef: cfg80211_chan_def = core::mem::zeroed::<cfg80211_chan_def>();
    let mut chandef: *mut cfg80211_chan_def = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_chan_def);
    let mut srd_channel_allowed: bool = false;
    let mut disable_nan: bool = false;
    let mut vdev_opmode: u32 = 0 as u32;
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut i: u8 = 0 as u8;
    let mut intf_pm_mode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_id: i32 = 0 as i32;
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut ch_state: u32 = 0 as u32;
    let mut sub_20_ch_width: u32 = 0 as u32;
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    let mut p2p_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut p2p_link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut old: *mut hdd_beacon_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    let mut new: *mut hdd_beacon_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    let mut channel_type: u32 = 0 as u32;
    '__lbl_success: {
        '__lbl_err_start_bss: {
            adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
            mandt_chnl_list = (0 as u8);
            disable_nan = ((1 as i32)) != 0;
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            link_id = hdd_nb_get_link_id_from_params(((params) as *mut core::ffi::c_void), (((1 as i32)) as u32));
            link_info = hdd_get_link_info_by_link_id(adapter, link_id);
            if (!(!(link_info).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid link_info\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            clear_bit((((2 as i32)) as i64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *mut u64));
            if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((26 as i32)) as u16), (*(link_info)).vdev_id, (((*(params)).beacon_interval) as u32));
            if (((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32)) != ((*(adapter)).magic)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD adapter magic is invalid\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                return ((19 as i32)).wrapping_neg();
            }
            hdd_ctx = (*(adapter)).hdd_ctx;
            status = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
            if (((0 as i32)) != (status)) {
                return status;
            }
            ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
            sap_config = (((&raw mut (*(ap_ctx)).sap_config)) as *mut sap_config);
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s(vdevid-%d): START AP: mode %s(%d) %d bw %d(f1 %d, f2 %d) (5MHz %d 10MHz %d)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8), (((*(link_info)).vdev_id) as i32), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode, (*(((*(params)).chandef).chan)).center_freq, ((*(params)).chandef).width, ((*(params)).chandef).center_freq1, ((*(params)).chandef).center_freq2, ((cds_is_5_mhz_enabled()) as i32), ((cds_is_10_mhz_enabled()) as i32));
            status = ((ucfg_policy_mgr_pre_ap_start((*(hdd_ctx)).psoc, (*(link_info)).vdev_id)) as i32);
            if (((0 as i32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handle pre ap start failed %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8), status);
                return ((22 as i32)).wrapping_neg();
            }
            if (policy_mgr_is_hw_mode_change_in_progress((*(hdd_ctx)).psoc)) != 0 {
                status = ((policy_mgr_wait_for_connection_update((*(hdd_ctx)).psoc)) as i32);
                if (!((((0 as i32)) == (status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf wait for event failed!!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
            }
            hdd_reg_wait_for_country_change(hdd_ctx);
            channel_width = wlan_hdd_get_channel_bw(((*(params)).chandef).width);
            freq = (*(((*(params)).chandef).chan)).center_freq;
            if (((((wlan_reg_is_6ghz_chan_freq(((freq) as u16))) as i32)) != 0) && ((!(wlan_reg_is_6ghz_band_set((*(hdd_ctx)).pdev))))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 6 GHz band disabled.\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            chandef = (((&raw mut (*(params)).chandef)) as *mut cfg80211_chan_def);
            if (((((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))))) && ((((wlan_hdd_is_ap_ap_force_scc_override(link_info, chandef, (((&raw mut (new_chandef))) as *mut cfg80211_chan_def))) as i32)) != 0)) {
                chandef = (((&raw mut (new_chandef))) as *mut cfg80211_chan_def);
                freq = (*((*(chandef)).chan)).center_freq;
                channel_width = wlan_hdd_get_channel_bw((*(chandef)).width);
            }
            if (((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))) && ((((wlan_hdd_go_5ghz_mcc_160_bw_override(link_info, chandef, (((&raw mut (new_chandef))) as *mut cfg80211_chan_def))) as i32)) != 0)) {
                chandef = (((&raw mut (new_chandef))) as *mut cfg80211_chan_def);
                freq = (*((*(chandef)).chan)).center_freq;
                channel_width = wlan_hdd_get_channel_bw((*(chandef)).width);
            }
            intf_pm_mode = policy_mgr_qdf_opmode_to_pm_con_mode((*(hdd_ctx)).psoc, (*(adapter)).device_mode, (*((*(adapter)).deflink)).vdev_id);
            if (((0 as u32)) != (ucfg_policy_mgr_get_sap_mandt_chnl((*(hdd_ctx)).psoc, (((&raw mut (mandt_chnl_list))) as *mut u8)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get mandatory channel list\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
            }
            if (((((mandt_chnl_list) as i32)) != 0) && (((intf_pm_mode) == ((((1 as i32)) as u32))))) {
                policy_mgr_init_sap_mandatory_chan((*(hdd_ctx)).psoc, (*((*(chandef)).chan)).center_freq);
            }
            ((*(sap_config)).ch_params).center_freq_seg0 = cds_freq_to_chan((*(chandef)).center_freq1);
            ((*(sap_config)).ch_params).center_freq_seg1 = cds_freq_to_chan((*(chandef)).center_freq2);
            ((*(sap_config)).ch_params).mhz_freq_seg0 = (*(chandef)).center_freq1;
            ((*(sap_config)).ch_params).mhz_freq_seg1 = (*(chandef)).center_freq2;
            status = ((policy_mgr_is_sap_allowed_on_dfs_freq((*(hdd_ctx)).pdev, (*(link_info)).vdev_id, (*((*(chandef)).chan)).center_freq)) as i32);
            if (!((status) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            status = ((policy_mgr_is_sap_go_interface_allowed_on_indoor((*(hdd_ctx)).pdev, (*(link_info)).vdev_id, (*((*(chandef)).chan)).center_freq)) as i32);
            if (!((status) != 0)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"SAP start not allowed on indoor channel %d\0".as_ptr()) as *const u8), (*((*(chandef)).chan)).center_freq);
                return ((22 as i32)).wrapping_neg();
            }
            status = ((policy_mgr_is_multi_sap_allowed_on_same_band((*(hdd_ctx)).pdev, intf_pm_mode, (*((*(chandef)).chan)).center_freq)) as i32);
            if (!((status) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            vdev_opmode = wlan_vdev_mlme_get_opmode((*(link_info)).vdev);
            ucfg_mlme_get_srd_master_mode_for_vdev((*(hdd_ctx)).psoc, vdev_opmode, (((&raw mut (srd_channel_allowed))) as *mut bool));
            if (((!(srd_channel_allowed))) && ((((wlan_reg_is_etsi_srd_chan_for_freq((*(hdd_ctx)).pdev, freq)) as i32)) != 0)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev opmode %d not allowed on SRD channel.\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8), vdev_opmode);
                return ((22 as i32)).wrapping_neg();
            }
            if cds_is_sub_20_mhz_enabled() {
                sub_20_ch_width = (((8 as i32)) as u32);
                if (((((2 as i32)) as u32)) == (wlan_reg_get_channel_state_from_secondary_list_for_freq((*(hdd_ctx)).pdev, freq))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't start SAP-DFS (channel=%d)with sub 20 MHz ch wd\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8), freq);
                    return ((22 as i32)).wrapping_neg();
                }
                if ((channel_width) != ((((3 as i32)) as u32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Hostapd (20+ MHz) conflits with config.ini (sub 20 MHz)\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                if cds_is_5_mhz_enabled() {
                    sub_20_ch_width = (((5 as i32)) as u32);
                }
                if cds_is_10_mhz_enabled() {
                    sub_20_ch_width = (((6 as i32)) as u32);
                }
                qdf_mem_zero((((((&raw mut (ch_params))) as *mut ch_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
                (ch_params).ch_width = sub_20_ch_width;
                if wlan_reg_is_5ghz_ch_freq(freq) {
                    ch_state = wlan_reg_get_5g_bonded_channel_state_for_pwrmode((*(hdd_ctx)).pdev, freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
                } else {
                    ch_state = wlan_reg_get_2g_bonded_channel_state_for_freq((*(hdd_ctx)).pdev, freq, sub_20_ch_width, (0 as u32));
                }
                if (((0 as u32)) == (ch_state)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Given ch width not supported by reg domain\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                (*(sap_config)).SapHw_mode = (((1 as i32)) as u32);
            }
            sta_cnt = ((policy_mgr_get_mode_specific_conn_info((*(hdd_ctx)).psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32))) as u16);
            sap_cnt = ((policy_mgr_get_sap_mode_info((*(hdd_ctx)).psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((sta_cnt) as isize))) as *mut u8))) as u16);
            if (((((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))) || ((((sta_cnt) as i32)) != 0))) || (((((sap_cnt) as i32)) > ((0 as i32))))) {
                {
                    i = (0 as u8);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((((sta_cnt) as i32)).wrapping_add(((sap_cnt) as i32)))))) { break '__kf_loop_1; }
                        if (((((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((((*(link_info)).vdev_id) as i32))) {
                            disable_nan = ((0 as i32)) != 0;
                        }
                    }
                }
                if (((((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))) && ((((ucfg_nan_is_sta_p2p_ndp_supported((*(hdd_ctx)).psoc)) as i32)) != 0))) || ((((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) && ((((ucfg_nan_is_sta_sap_ndp_supported((*(hdd_ctx)).psoc)) as i32)) != 0)))) {
                    disable_nan = ((0 as i32)) != 0;
                }
                if disable_nan {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid NAN concurrency. SAP: %d STA: %d P2P_GO: %d\0".as_ptr()) as *const u8), ((sap_cnt) as i32), ((sta_cnt) as i32), (((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))) as i32));
                    ucfg_nan_disable_concurrency((*(hdd_ctx)).psoc);
                }
            }
            if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) && ((!(ucfg_nan_is_sta_sap_ndp_supported((*(hdd_ctx)).psoc))))) {
                hdd_sap_nan_check_and_disable_unsupported_ndi((*(hdd_ctx)).psoc, ((1 as i32)) != 0);
                if (((policy_mgr_mode_specific_connection_count((*(hdd_ctx)).psoc, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0) && ((!(policy_mgr_nan_sap_pre_enable_conc_check((*(hdd_ctx)).psoc, (((1 as i32)) as u32), freq))))) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"NAN disabled due to concurrency constraints\0".as_ptr()) as *const u8));
                }
            }
            if (((!((policy_mgr_mode_specific_connection_count((*(hdd_ctx)).psoc, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0))) && ((!(policy_mgr_allow_concurrency((*(hdd_ctx)).psoc, intf_pm_mode, freq, channel_width, policy_mgr_get_conc_ext_flags((*(link_info)).vdev, ((0 as i32)) != 0), (*(link_info)).vdev_id))))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Connection failed due to concurrency check failure\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            status = ((policy_mgr_reset_connection_update((*(hdd_ctx)).psoc)) as i32);
            if (!((((0 as i32)) == (status)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERR: clear event failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
            }
            policy_mgr_checkn_update_hw_mode_single_mac_mode((*(hdd_ctx)).psoc, freq);
            status = ((policy_mgr_current_connections_update((*(hdd_ctx)).psoc, (((*(link_info)).vdev_id) as u32), freq, (((2 as i32)) as u32), (0 as u32))) as i32);
            if ((status) == ((16 as i32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERROR: connections update failed!!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (((0 as i32)) == (status)) {
                status = ((policy_mgr_wait_for_connection_update((*(hdd_ctx)).psoc)) as i32);
                if (!((((0 as i32)) == (status)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf wait for event failed!!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
            }
            vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((6 as i32)) as u32), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(adapter)).device_mode) == ((((3 as i32)) as u32))) {
                p2p_adapter = hdd_get_adapter(hdd_ctx, (((7 as i32)) as u32));
                if !(p2p_adapter).is_null() {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Cleanup active p2p device ROC before GO starting\0".as_ptr()) as *const u8));
                    p2p_link_info = (*(p2p_adapter)).deflink;
                    wlan_hdd_cleanup_remain_on_channel_ctx(p2p_link_info);
                }
                if (((((wlan_reg_is_dfs_for_freq((*(hdd_ctx)).pdev, freq)) as i32)) != 0) && ((((ucfg_p2p_is_vdev_wfd_r2_mode(vdev)) as i32)) != 0)) {
                    status = ((hdd_check_ap_assist_dfs_group_start_req(link_info, ((*(params)).beacon).tail, ((((*(params)).beacon).tail_len) as u16), freq)) as i32);
                    if (((0 as i32)) != (status)) {
                        __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
            if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))) {
                old = (*(ap_ctx)).beacon;
                if !(old).is_null() {
                    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                    return ((114 as i32)).wrapping_neg();
                }
                if policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, (((*(link_info)).vdev_id) as u32)) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Actual dtim_period %d\0".as_ptr()) as *const u8), (*(params)).dtim_period);
                    (*(params)).dtim_period = (10 as i32);
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"overwritten dtim_period %d\0".as_ptr()) as *const u8), (*(params)).dtim_period);
                }
                status = wlan_hdd_cfg80211_alloc_new_beacon(link_info, (((&raw mut (new))) as *mut *mut hdd_beacon_data), (((&raw mut (*(params)).beacon)) as *mut cfg80211_beacon_data), (*(params)).dtim_period);
                if ((status) != ((0 as i32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error!!! Allocating the new beacon\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                (*(ap_ctx)).beacon = new;
                if (((*(chandef)).width) < ((((3 as i32)) as u32))) {
                    channel_type = cfg80211_get_chandef_type(((chandef) as *const cfg80211_chan_def));
                } else {
                    channel_type = (((3 as i32)) as u32);
                }
                wlan_hdd_set_channel(link_info, wiphy, dev, chandef, channel_type);
                hdd_update_beacon_rate(link_info, wiphy, params);
                match (((*(params)).auth_type) as i128) {
                    0 => '__kf_sw_2: {
                        (*(sap_config)).authType = (0 as u32);
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        (*(sap_config)).authType = (((1 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        (*(sap_config)).authType = (((2 as i32)) as u32);
                    },
                }
                (*(sap_config)).ch_width_orig = hdd_map_nl_chan_width((*(chandef)).width);
                wlan_hdd_update_twt_responder(adapter, params);
                hdd_update_he_obss_pd(link_info, params);
                ucfg_ll_lt_sap_switch_bearer_for_p2p_go_start((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, (*(((*(params)).chandef).chan)).center_freq, (*(adapter)).device_mode);
                hdd_place_marker(adapter, ((b"TRY TO START\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
                status = wlan_hdd_cfg80211_start_bss(link_info, (((&raw mut (*(params)).beacon)) as *mut cfg80211_beacon_data), (*(params)).ssid, (*(params)).ssid_len, (*(params)).hidden_ssid, ((1 as i32)) != 0);
                ucfg_ll_lt_sap_switch_bearer_on_p2p_go_complete((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, (*(adapter)).device_mode);
                if ((status) != ((0 as i32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error Start bss Failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                    __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                    break '__lbl_err_start_bss;
                }
                if wlan_vdev_mlme_is_mlo_vdev(vdev) {
                    link_id = ((wlan_vdev_get_link_id(vdev)) as i32);
                }
                __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
                if ((wlan_get_operation_chan_freq((*(link_info)).vdev)) != ((*(((*(params)).chandef).chan)).center_freq)) {
                    hdd_update_param_chandef(link_info, (((&raw mut (*(params)).chandef)) as *mut cfg80211_chan_def));
                }
                if ((((*(sap_config)).chan_freq) != 0) && ((((policy_mgr_is_dnsc_set((*(link_info)).vdev)) as i32)) != 0)) {
                    wlan_hdd_send_avoid_freq_for_dnbs(hdd_ctx, (*(sap_config)).chan_freq);
                }
                ucfg_mlme_get_sap_inactivity_override((*(hdd_ctx)).psoc, (((&raw mut (val))) as *mut bool));
                if val {
                    sta_inactivity_timer = ((__qdf_mem_malloc((8u64), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8), (((9473 as i32)) as u32))) as *mut sme_sta_inactivity_timeout);
                    if (!(!(sta_inactivity_timer).is_null())) {
                        status = (16 as i32);
                        break '__lbl_err_start_bss;
                    }
                    (*(sta_inactivity_timer)).session_id = (*(link_info)).vdev_id;
                    (*(sta_inactivity_timer)).sta_inactivity_timeout = (((*(params)).inactivity_timeout) as u32);
                    sme_update_sta_inactivity_timeout((*(hdd_ctx)).mac_handle, sta_inactivity_timer);
                    __qdf_mem_free(((sta_inactivity_timer) as *mut core::ffi::c_void));
                }
            } else {
                __hdd_objmgr_put_vdev_by_user(vdev, (((6 as i32)) as u32), ((b"__wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
            }
            break '__lbl_success;
        } // label: err_start_bss
        hdd_place_marker(adapter, ((b"START with FAILURE\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
        __qdf_mem_free((((*(ap_ctx)).beacon) as *mut core::ffi::c_void));
        (*(ap_ctx)).beacon = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    } // label: success
    if (((0 as i32)) == (status)) {
        hdd_place_marker(adapter, ((b"START with SUCCESS\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as i32
}

// source line 9512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_start_ap(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut params: *mut cfg80211_ap_settings) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_start_ap(wiphy, dev, params);
    if (errno) != 0 {
        wlan_hdd_post_start_ap_failed(wiphy, dev, params);
    }
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_start_ap\0".as_ptr()) as *const u8));
    return errno;
}

// source line 9541
unsafe extern "C" fn __wlan_hdd_cfg80211_change_beacon(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut params: *mut cfg80211_beacon_data) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut old: *mut hdd_beacon_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    let mut new: *mut hdd_beacon_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_beacon_data);
    let mut status: i32 = 0 as i32;
    let mut link_id: i32 = 0 as i32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_change_beacon\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    link_id = hdd_nb_get_link_id_from_params(((params) as *mut core::ffi::c_void), (((5 as i32)) as u32));
    link_info = hdd_get_link_info_by_link_id(adapter, link_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid link_info\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_change_beacon\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"__wlan_hdd_cfg80211_change_beacon\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((27 as i32)) as u16), (*(link_info)).vdev_id, (*(adapter)).device_mode);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Device_mode %s(%d)\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
    hdd_ctx = (*(adapter)).hdd_ctx;
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_change_beacon\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (status)) {
        return status;
    }
    if (!((((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))))) {
        return ((95 as i32)).wrapping_neg();
    }
    old = (((*(link_info)).session).ap).beacon;
    if (!(!(old).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: session id: %d beacon data points to NULL\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_change_beacon\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    status = wlan_hdd_cfg80211_alloc_new_beacon(link_info, (((&raw mut (new))) as *mut *mut hdd_beacon_data), params, (0 as i32));
    if ((status) != ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: new beacon alloc failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_change_beacon\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (((*(link_info)).session).ap).beacon = new;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"update beacon for P2P GO/SAP\0".as_ptr()) as *const u8));
    config = (((&raw mut (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_config)) as *mut sap_config);
    if (((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))) && (((*(new)).tail_len) != 0)) {
        status = ((ucfg_p2p_extract_ap_assist_dfs_params((*(link_info)).vdev, (((*(new)).tail) as *const u8), (((*(new)).tail_len) as u16), ((1 as i32)) != 0, (*(config)).chan_freq, ((1 as i32)) != 0)) as i32);
        if (((0 as i32)) != (status)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed parsing P2P2 IE\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    status = wlan_hdd_cfg80211_start_bss(link_info, params, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u64), (0 as u32), ((0 as i32)) != 0);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
}

// source line 9639
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_change_beacon(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut params: *mut cfg80211_ap_update) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_change_beacon\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_change_beacon(wiphy, dev, (((&raw mut (*(params)).beacon)) as *mut cfg80211_beacon_data));
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_change_beacon\0".as_ptr()) as *const u8));
    return errno;
}

// source line 9691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sap_indicate_disconnect_for_sta(mut adapter: *mut hdd_adapter) {
    let mut sap_event: sap_event = core::mem::zeroed::<sap_event>();
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut tmp: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    sap_ctx = (*((((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid sap context\0".as_ptr()) as *const u8), ((b"hdd_sap_indicate_disconnect_for_sta\0".as_ptr()) as *const u8));
        return;
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_sap_indicate_disconnect_for_sta\0".as_ptr()) as *const u8)); hdd_get_front_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info)) }; (if !(sta_info).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, ((0 as i32)) != 0, (((18 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((18 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_sap_indicate_disconnect_for_sta\0".as_ptr()) as *const u8)); { let __v: *mut hdd_station_info = tmp; sta_info = __v; __v } }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((18 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) }; }
            if !(!(sta_info).is_null()) { break '__kf_loop_1; }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"sta_mac: %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(sta_info)).sta_mac).bytes)) as *mut u8));
            if qdf_is_macaddr_broadcast((((((&raw mut (*(sta_info)).sta_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                hdd_softap_deregister_sta(adapter, (((&raw mut (sta_info))) as *mut *mut hdd_station_info));
                hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((18 as i32)) as u32));
                continue '__kf_loop_1;
            }
            (sap_event).sapHddEventCode = (((5 as i32)) as u32);
            qdf_mem_copy((((((&raw mut (((sap_event).sapevt).sapStationDisassocCompleteEvent).staMac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(sta_info)).sta_mac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6u64)) as u32));
            hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((18 as i32)) as u32));
            (((sap_event).sapevt).sapStationDisassocCompleteEvent).reason = (((65536 as i32)) as u32);
            (((sap_event).sapevt).sapStationDisassocCompleteEvent).status_code = (((1 as i32)) as u32);
            hdd_hostapd_sap_event_cb(sap_ctx, (((&raw mut (sap_event))) as *mut sap_event));
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 9737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_is_peer_associated(mut adapter: *mut hdd_adapter, mut mac_addr: *mut qdf_mac_addr) -> bool {
    let mut is_associated: bool = ((0 as i32)) != 0;
    let mut sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut tmp: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    if (((!(!(adapter).is_null()))) || ((!(!(mac_addr).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter or mac_addr\0".as_ptr()) as *const u8), ((b"hdd_is_peer_associated\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_is_peer_associated\0".as_ptr()) as *const u8)); hdd_get_front_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info)) }; (if !(sta_info).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, ((0 as i32)) != 0, (((19 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((19 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_is_peer_associated\0".as_ptr()) as *const u8)); { let __v: *mut hdd_station_info = tmp; sta_info = __v; __v } }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((19 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) }; }
            if !(!(sta_info).is_null()) { break '__kf_loop_1; }
            if (!((qdf_mem_cmp((((((&raw mut (*(sta_info)).sta_mac)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                is_associated = ((1 as i32)) != 0;
                hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((19 as i32)) as u32));
                if !(tmp).is_null() {
                    hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (tmp))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((19 as i32)) as u32));
                }
                break '__kf_loop_1;
            }
            hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((19 as i32)) as u32));
        }
    }
    return is_associated;
}

// source line 9771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sap_is_acs_in_progress(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut in_progress: bool = ((0 as i32)) != 0;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_sap_is_acs_in_progress\0".as_ptr()) as *const u8));
        return in_progress;
    }
    link_info = wlan_hdd_get_link_info_from_objmgr(vdev);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null adapter\0".as_ptr()) as *const u8), ((b"hdd_sap_is_acs_in_progress\0".as_ptr()) as *const u8));
        return in_progress;
    }
    if (!(hdd_adapter_is_ap((*(link_info)).adapter))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id %d is not AP\0".as_ptr()) as *const u8), ((b"hdd_sap_is_acs_in_progress\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
        return in_progress;
    }
    in_progress = (qdf_atomic_read((((&raw mut (((*(link_info)).session).ap).acs_in_progress)) as *mut atomic_t))) != 0;
    return in_progress;
}

// source line 9852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cp_stats_cstats_sap_go_start_event(mut link_info: *mut wlan_hdd_link_info, mut sap_event: *mut sap_event) {
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut stat: cstats_sap_go_start = { let mut __init: cstats_sap_go_start = core::mem::zeroed();
__init };
    ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    sap_config = (((&raw mut (*(ap_ctx)).sap_config)) as *mut sap_config);
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((5 as i32)) as u32), ((b"hdd_cp_stats_cstats_sap_go_start_event\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_cp_stats_cstats_sap_go_start_event\0".as_ptr()) as *const u8));
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((21 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((62 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, (((*(sap_event)).sapevt).sapStartBssCompleteEvent).sessionId);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).status)) as *mut u8, (((*(sap_event)).sapevt).sapStartBssCompleteEvent).status);
    core::ptr::write_unaligned(((&raw mut (stat).operating_chan_freq)) as *mut u16, (((((*(sap_event)).sapevt).sapStartBssCompleteEvent).operating_chan_freq) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).ch_width)) as *mut u8, (((((*(sap_event)).sapevt).sapStartBssCompleteEvent).ch_width) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).staId)) as *mut u16, (((*(sap_event)).sapevt).sapStartBssCompleteEvent).staId);
    core::ptr::write_unaligned(((&raw mut (stat).ssid_len)) as *mut u8, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(sap_config)).SSIDinfo).ssid)) as *mut sap_SSID)).length)) as *const u8));
    qdf_mem_copy((((((&raw mut (stat).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut ((*(sap_config)).SSIDinfo).ssid)) as *mut sap_SSID)).ssId)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(sap_config)).SSIDinfo).ssid)) as *mut sap_SSID)).length)) as *const u8)) as u32));
    {
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"hdd_cp_stats_cstats_sap_go_start_event\0".as_ptr()) as *const u8));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_sap_go_start)) as *mut core::ffi::c_void), (((66u64)) as u32));
}

// source line 9894
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cp_stats_cstats_sap_go_stop_event(mut link_info: *mut wlan_hdd_link_info, mut sap_event: *mut sap_event) {
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut stat: cstats_sap_go_stop = { let mut __init: cstats_sap_go_stop = core::mem::zeroed();
__init };
    ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    sap_config = (((&raw mut (*(ap_ctx)).sap_config)) as *mut sap_config);
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((5 as i32)) as u32), ((b"hdd_cp_stats_cstats_sap_go_stop_event\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_cp_stats_cstats_sap_go_stop_event\0".as_ptr()) as *const u8));
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((22 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((23 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).status)) as *mut u8, (((*(sap_event)).sapevt).sapStopBssCompleteEvent).status);
    {
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"hdd_cp_stats_cstats_sap_go_stop_event\0".as_ptr()) as *const u8));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_sap_go_stop)) as *mut core::ffi::c_void), (((27u64)) as u32));
}

// source line 9927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cp_stats_cstats_log_sap_go_sta_disassoc_event(mut li: *mut wlan_hdd_link_info, mut sap_evt: *mut sap_event) {
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut disassoc_comp: *mut sap_StationDisassocCompleteEvent_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_StationDisassocCompleteEvent_s);
    let mut stat: cstats_sap_go_sta_disassoc = { let mut __init: cstats_sap_go_sta_disassoc = core::mem::zeroed();
__init };
    ap_ctx = (((&raw mut ((*(li)).session).ap)) as *mut hdd_ap_ctx);
    sap_config = (((&raw mut (*(ap_ctx)).sap_config)) as *mut sap_config);
    vdev = __hdd_objmgr_get_vdev_by_user(li, (((5 as i32)) as u32), ((b"hdd_cp_stats_cstats_log_sap_go_sta_disassoc_event\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_cp_stats_cstats_log_sap_go_sta_disassoc_event\0".as_ptr()) as *const u8));
        return;
    }
    disassoc_comp = (((&raw mut ((*(sap_evt)).sapevt).sapStationDisassocCompleteEvent)) as *mut sap_StationDisassocCompleteEvent_s);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((27 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((37 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).sta_id)) as *mut u8, (*(disassoc_comp)).staId);
    core::ptr::write_unaligned(((&raw mut (stat).status)) as *mut u8, (*(disassoc_comp)).status);
    core::ptr::write_unaligned(((&raw mut (stat).status_code)) as *mut u32, (*(disassoc_comp)).status_code);
    core::ptr::write_unaligned(((&raw mut (stat).reason)) as *mut u8, (((*(disassoc_comp)).reason) as u8));
    core::ptr::write_unaligned(((&raw mut (stat).reason_code)) as *mut u32, (*(disassoc_comp)).reason_code);
    {
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    {
        (*((((&raw mut (stat).sta_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(disassoc_comp)).staMac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).sta_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(disassoc_comp)).staMac).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).sta_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(disassoc_comp)).staMac).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).sta_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(disassoc_comp)).staMac).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"hdd_cp_stats_cstats_log_sap_go_sta_disassoc_event\0".as_ptr()) as *const u8));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_sap_go_sta_disassoc)) as *mut core::ffi::c_void), (((41u64)) as u32));
}

// source line 9969
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cp_stats_cstats_log_sap_go_sta_assoc_reassoc_event(mut li: *mut wlan_hdd_link_info, mut sap_evt: *mut sap_event) {
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut event: *mut sap_StationAssocReassocCompleteEvent_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_StationAssocReassocCompleteEvent_s);
    let mut stat: cstats_sap_go_sta_assoc_reassoc = { let mut __init: cstats_sap_go_sta_assoc_reassoc = core::mem::zeroed();
__init };
    ap_ctx = (((&raw mut ((*(li)).session).ap)) as *mut hdd_ap_ctx);
    sap_config = (((&raw mut (*(ap_ctx)).sap_config)) as *mut sap_config);
    vdev = __hdd_objmgr_get_vdev_by_user(li, (((5 as i32)) as u32), ((b"hdd_cp_stats_cstats_log_sap_go_sta_assoc_reassoc_event\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_cp_stats_cstats_log_sap_go_sta_assoc_reassoc_event\0".as_ptr()) as *const u8));
        return;
    }
    event = (((&raw mut ((*(sap_evt)).sapevt).sapStationAssocReassocCompleteEvent)) as *mut sap_StationAssocReassocCompleteEvent_s);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((28 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((32 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"hdd_cp_stats_cstats_log_sap_go_sta_assoc_reassoc_event\0".as_ptr()) as *const u8));
    core::ptr::write_unaligned(((&raw mut (stat).sta_id)) as *mut u8, (*(event)).staId);
    core::ptr::write_unaligned(((&raw mut (stat).status)) as *mut u8, (*(event)).status);
    core::ptr::write_unaligned(((&raw mut (stat).status_code)) as *mut u32, (*(event)).status_code);
    {
        (*((((&raw mut (stat).sta_mac)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(event)).staMac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).sta_mac)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(event)).staMac).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).sta_mac)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(event)).staMac).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).sta_mac)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(event)).staMac).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    {
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_sap_go_sta_assoc_reassoc)) as *mut core::ffi::c_void), (((36u64)) as u32));
}

// source line 10010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cp_stats_cstats_log_sap_go_dfs_event(mut li: *mut wlan_hdd_link_info, mut event_id: u32) {
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut stat: cstats_sap_go_dfs_evt = { let mut __init: cstats_sap_go_dfs_evt = core::mem::zeroed();
__init };
    ap_ctx = (((&raw mut ((*(li)).session).ap)) as *mut hdd_ap_ctx);
    sap_config = (((&raw mut (*(ap_ctx)).sap_config)) as *mut sap_config);
    vdev = __hdd_objmgr_get_vdev_by_user(li, (((5 as i32)) as u32), ((b"hdd_cp_stats_cstats_log_sap_go_dfs_event\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_cp_stats_cstats_log_sap_go_dfs_event\0".as_ptr()) as *const u8));
        return;
    }
    if ((event_id) == ((((14 as i32)) as u32))) {
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((23 as i32)) as u16));
    } else {
        if ((event_id) == ((((16 as i32)) as u32))) {
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((24 as i32)) as u16));
        } else {
            if ((event_id) == ((((17 as i32)) as u32))) {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((26 as i32)) as u16));
            } else {
                if ((event_id) == ((((15 as i32)) as u32))) {
                    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((25 as i32)) as u16));
                } else {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Event\0".as_ptr()) as *const u8), ((b"hdd_cp_stats_cstats_log_sap_go_dfs_event\0".as_ptr()) as *const u8));
                    __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"hdd_cp_stats_cstats_log_sap_go_dfs_event\0".as_ptr()) as *const u8));
                    return;
                }
            }
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((28 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    {
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(sap_config)).self_macaddr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    core::ptr::write_unaligned(((&raw mut (stat).freq)) as *mut u16, (((*(ap_ctx)).operating_chan_freq) as u16));
    wlan_reg_get_cc_and_src(wlan_vdev_get_psoc(vdev), (((&raw mut (stat).cc)) as *mut u8));
    __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"hdd_cp_stats_cstats_log_sap_go_dfs_event\0".as_ptr()) as *const u8));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_sap_go_dfs_evt)) as *mut core::ffi::c_void), (((32u64)) as u32));
}

