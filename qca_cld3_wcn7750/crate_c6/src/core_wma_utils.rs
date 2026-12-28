// ===========================================================================
// LAYER 1: Module Core Logic — wma_utils
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_utils.c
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
    pub static mcs_nss1: [index_data_rate_type; 8] = unsafe { { let mut __init: [index_data_rate_type; 8] = core::mem::zeroed();
__init[0].mcs_index = (0 as u8);
__init[0].ht20_rate[0] = (((65 as i32)) as u16);
__init[0].ht20_rate[1] = (((72 as i32)) as u16);
__init[0].ht40_rate[0] = (((135 as i32)) as u16);
__init[0].ht40_rate[1] = (((150 as i32)) as u16);
__init[1].mcs_index = (((1 as i32)) as u8);
__init[1].ht20_rate[0] = (((130 as i32)) as u16);
__init[1].ht20_rate[1] = (((144 as i32)) as u16);
__init[1].ht40_rate[0] = (((270 as i32)) as u16);
__init[1].ht40_rate[1] = (((300 as i32)) as u16);
__init[2].mcs_index = (((2 as i32)) as u8);
__init[2].ht20_rate[0] = (((195 as i32)) as u16);
__init[2].ht20_rate[1] = (((217 as i32)) as u16);
__init[2].ht40_rate[0] = (((405 as i32)) as u16);
__init[2].ht40_rate[1] = (((450 as i32)) as u16);
__init[3].mcs_index = (((3 as i32)) as u8);
__init[3].ht20_rate[0] = (((260 as i32)) as u16);
__init[3].ht20_rate[1] = (((289 as i32)) as u16);
__init[3].ht40_rate[0] = (((540 as i32)) as u16);
__init[3].ht40_rate[1] = (((600 as i32)) as u16);
__init[4].mcs_index = (((4 as i32)) as u8);
__init[4].ht20_rate[0] = (((390 as i32)) as u16);
__init[4].ht20_rate[1] = (((433 as i32)) as u16);
__init[4].ht40_rate[0] = (((815 as i32)) as u16);
__init[4].ht40_rate[1] = (((900 as i32)) as u16);
__init[5].mcs_index = (((5 as i32)) as u8);
__init[5].ht20_rate[0] = (((520 as i32)) as u16);
__init[5].ht20_rate[1] = (((578 as i32)) as u16);
__init[5].ht40_rate[0] = (((1080 as i32)) as u16);
__init[5].ht40_rate[1] = (((1200 as i32)) as u16);
__init[6].mcs_index = (((6 as i32)) as u8);
__init[6].ht20_rate[0] = (((585 as i32)) as u16);
__init[6].ht20_rate[1] = (((650 as i32)) as u16);
__init[6].ht40_rate[0] = (((1215 as i32)) as u16);
__init[6].ht40_rate[1] = (((1350 as i32)) as u16);
__init[7].mcs_index = (((7 as i32)) as u8);
__init[7].ht20_rate[0] = (((650 as i32)) as u16);
__init[7].ht20_rate[1] = (((722 as i32)) as u16);
__init[7].ht40_rate[0] = (((1350 as i32)) as u16);
__init[7].ht40_rate[1] = (((1500 as i32)) as u16);
__init } };
    pub static mcs_nss2: [index_data_rate_type; 8] = unsafe { { let mut __init: [index_data_rate_type; 8] = core::mem::zeroed();
__init[0].mcs_index = (0 as u8);
__init[0].ht20_rate[0] = (((130 as i32)) as u16);
__init[0].ht20_rate[1] = (((144 as i32)) as u16);
__init[0].ht40_rate[0] = (((270 as i32)) as u16);
__init[0].ht40_rate[1] = (((300 as i32)) as u16);
__init[1].mcs_index = (((1 as i32)) as u8);
__init[1].ht20_rate[0] = (((260 as i32)) as u16);
__init[1].ht20_rate[1] = (((289 as i32)) as u16);
__init[1].ht40_rate[0] = (((540 as i32)) as u16);
__init[1].ht40_rate[1] = (((600 as i32)) as u16);
__init[2].mcs_index = (((2 as i32)) as u8);
__init[2].ht20_rate[0] = (((390 as i32)) as u16);
__init[2].ht20_rate[1] = (((433 as i32)) as u16);
__init[2].ht40_rate[0] = (((810 as i32)) as u16);
__init[2].ht40_rate[1] = (((900 as i32)) as u16);
__init[3].mcs_index = (((3 as i32)) as u8);
__init[3].ht20_rate[0] = (((520 as i32)) as u16);
__init[3].ht20_rate[1] = (((578 as i32)) as u16);
__init[3].ht40_rate[0] = (((1080 as i32)) as u16);
__init[3].ht40_rate[1] = (((1200 as i32)) as u16);
__init[4].mcs_index = (((4 as i32)) as u8);
__init[4].ht20_rate[0] = (((780 as i32)) as u16);
__init[4].ht20_rate[1] = (((867 as i32)) as u16);
__init[4].ht40_rate[0] = (((1620 as i32)) as u16);
__init[4].ht40_rate[1] = (((1800 as i32)) as u16);
__init[5].mcs_index = (((5 as i32)) as u8);
__init[5].ht20_rate[0] = (((1040 as i32)) as u16);
__init[5].ht20_rate[1] = (((1156 as i32)) as u16);
__init[5].ht40_rate[0] = (((2160 as i32)) as u16);
__init[5].ht40_rate[1] = (((2400 as i32)) as u16);
__init[6].mcs_index = (((6 as i32)) as u8);
__init[6].ht20_rate[0] = (((1170 as i32)) as u16);
__init[6].ht20_rate[1] = (((1300 as i32)) as u16);
__init[6].ht40_rate[0] = (((2430 as i32)) as u16);
__init[6].ht40_rate[1] = (((2700 as i32)) as u16);
__init[7].mcs_index = (((7 as i32)) as u8);
__init[7].ht20_rate[0] = (((1300 as i32)) as u16);
__init[7].ht20_rate[1] = (((1440 as i32)) as u16);
__init[7].ht40_rate[0] = (((2700 as i32)) as u16);
__init[7].ht40_rate[1] = (((3000 as i32)) as u16);
__init } };
    pub static vht_mcs_nss1: [index_vht_data_rate_type; 12] = unsafe { { let mut __init: [index_vht_data_rate_type; 12] = core::mem::zeroed();
__init[0].mcs_index = (0 as u8);
__init[0].ht20_rate[0] = (((65 as i32)) as u16);
__init[0].ht20_rate[1] = (((72 as i32)) as u16);
__init[0].ht40_rate[0] = (((135 as i32)) as u16);
__init[0].ht40_rate[1] = (((150 as i32)) as u16);
__init[0].ht80_rate[0] = (((293 as i32)) as u16);
__init[0].ht80_rate[1] = (((325 as i32)) as u16);
__init[0].ht160_rate[0] = (((585 as i32)) as u16);
__init[0].ht160_rate[1] = (((650 as i32)) as u16);
__init[1].mcs_index = (((1 as i32)) as u8);
__init[1].ht20_rate[0] = (((130 as i32)) as u16);
__init[1].ht20_rate[1] = (((144 as i32)) as u16);
__init[1].ht40_rate[0] = (((270 as i32)) as u16);
__init[1].ht40_rate[1] = (((300 as i32)) as u16);
__init[1].ht80_rate[0] = (((585 as i32)) as u16);
__init[1].ht80_rate[1] = (((650 as i32)) as u16);
__init[1].ht160_rate[0] = (((1170 as i32)) as u16);
__init[1].ht160_rate[1] = (((1300 as i32)) as u16);
__init[2].mcs_index = (((2 as i32)) as u8);
__init[2].ht20_rate[0] = (((195 as i32)) as u16);
__init[2].ht20_rate[1] = (((217 as i32)) as u16);
__init[2].ht40_rate[0] = (((405 as i32)) as u16);
__init[2].ht40_rate[1] = (((450 as i32)) as u16);
__init[2].ht80_rate[0] = (((878 as i32)) as u16);
__init[2].ht80_rate[1] = (((975 as i32)) as u16);
__init[2].ht160_rate[0] = (((1755 as i32)) as u16);
__init[2].ht160_rate[1] = (((1950 as i32)) as u16);
__init[3].mcs_index = (((3 as i32)) as u8);
__init[3].ht20_rate[0] = (((260 as i32)) as u16);
__init[3].ht20_rate[1] = (((289 as i32)) as u16);
__init[3].ht40_rate[0] = (((540 as i32)) as u16);
__init[3].ht40_rate[1] = (((600 as i32)) as u16);
__init[3].ht80_rate[0] = (((1170 as i32)) as u16);
__init[3].ht80_rate[1] = (((1300 as i32)) as u16);
__init[3].ht160_rate[0] = (((2340 as i32)) as u16);
__init[3].ht160_rate[1] = (((2600 as i32)) as u16);
__init[4].mcs_index = (((4 as i32)) as u8);
__init[4].ht20_rate[0] = (((390 as i32)) as u16);
__init[4].ht20_rate[1] = (((433 as i32)) as u16);
__init[4].ht40_rate[0] = (((810 as i32)) as u16);
__init[4].ht40_rate[1] = (((900 as i32)) as u16);
__init[4].ht80_rate[0] = (((1755 as i32)) as u16);
__init[4].ht80_rate[1] = (((1950 as i32)) as u16);
__init[4].ht160_rate[0] = (((3510 as i32)) as u16);
__init[4].ht160_rate[1] = (((3900 as i32)) as u16);
__init[5].mcs_index = (((5 as i32)) as u8);
__init[5].ht20_rate[0] = (((520 as i32)) as u16);
__init[5].ht20_rate[1] = (((578 as i32)) as u16);
__init[5].ht40_rate[0] = (((1080 as i32)) as u16);
__init[5].ht40_rate[1] = (((1200 as i32)) as u16);
__init[5].ht80_rate[0] = (((2340 as i32)) as u16);
__init[5].ht80_rate[1] = (((2600 as i32)) as u16);
__init[5].ht160_rate[0] = (((4680 as i32)) as u16);
__init[5].ht160_rate[1] = (((5200 as i32)) as u16);
__init[6].mcs_index = (((6 as i32)) as u8);
__init[6].ht20_rate[0] = (((585 as i32)) as u16);
__init[6].ht20_rate[1] = (((650 as i32)) as u16);
__init[6].ht40_rate[0] = (((1215 as i32)) as u16);
__init[6].ht40_rate[1] = (((1350 as i32)) as u16);
__init[6].ht80_rate[0] = (((2633 as i32)) as u16);
__init[6].ht80_rate[1] = (((2925 as i32)) as u16);
__init[6].ht160_rate[0] = (((5265 as i32)) as u16);
__init[6].ht160_rate[1] = (((5850 as i32)) as u16);
__init[7].mcs_index = (((7 as i32)) as u8);
__init[7].ht20_rate[0] = (((650 as i32)) as u16);
__init[7].ht20_rate[1] = (((722 as i32)) as u16);
__init[7].ht40_rate[0] = (((1350 as i32)) as u16);
__init[7].ht40_rate[1] = (((1500 as i32)) as u16);
__init[7].ht80_rate[0] = (((2925 as i32)) as u16);
__init[7].ht80_rate[1] = (((3250 as i32)) as u16);
__init[7].ht160_rate[0] = (((5850 as i32)) as u16);
__init[7].ht160_rate[1] = (((6500 as i32)) as u16);
__init[8].mcs_index = (((8 as i32)) as u8);
__init[8].ht20_rate[0] = (((780 as i32)) as u16);
__init[8].ht20_rate[1] = (((867 as i32)) as u16);
__init[8].ht40_rate[0] = (((1620 as i32)) as u16);
__init[8].ht40_rate[1] = (((1800 as i32)) as u16);
__init[8].ht80_rate[0] = (((3510 as i32)) as u16);
__init[8].ht80_rate[1] = (((3900 as i32)) as u16);
__init[8].ht160_rate[0] = (((7020 as i32)) as u16);
__init[8].ht160_rate[1] = (((7800 as i32)) as u16);
__init[9].mcs_index = (((9 as i32)) as u8);
__init[9].ht20_rate[0] = (((865 as i32)) as u16);
__init[9].ht20_rate[1] = (((960 as i32)) as u16);
__init[9].ht40_rate[0] = (((1800 as i32)) as u16);
__init[9].ht40_rate[1] = (((2000 as i32)) as u16);
__init[9].ht80_rate[0] = (((3900 as i32)) as u16);
__init[9].ht80_rate[1] = (((4333 as i32)) as u16);
__init[9].ht160_rate[0] = (((7800 as i32)) as u16);
__init[9].ht160_rate[1] = (((8667 as i32)) as u16);
__init[10].mcs_index = (((10 as i32)) as u8);
__init[10].ht20_rate[0] = (((975 as i32)) as u16);
__init[10].ht20_rate[1] = (((1083 as i32)) as u16);
__init[10].ht40_rate[0] = (((2025 as i32)) as u16);
__init[10].ht40_rate[1] = (((2250 as i32)) as u16);
__init[10].ht80_rate[0] = (((4388 as i32)) as u16);
__init[10].ht80_rate[1] = (((4875 as i32)) as u16);
__init[10].ht160_rate[0] = (((8775 as i32)) as u16);
__init[10].ht160_rate[1] = (((9750 as i32)) as u16);
__init[11].mcs_index = (((11 as i32)) as u8);
__init[11].ht20_rate[0] = (((1083 as i32)) as u16);
__init[11].ht20_rate[1] = (((1204 as i32)) as u16);
__init[11].ht40_rate[0] = (((2250 as i32)) as u16);
__init[11].ht40_rate[1] = (((2500 as i32)) as u16);
__init[11].ht80_rate[0] = (((4875 as i32)) as u16);
__init[11].ht80_rate[1] = (((5417 as i32)) as u16);
__init[11].ht160_rate[0] = (((9750 as i32)) as u16);
__init[11].ht160_rate[1] = (((1083 as i32)) as u16);
__init } };
    pub static vht_mcs_nss2: [index_vht_data_rate_type; 12] = unsafe { { let mut __init: [index_vht_data_rate_type; 12] = core::mem::zeroed();
__init[0].mcs_index = (0 as u8);
__init[0].ht20_rate[0] = (((130 as i32)) as u16);
__init[0].ht20_rate[1] = (((144 as i32)) as u16);
__init[0].ht40_rate[0] = (((270 as i32)) as u16);
__init[0].ht40_rate[1] = (((300 as i32)) as u16);
__init[0].ht80_rate[0] = (((585 as i32)) as u16);
__init[0].ht80_rate[1] = (((650 as i32)) as u16);
__init[0].ht160_rate[0] = (((1170 as i32)) as u16);
__init[0].ht160_rate[1] = (((1300 as i32)) as u16);
__init[1].mcs_index = (((1 as i32)) as u8);
__init[1].ht20_rate[0] = (((260 as i32)) as u16);
__init[1].ht20_rate[1] = (((289 as i32)) as u16);
__init[1].ht40_rate[0] = (((540 as i32)) as u16);
__init[1].ht40_rate[1] = (((600 as i32)) as u16);
__init[1].ht80_rate[0] = (((1170 as i32)) as u16);
__init[1].ht80_rate[1] = (((1300 as i32)) as u16);
__init[1].ht160_rate[0] = (((2340 as i32)) as u16);
__init[1].ht160_rate[1] = (((2600 as i32)) as u16);
__init[2].mcs_index = (((2 as i32)) as u8);
__init[2].ht20_rate[0] = (((390 as i32)) as u16);
__init[2].ht20_rate[1] = (((433 as i32)) as u16);
__init[2].ht40_rate[0] = (((810 as i32)) as u16);
__init[2].ht40_rate[1] = (((900 as i32)) as u16);
__init[2].ht80_rate[0] = (((1755 as i32)) as u16);
__init[2].ht80_rate[1] = (((1950 as i32)) as u16);
__init[2].ht160_rate[0] = (((3510 as i32)) as u16);
__init[2].ht160_rate[1] = (((3900 as i32)) as u16);
__init[3].mcs_index = (((3 as i32)) as u8);
__init[3].ht20_rate[0] = (((520 as i32)) as u16);
__init[3].ht20_rate[1] = (((578 as i32)) as u16);
__init[3].ht40_rate[0] = (((1080 as i32)) as u16);
__init[3].ht40_rate[1] = (((1200 as i32)) as u16);
__init[3].ht80_rate[0] = (((2340 as i32)) as u16);
__init[3].ht80_rate[1] = (((2600 as i32)) as u16);
__init[3].ht160_rate[0] = (((4680 as i32)) as u16);
__init[3].ht160_rate[1] = (((5200 as i32)) as u16);
__init[4].mcs_index = (((4 as i32)) as u8);
__init[4].ht20_rate[0] = (((780 as i32)) as u16);
__init[4].ht20_rate[1] = (((867 as i32)) as u16);
__init[4].ht40_rate[0] = (((1620 as i32)) as u16);
__init[4].ht40_rate[1] = (((1800 as i32)) as u16);
__init[4].ht80_rate[0] = (((3510 as i32)) as u16);
__init[4].ht80_rate[1] = (((3900 as i32)) as u16);
__init[4].ht160_rate[0] = (((7020 as i32)) as u16);
__init[4].ht160_rate[1] = (((7800 as i32)) as u16);
__init[5].mcs_index = (((5 as i32)) as u8);
__init[5].ht20_rate[0] = (((1040 as i32)) as u16);
__init[5].ht20_rate[1] = (((1156 as i32)) as u16);
__init[5].ht40_rate[0] = (((2160 as i32)) as u16);
__init[5].ht40_rate[1] = (((2400 as i32)) as u16);
__init[5].ht80_rate[0] = (((4680 as i32)) as u16);
__init[5].ht80_rate[1] = (((5200 as i32)) as u16);
__init[5].ht160_rate[0] = (((9360 as i32)) as u16);
__init[5].ht160_rate[1] = (((10400 as i32)) as u16);
__init[6].mcs_index = (((6 as i32)) as u8);
__init[6].ht20_rate[0] = (((1170 as i32)) as u16);
__init[6].ht20_rate[1] = (((1300 as i32)) as u16);
__init[6].ht40_rate[0] = (((2430 as i32)) as u16);
__init[6].ht40_rate[1] = (((2700 as i32)) as u16);
__init[6].ht80_rate[0] = (((5265 as i32)) as u16);
__init[6].ht80_rate[1] = (((5850 as i32)) as u16);
__init[6].ht160_rate[0] = (((10530 as i32)) as u16);
__init[6].ht160_rate[1] = (((11700 as i32)) as u16);
__init[7].mcs_index = (((7 as i32)) as u8);
__init[7].ht20_rate[0] = (((1300 as i32)) as u16);
__init[7].ht20_rate[1] = (((1444 as i32)) as u16);
__init[7].ht40_rate[0] = (((2700 as i32)) as u16);
__init[7].ht40_rate[1] = (((3000 as i32)) as u16);
__init[7].ht80_rate[0] = (((5850 as i32)) as u16);
__init[7].ht80_rate[1] = (((6500 as i32)) as u16);
__init[7].ht160_rate[0] = (((11700 as i32)) as u16);
__init[7].ht160_rate[1] = (((13000 as i32)) as u16);
__init[8].mcs_index = (((8 as i32)) as u8);
__init[8].ht20_rate[0] = (((1560 as i32)) as u16);
__init[8].ht20_rate[1] = (((1733 as i32)) as u16);
__init[8].ht40_rate[0] = (((3240 as i32)) as u16);
__init[8].ht40_rate[1] = (((3600 as i32)) as u16);
__init[8].ht80_rate[0] = (((7020 as i32)) as u16);
__init[8].ht80_rate[1] = (((7800 as i32)) as u16);
__init[8].ht160_rate[0] = (((14040 as i32)) as u16);
__init[8].ht160_rate[1] = (((15600 as i32)) as u16);
__init[9].mcs_index = (((9 as i32)) as u8);
__init[9].ht20_rate[0] = (((1730 as i32)) as u16);
__init[9].ht20_rate[1] = (((1920 as i32)) as u16);
__init[9].ht40_rate[0] = (((3600 as i32)) as u16);
__init[9].ht40_rate[1] = (((4000 as i32)) as u16);
__init[9].ht80_rate[0] = (((7800 as i32)) as u16);
__init[9].ht80_rate[1] = (((8667 as i32)) as u16);
__init[9].ht160_rate[0] = (((15600 as i32)) as u16);
__init[9].ht160_rate[1] = (((17333 as i32)) as u16);
__init[10].mcs_index = (((10 as i32)) as u8);
__init[10].ht20_rate[0] = (((1950 as i32)) as u16);
__init[10].ht20_rate[1] = (((2167 as i32)) as u16);
__init[10].ht40_rate[0] = (((4050 as i32)) as u16);
__init[10].ht40_rate[1] = (((4500 as i32)) as u16);
__init[10].ht80_rate[0] = (((8775 as i32)) as u16);
__init[10].ht80_rate[1] = (((9750 as i32)) as u16);
__init[10].ht160_rate[0] = (((17550 as i32)) as u16);
__init[10].ht160_rate[1] = (((19500 as i32)) as u16);
__init[11].mcs_index = (((11 as i32)) as u8);
__init[11].ht20_rate[0] = (((2167 as i32)) as u16);
__init[11].ht20_rate[1] = (((2407 as i32)) as u16);
__init[11].ht40_rate[0] = (((4500 as i32)) as u16);
__init[11].ht40_rate[1] = (((5000 as i32)) as u16);
__init[11].ht80_rate[0] = (((9750 as i32)) as u16);
__init[11].ht80_rate[1] = (((10833 as i32)) as u16);
__init[11].ht160_rate[0] = (((19500 as i32)) as u16);
__init[11].ht160_rate[1] = (((21667 as i32)) as u16);
__init } };
    pub static he_mcs_nss1: [index_he_data_rate_type; 14] = unsafe { { let mut __init: [index_he_data_rate_type; 14] = core::mem::zeroed();
__init[0].beacon_rate_index = (0 as u8);
__init[0].supported_he20_rate[0][0] = (((86 as i32)) as u16);
__init[0].supported_he20_rate[0][1] = (((81 as i32)) as u16);
__init[0].supported_he20_rate[0][2] = (((73 as i32)) as u16);
__init[0].supported_he20_rate[1][0] = (((43 as i32)) as u16);
__init[0].supported_he20_rate[1][1] = (((40 as i32)) as u16);
__init[0].supported_he20_rate[1][2] = (((36 as i32)) as u16);
__init[0].supported_he40_rate[0][0] = (((172 as i32)) as u16);
__init[0].supported_he40_rate[0][1] = (((163 as i32)) as u16);
__init[0].supported_he40_rate[0][2] = (((146 as i32)) as u16);
__init[0].supported_he40_rate[1][0] = (((86 as i32)) as u16);
__init[0].supported_he40_rate[1][1] = (((81 as i32)) as u16);
__init[0].supported_he40_rate[1][2] = (((73 as i32)) as u16);
__init[0].supported_he80_rate[0][0] = (((360 as i32)) as u16);
__init[0].supported_he80_rate[0][1] = (((340 as i32)) as u16);
__init[0].supported_he80_rate[0][2] = (((306 as i32)) as u16);
__init[0].supported_he80_rate[1][0] = (((180 as i32)) as u16);
__init[0].supported_he80_rate[1][1] = (((170 as i32)) as u16);
__init[0].supported_he80_rate[1][2] = (((153 as i32)) as u16);
__init[0].supported_he160_rate[0][0] = (((721 as i32)) as u16);
__init[0].supported_he160_rate[0][1] = (((681 as i32)) as u16);
__init[0].supported_he160_rate[0][2] = (((613 as i32)) as u16);
__init[0].supported_he160_rate[1][0] = (((360 as i32)) as u16);
__init[0].supported_he160_rate[1][1] = (((340 as i32)) as u16);
__init[0].supported_he160_rate[1][2] = (((306 as i32)) as u16);
__init[1].beacon_rate_index = (((1 as i32)) as u8);
__init[1].supported_he20_rate[0][0] = (((172 as i32)) as u16);
__init[1].supported_he20_rate[0][1] = (((163 as i32)) as u16);
__init[1].supported_he20_rate[0][2] = (((146 as i32)) as u16);
__init[1].supported_he20_rate[1][0] = (((86 as i32)) as u16);
__init[1].supported_he20_rate[1][1] = (((81 as i32)) as u16);
__init[1].supported_he20_rate[1][2] = (((73 as i32)) as u16);
__init[1].supported_he40_rate[0][0] = (((344 as i32)) as u16);
__init[1].supported_he40_rate[0][1] = (((325 as i32)) as u16);
__init[1].supported_he40_rate[0][2] = (((293 as i32)) as u16);
__init[1].supported_he40_rate[1][0] = (((172 as i32)) as u16);
__init[1].supported_he40_rate[1][1] = (((163 as i32)) as u16);
__init[1].supported_he40_rate[1][2] = (((146 as i32)) as u16);
__init[1].supported_he80_rate[0][0] = (((721 as i32)) as u16);
__init[1].supported_he80_rate[0][1] = (((681 as i32)) as u16);
__init[1].supported_he80_rate[0][2] = (((613 as i32)) as u16);
__init[1].supported_he80_rate[1][0] = (((360 as i32)) as u16);
__init[1].supported_he80_rate[1][1] = (((340 as i32)) as u16);
__init[1].supported_he80_rate[1][2] = (((306 as i32)) as u16);
__init[1].supported_he160_rate[0][0] = (((1441 as i32)) as u16);
__init[1].supported_he160_rate[0][1] = (((1361 as i32)) as u16);
__init[1].supported_he160_rate[0][2] = (((1225 as i32)) as u16);
__init[1].supported_he160_rate[1][0] = (((721 as i32)) as u16);
__init[1].supported_he160_rate[1][1] = (((681 as i32)) as u16);
__init[1].supported_he160_rate[1][2] = (((613 as i32)) as u16);
__init[2].beacon_rate_index = (((2 as i32)) as u8);
__init[2].supported_he20_rate[0][0] = (((258 as i32)) as u16);
__init[2].supported_he20_rate[0][1] = (((244 as i32)) as u16);
__init[2].supported_he20_rate[0][2] = (((219 as i32)) as u16);
__init[2].supported_he20_rate[1][0] = (0 as u16);
__init[2].supported_he40_rate[0][0] = (((516 as i32)) as u16);
__init[2].supported_he40_rate[0][1] = (((488 as i32)) as u16);
__init[2].supported_he40_rate[0][2] = (((439 as i32)) as u16);
__init[2].supported_he40_rate[1][0] = (0 as u16);
__init[2].supported_he80_rate[0][0] = (((1081 as i32)) as u16);
__init[2].supported_he80_rate[0][1] = (((1021 as i32)) as u16);
__init[2].supported_he80_rate[0][2] = (((919 as i32)) as u16);
__init[2].supported_he80_rate[1][0] = (0 as u16);
__init[2].supported_he160_rate[0][0] = (((2162 as i32)) as u16);
__init[2].supported_he160_rate[0][1] = (((2042 as i32)) as u16);
__init[2].supported_he160_rate[0][2] = (((1838 as i32)) as u16);
__init[2].supported_he160_rate[1][0] = (0 as u16);
__init[3].beacon_rate_index = (((3 as i32)) as u8);
__init[3].supported_he20_rate[0][0] = (((344 as i32)) as u16);
__init[3].supported_he20_rate[0][1] = (((325 as i32)) as u16);
__init[3].supported_he20_rate[0][2] = (((293 as i32)) as u16);
__init[3].supported_he20_rate[1][0] = (((172 as i32)) as u16);
__init[3].supported_he20_rate[1][1] = (((163 as i32)) as u16);
__init[3].supported_he20_rate[1][2] = (((146 as i32)) as u16);
__init[3].supported_he40_rate[0][0] = (((688 as i32)) as u16);
__init[3].supported_he40_rate[0][1] = (((650 as i32)) as u16);
__init[3].supported_he40_rate[0][2] = (((585 as i32)) as u16);
__init[3].supported_he40_rate[1][0] = (((344 as i32)) as u16);
__init[3].supported_he40_rate[1][1] = (((325 as i32)) as u16);
__init[3].supported_he40_rate[1][2] = (((293 as i32)) as u16);
__init[3].supported_he80_rate[0][0] = (((1441 as i32)) as u16);
__init[3].supported_he80_rate[0][1] = (((1361 as i32)) as u16);
__init[3].supported_he80_rate[0][2] = (((1225 as i32)) as u16);
__init[3].supported_he80_rate[1][0] = (((721 as i32)) as u16);
__init[3].supported_he80_rate[1][1] = (((681 as i32)) as u16);
__init[3].supported_he80_rate[1][2] = (((613 as i32)) as u16);
__init[3].supported_he160_rate[0][0] = (((2882 as i32)) as u16);
__init[3].supported_he160_rate[0][1] = (((2722 as i32)) as u16);
__init[3].supported_he160_rate[0][2] = (((2450 as i32)) as u16);
__init[3].supported_he160_rate[1][0] = (((1441 as i32)) as u16);
__init[3].supported_he160_rate[1][1] = (((1361 as i32)) as u16);
__init[3].supported_he160_rate[1][2] = (((1225 as i32)) as u16);
__init[4].beacon_rate_index = (((4 as i32)) as u8);
__init[4].supported_he20_rate[0][0] = (((516 as i32)) as u16);
__init[4].supported_he20_rate[0][1] = (((488 as i32)) as u16);
__init[4].supported_he20_rate[0][2] = (((439 as i32)) as u16);
__init[4].supported_he20_rate[1][0] = (((258 as i32)) as u16);
__init[4].supported_he20_rate[1][1] = (((244 as i32)) as u16);
__init[4].supported_he20_rate[1][2] = (((219 as i32)) as u16);
__init[4].supported_he40_rate[0][0] = (((1032 as i32)) as u16);
__init[4].supported_he40_rate[0][1] = (((975 as i32)) as u16);
__init[4].supported_he40_rate[0][2] = (((878 as i32)) as u16);
__init[4].supported_he40_rate[1][0] = (((516 as i32)) as u16);
__init[4].supported_he40_rate[1][1] = (((488 as i32)) as u16);
__init[4].supported_he40_rate[1][2] = (((439 as i32)) as u16);
__init[4].supported_he80_rate[0][0] = (((2162 as i32)) as u16);
__init[4].supported_he80_rate[0][1] = (((2042 as i32)) as u16);
__init[4].supported_he80_rate[0][2] = (((1838 as i32)) as u16);
__init[4].supported_he80_rate[1][0] = (((1081 as i32)) as u16);
__init[4].supported_he80_rate[1][1] = (((1021 as i32)) as u16);
__init[4].supported_he80_rate[1][2] = (((919 as i32)) as u16);
__init[4].supported_he160_rate[0][0] = (((4324 as i32)) as u16);
__init[4].supported_he160_rate[0][1] = (((4083 as i32)) as u16);
__init[4].supported_he160_rate[0][2] = (((3675 as i32)) as u16);
__init[4].supported_he160_rate[1][0] = (((2162 as i32)) as u16);
__init[4].supported_he160_rate[1][1] = (((2042 as i32)) as u16);
__init[4].supported_he160_rate[1][2] = (((1838 as i32)) as u16);
__init[5].beacon_rate_index = (((5 as i32)) as u8);
__init[5].supported_he20_rate[0][0] = (((688 as i32)) as u16);
__init[5].supported_he20_rate[0][1] = (((650 as i32)) as u16);
__init[5].supported_he20_rate[0][2] = (((585 as i32)) as u16);
__init[5].supported_he20_rate[1][0] = (0 as u16);
__init[5].supported_he40_rate[0][0] = (((1376 as i32)) as u16);
__init[5].supported_he40_rate[0][1] = (((1300 as i32)) as u16);
__init[5].supported_he40_rate[0][2] = (((1170 as i32)) as u16);
__init[5].supported_he40_rate[1][0] = (0 as u16);
__init[5].supported_he80_rate[0][0] = (((2882 as i32)) as u16);
__init[5].supported_he80_rate[0][1] = (((2722 as i32)) as u16);
__init[5].supported_he80_rate[0][2] = (((2450 as i32)) as u16);
__init[5].supported_he80_rate[1][0] = (0 as u16);
__init[5].supported_he160_rate[0][0] = (((5765 as i32)) as u16);
__init[5].supported_he160_rate[0][1] = (((5444 as i32)) as u16);
__init[5].supported_he160_rate[0][2] = (((4900 as i32)) as u16);
__init[5].supported_he160_rate[1][0] = (0 as u16);
__init[6].beacon_rate_index = (((6 as i32)) as u8);
__init[6].supported_he20_rate[0][0] = (((774 as i32)) as u16);
__init[6].supported_he20_rate[0][1] = (((731 as i32)) as u16);
__init[6].supported_he20_rate[0][2] = (((658 as i32)) as u16);
__init[6].supported_he20_rate[1][0] = (0 as u16);
__init[6].supported_he40_rate[0][0] = (((1549 as i32)) as u16);
__init[6].supported_he40_rate[0][1] = (((1463 as i32)) as u16);
__init[6].supported_he40_rate[0][2] = (((1316 as i32)) as u16);
__init[6].supported_he40_rate[1][0] = (0 as u16);
__init[6].supported_he80_rate[0][0] = (((3243 as i32)) as u16);
__init[6].supported_he80_rate[0][1] = (((3063 as i32)) as u16);
__init[6].supported_he80_rate[0][2] = (((2756 as i32)) as u16);
__init[6].supported_he80_rate[1][0] = (0 as u16);
__init[6].supported_he160_rate[0][0] = (((6485 as i32)) as u16);
__init[6].supported_he160_rate[0][1] = (((6125 as i32)) as u16);
__init[6].supported_he160_rate[0][2] = (((5513 as i32)) as u16);
__init[6].supported_he160_rate[1][0] = (0 as u16);
__init[7].beacon_rate_index = (((7 as i32)) as u8);
__init[7].supported_he20_rate[0][0] = (((860 as i32)) as u16);
__init[7].supported_he20_rate[0][1] = (((813 as i32)) as u16);
__init[7].supported_he20_rate[0][2] = (((731 as i32)) as u16);
__init[7].supported_he20_rate[1][0] = (0 as u16);
__init[7].supported_he40_rate[0][0] = (((1721 as i32)) as u16);
__init[7].supported_he40_rate[0][1] = (((1625 as i32)) as u16);
__init[7].supported_he40_rate[0][2] = (((1463 as i32)) as u16);
__init[7].supported_he40_rate[1][0] = (0 as u16);
__init[7].supported_he80_rate[0][0] = (((3603 as i32)) as u16);
__init[7].supported_he80_rate[0][1] = (((3403 as i32)) as u16);
__init[7].supported_he80_rate[0][2] = (((3063 as i32)) as u16);
__init[7].supported_he80_rate[1][0] = (0 as u16);
__init[7].supported_he160_rate[0][0] = (((7206 as i32)) as u16);
__init[7].supported_he160_rate[0][1] = (((6806 as i32)) as u16);
__init[7].supported_he160_rate[0][2] = (((6125 as i32)) as u16);
__init[7].supported_he160_rate[1][0] = (0 as u16);
__init[8].beacon_rate_index = (((8 as i32)) as u8);
__init[8].supported_he20_rate[0][0] = (((1032 as i32)) as u16);
__init[8].supported_he20_rate[0][1] = (((975 as i32)) as u16);
__init[8].supported_he20_rate[0][2] = (((878 as i32)) as u16);
__init[8].supported_he20_rate[1][0] = (0 as u16);
__init[8].supported_he40_rate[0][0] = (((2065 as i32)) as u16);
__init[8].supported_he40_rate[0][1] = (((1950 as i32)) as u16);
__init[8].supported_he40_rate[0][2] = (((1755 as i32)) as u16);
__init[8].supported_he40_rate[1][0] = (0 as u16);
__init[8].supported_he80_rate[0][0] = (((4324 as i32)) as u16);
__init[8].supported_he80_rate[0][1] = (((4083 as i32)) as u16);
__init[8].supported_he80_rate[0][2] = (((3675 as i32)) as u16);
__init[8].supported_he80_rate[1][0] = (0 as u16);
__init[8].supported_he160_rate[0][0] = (((8647 as i32)) as u16);
__init[8].supported_he160_rate[0][1] = (((8167 as i32)) as u16);
__init[8].supported_he160_rate[0][2] = (((7350 as i32)) as u16);
__init[8].supported_he160_rate[1][0] = (0 as u16);
__init[9].beacon_rate_index = (((9 as i32)) as u8);
__init[9].supported_he20_rate[0][0] = (((1147 as i32)) as u16);
__init[9].supported_he20_rate[0][1] = (((1083 as i32)) as u16);
__init[9].supported_he20_rate[0][2] = (((975 as i32)) as u16);
__init[9].supported_he20_rate[1][0] = (0 as u16);
__init[9].supported_he40_rate[0][0] = (((2294 as i32)) as u16);
__init[9].supported_he40_rate[0][1] = (((2167 as i32)) as u16);
__init[9].supported_he40_rate[0][2] = (((1950 as i32)) as u16);
__init[9].supported_he40_rate[1][0] = (0 as u16);
__init[9].supported_he80_rate[0][0] = (((4804 as i32)) as u16);
__init[9].supported_he80_rate[0][1] = (((4537 as i32)) as u16);
__init[9].supported_he80_rate[0][2] = (((4083 as i32)) as u16);
__init[9].supported_he80_rate[1][0] = (0 as u16);
__init[9].supported_he160_rate[0][0] = (((9607 as i32)) as u16);
__init[9].supported_he160_rate[0][1] = (((9074 as i32)) as u16);
__init[9].supported_he160_rate[0][2] = (((8166 as i32)) as u16);
__init[9].supported_he160_rate[1][0] = (0 as u16);
__init[10].beacon_rate_index = (((10 as i32)) as u8);
__init[10].supported_he20_rate[0][0] = (((1290 as i32)) as u16);
__init[10].supported_he20_rate[0][1] = (((1219 as i32)) as u16);
__init[10].supported_he20_rate[0][2] = (((1097 as i32)) as u16);
__init[10].supported_he20_rate[1][0] = (0 as u16);
__init[10].supported_he40_rate[0][0] = (((2581 as i32)) as u16);
__init[10].supported_he40_rate[0][1] = (((2438 as i32)) as u16);
__init[10].supported_he40_rate[0][2] = (((2194 as i32)) as u16);
__init[10].supported_he40_rate[1][0] = (0 as u16);
__init[10].supported_he80_rate[0][0] = (((5404 as i32)) as u16);
__init[10].supported_he80_rate[0][1] = (((5104 as i32)) as u16);
__init[10].supported_he80_rate[0][2] = (((4594 as i32)) as u16);
__init[10].supported_he80_rate[1][0] = (0 as u16);
__init[10].supported_he160_rate[0][0] = (((10809 as i32)) as u16);
__init[10].supported_he160_rate[0][1] = (((10208 as i32)) as u16);
__init[10].supported_he160_rate[0][2] = (((9188 as i32)) as u16);
__init[10].supported_he160_rate[1][0] = (0 as u16);
__init[11].beacon_rate_index = (((11 as i32)) as u8);
__init[11].supported_he20_rate[0][0] = (((1434 as i32)) as u16);
__init[11].supported_he20_rate[0][1] = (((1354 as i32)) as u16);
__init[11].supported_he20_rate[0][2] = (((1219 as i32)) as u16);
__init[11].supported_he20_rate[1][0] = (0 as u16);
__init[11].supported_he40_rate[0][0] = (((2868 as i32)) as u16);
__init[11].supported_he40_rate[0][1] = (((2708 as i32)) as u16);
__init[11].supported_he40_rate[0][2] = (((2438 as i32)) as u16);
__init[11].supported_he40_rate[1][0] = (0 as u16);
__init[11].supported_he80_rate[0][0] = (((6004 as i32)) as u16);
__init[11].supported_he80_rate[0][1] = (((5671 as i32)) as u16);
__init[11].supported_he80_rate[0][2] = (((5104 as i32)) as u16);
__init[11].supported_he80_rate[1][0] = (0 as u16);
__init[11].supported_he160_rate[0][0] = (((12010 as i32)) as u16);
__init[11].supported_he160_rate[0][1] = (((11342 as i32)) as u16);
__init[11].supported_he160_rate[0][2] = (((10208 as i32)) as u16);
__init[11].supported_he160_rate[1][0] = (0 as u16);
__init[12].beacon_rate_index = (((12 as i32)) as u8);
__init[12].supported_he20_rate[0][0] = (((1549 as i32)) as u16);
__init[12].supported_he20_rate[0][1] = (((1463 as i32)) as u16);
__init[12].supported_he20_rate[0][2] = (((1316 as i32)) as u16);
__init[12].supported_he20_rate[1][0] = (0 as u16);
__init[12].supported_he40_rate[0][0] = (((3097 as i32)) as u16);
__init[12].supported_he40_rate[0][1] = (((2925 as i32)) as u16);
__init[12].supported_he40_rate[0][2] = (((2633 as i32)) as u16);
__init[12].supported_he40_rate[1][0] = (0 as u16);
__init[12].supported_he80_rate[0][0] = (((6485 as i32)) as u16);
__init[12].supported_he80_rate[0][1] = (((6125 as i32)) as u16);
__init[12].supported_he80_rate[0][2] = (((5513 as i32)) as u16);
__init[12].supported_he80_rate[1][0] = (0 as u16);
__init[12].supported_he160_rate[0][0] = (((12971 as i32)) as u16);
__init[12].supported_he160_rate[0][1] = (((12250 as i32)) as u16);
__init[12].supported_he160_rate[0][2] = (((11025 as i32)) as u16);
__init[12].supported_he160_rate[1][0] = (0 as u16);
__init[13].beacon_rate_index = (((13 as i32)) as u8);
__init[13].supported_he20_rate[0][0] = (((1721 as i32)) as u16);
__init[13].supported_he20_rate[0][1] = (((1625 as i32)) as u16);
__init[13].supported_he20_rate[0][2] = (((1463 as i32)) as u16);
__init[13].supported_he20_rate[1][0] = (0 as u16);
__init[13].supported_he40_rate[0][0] = (((3441 as i32)) as u16);
__init[13].supported_he40_rate[0][1] = (((3250 as i32)) as u16);
__init[13].supported_he40_rate[0][2] = (((2925 as i32)) as u16);
__init[13].supported_he40_rate[1][0] = (0 as u16);
__init[13].supported_he80_rate[0][0] = (((7206 as i32)) as u16);
__init[13].supported_he80_rate[0][1] = (((6806 as i32)) as u16);
__init[13].supported_he80_rate[0][2] = (((6125 as i32)) as u16);
__init[13].supported_he80_rate[1][0] = (0 as u16);
__init[13].supported_he160_rate[0][0] = (((14412 as i32)) as u16);
__init[13].supported_he160_rate[0][1] = (((13611 as i32)) as u16);
__init[13].supported_he160_rate[0][2] = (((12250 as i32)) as u16);
__init[13].supported_he160_rate[1][0] = (0 as u16);
__init } };
    pub static he_mcs_nss2: [index_he_data_rate_type; 14] = unsafe { { let mut __init: [index_he_data_rate_type; 14] = core::mem::zeroed();
__init[0].beacon_rate_index = (0 as u8);
__init[0].supported_he20_rate[0][0] = (((172 as i32)) as u16);
__init[0].supported_he20_rate[0][1] = (((163 as i32)) as u16);
__init[0].supported_he20_rate[0][2] = (((146 as i32)) as u16);
__init[0].supported_he20_rate[1][0] = (((86 as i32)) as u16);
__init[0].supported_he20_rate[1][1] = (((81 as i32)) as u16);
__init[0].supported_he20_rate[1][2] = (((73 as i32)) as u16);
__init[0].supported_he40_rate[0][0] = (((344 as i32)) as u16);
__init[0].supported_he40_rate[0][1] = (((325 as i32)) as u16);
__init[0].supported_he40_rate[0][2] = (((293 as i32)) as u16);
__init[0].supported_he40_rate[1][0] = (((172 as i32)) as u16);
__init[0].supported_he40_rate[1][1] = (((163 as i32)) as u16);
__init[0].supported_he40_rate[1][2] = (((146 as i32)) as u16);
__init[0].supported_he80_rate[0][0] = (((721 as i32)) as u16);
__init[0].supported_he80_rate[0][1] = (((681 as i32)) as u16);
__init[0].supported_he80_rate[0][2] = (((613 as i32)) as u16);
__init[0].supported_he80_rate[1][0] = (((360 as i32)) as u16);
__init[0].supported_he80_rate[1][1] = (((340 as i32)) as u16);
__init[0].supported_he80_rate[1][2] = (((306 as i32)) as u16);
__init[0].supported_he160_rate[0][0] = (((1441 as i32)) as u16);
__init[0].supported_he160_rate[0][1] = (((1361 as i32)) as u16);
__init[0].supported_he160_rate[0][2] = (((1225 as i32)) as u16);
__init[0].supported_he160_rate[1][0] = (((721 as i32)) as u16);
__init[0].supported_he160_rate[1][1] = (((681 as i32)) as u16);
__init[0].supported_he160_rate[1][2] = (((613 as i32)) as u16);
__init[1].beacon_rate_index = (((1 as i32)) as u8);
__init[1].supported_he20_rate[0][0] = (((344 as i32)) as u16);
__init[1].supported_he20_rate[0][1] = (((325 as i32)) as u16);
__init[1].supported_he20_rate[0][2] = (((293 as i32)) as u16);
__init[1].supported_he20_rate[1][0] = (((172 as i32)) as u16);
__init[1].supported_he20_rate[1][1] = (((163 as i32)) as u16);
__init[1].supported_he20_rate[1][2] = (((146 as i32)) as u16);
__init[1].supported_he40_rate[0][0] = (((688 as i32)) as u16);
__init[1].supported_he40_rate[0][1] = (((650 as i32)) as u16);
__init[1].supported_he40_rate[0][2] = (((585 as i32)) as u16);
__init[1].supported_he40_rate[1][0] = (((344 as i32)) as u16);
__init[1].supported_he40_rate[1][1] = (((325 as i32)) as u16);
__init[1].supported_he40_rate[1][2] = (((293 as i32)) as u16);
__init[1].supported_he80_rate[0][0] = (((1441 as i32)) as u16);
__init[1].supported_he80_rate[0][1] = (((1361 as i32)) as u16);
__init[1].supported_he80_rate[0][2] = (((1225 as i32)) as u16);
__init[1].supported_he80_rate[1][0] = (((721 as i32)) as u16);
__init[1].supported_he80_rate[1][1] = (((681 as i32)) as u16);
__init[1].supported_he80_rate[1][2] = (((613 as i32)) as u16);
__init[1].supported_he160_rate[0][0] = (((2882 as i32)) as u16);
__init[1].supported_he160_rate[0][1] = (((2722 as i32)) as u16);
__init[1].supported_he160_rate[0][2] = (((2450 as i32)) as u16);
__init[1].supported_he160_rate[1][0] = (((1441 as i32)) as u16);
__init[1].supported_he160_rate[1][1] = (((1361 as i32)) as u16);
__init[1].supported_he160_rate[1][2] = (((1225 as i32)) as u16);
__init[2].beacon_rate_index = (((2 as i32)) as u8);
__init[2].supported_he20_rate[0][0] = (((516 as i32)) as u16);
__init[2].supported_he20_rate[0][1] = (((488 as i32)) as u16);
__init[2].supported_he20_rate[0][2] = (((439 as i32)) as u16);
__init[2].supported_he20_rate[1][0] = (0 as u16);
__init[2].supported_he40_rate[0][0] = (((1032 as i32)) as u16);
__init[2].supported_he40_rate[0][1] = (((975 as i32)) as u16);
__init[2].supported_he40_rate[0][2] = (((878 as i32)) as u16);
__init[2].supported_he40_rate[1][0] = (0 as u16);
__init[2].supported_he80_rate[0][0] = (((2162 as i32)) as u16);
__init[2].supported_he80_rate[0][1] = (((2042 as i32)) as u16);
__init[2].supported_he80_rate[0][2] = (((1838 as i32)) as u16);
__init[2].supported_he80_rate[1][0] = (0 as u16);
__init[2].supported_he160_rate[0][0] = (((4324 as i32)) as u16);
__init[2].supported_he160_rate[0][1] = (((4083 as i32)) as u16);
__init[2].supported_he160_rate[0][2] = (((3675 as i32)) as u16);
__init[2].supported_he160_rate[1][0] = (0 as u16);
__init[3].beacon_rate_index = (((3 as i32)) as u8);
__init[3].supported_he20_rate[0][0] = (((688 as i32)) as u16);
__init[3].supported_he20_rate[0][1] = (((650 as i32)) as u16);
__init[3].supported_he20_rate[0][2] = (((585 as i32)) as u16);
__init[3].supported_he20_rate[1][0] = (((344 as i32)) as u16);
__init[3].supported_he20_rate[1][1] = (((325 as i32)) as u16);
__init[3].supported_he20_rate[1][2] = (((293 as i32)) as u16);
__init[3].supported_he40_rate[0][0] = (((1376 as i32)) as u16);
__init[3].supported_he40_rate[0][1] = (((1300 as i32)) as u16);
__init[3].supported_he40_rate[0][2] = (((1170 as i32)) as u16);
__init[3].supported_he40_rate[1][0] = (((688 as i32)) as u16);
__init[3].supported_he40_rate[1][1] = (((650 as i32)) as u16);
__init[3].supported_he40_rate[1][2] = (((585 as i32)) as u16);
__init[3].supported_he80_rate[0][0] = (((2882 as i32)) as u16);
__init[3].supported_he80_rate[0][1] = (((2722 as i32)) as u16);
__init[3].supported_he80_rate[0][2] = (((2450 as i32)) as u16);
__init[3].supported_he80_rate[1][0] = (((1441 as i32)) as u16);
__init[3].supported_he80_rate[1][1] = (((1361 as i32)) as u16);
__init[3].supported_he80_rate[1][2] = (((1225 as i32)) as u16);
__init[3].supported_he160_rate[0][0] = (((5765 as i32)) as u16);
__init[3].supported_he160_rate[0][1] = (((5444 as i32)) as u16);
__init[3].supported_he160_rate[0][2] = (((4900 as i32)) as u16);
__init[3].supported_he160_rate[1][0] = (((2882 as i32)) as u16);
__init[3].supported_he160_rate[1][1] = (((2722 as i32)) as u16);
__init[3].supported_he160_rate[1][2] = (((2450 as i32)) as u16);
__init[4].beacon_rate_index = (((4 as i32)) as u8);
__init[4].supported_he20_rate[0][0] = (((1032 as i32)) as u16);
__init[4].supported_he20_rate[0][1] = (((975 as i32)) as u16);
__init[4].supported_he20_rate[0][2] = (((878 as i32)) as u16);
__init[4].supported_he20_rate[1][0] = (((516 as i32)) as u16);
__init[4].supported_he20_rate[1][1] = (((488 as i32)) as u16);
__init[4].supported_he20_rate[1][2] = (((439 as i32)) as u16);
__init[4].supported_he40_rate[0][0] = (((2065 as i32)) as u16);
__init[4].supported_he40_rate[0][1] = (((1950 as i32)) as u16);
__init[4].supported_he40_rate[0][2] = (((1755 as i32)) as u16);
__init[4].supported_he40_rate[1][0] = (((1032 as i32)) as u16);
__init[4].supported_he40_rate[1][1] = (((975 as i32)) as u16);
__init[4].supported_he40_rate[1][2] = (((878 as i32)) as u16);
__init[4].supported_he80_rate[0][0] = (((4324 as i32)) as u16);
__init[4].supported_he80_rate[0][1] = (((4083 as i32)) as u16);
__init[4].supported_he80_rate[0][2] = (((3675 as i32)) as u16);
__init[4].supported_he80_rate[1][0] = (((2162 as i32)) as u16);
__init[4].supported_he80_rate[1][1] = (((2042 as i32)) as u16);
__init[4].supported_he80_rate[1][2] = (((1838 as i32)) as u16);
__init[4].supported_he160_rate[0][0] = (((8647 as i32)) as u16);
__init[4].supported_he160_rate[0][1] = (((8167 as i32)) as u16);
__init[4].supported_he160_rate[0][2] = (((7350 as i32)) as u16);
__init[4].supported_he160_rate[1][0] = (((4324 as i32)) as u16);
__init[4].supported_he160_rate[1][1] = (((4083 as i32)) as u16);
__init[4].supported_he160_rate[1][2] = (((3675 as i32)) as u16);
__init[5].beacon_rate_index = (((5 as i32)) as u8);
__init[5].supported_he20_rate[0][0] = (((1376 as i32)) as u16);
__init[5].supported_he20_rate[0][1] = (((1300 as i32)) as u16);
__init[5].supported_he20_rate[0][2] = (((1170 as i32)) as u16);
__init[5].supported_he20_rate[1][0] = (0 as u16);
__init[5].supported_he40_rate[0][0] = (((2753 as i32)) as u16);
__init[5].supported_he40_rate[0][1] = (((2600 as i32)) as u16);
__init[5].supported_he40_rate[0][2] = (((2340 as i32)) as u16);
__init[5].supported_he40_rate[1][0] = (0 as u16);
__init[5].supported_he80_rate[0][0] = (((5765 as i32)) as u16);
__init[5].supported_he80_rate[0][1] = (((5444 as i32)) as u16);
__init[5].supported_he80_rate[0][2] = (((4900 as i32)) as u16);
__init[5].supported_he80_rate[1][0] = (0 as u16);
__init[5].supported_he160_rate[0][0] = (((11529 as i32)) as u16);
__init[5].supported_he160_rate[0][1] = (((10889 as i32)) as u16);
__init[5].supported_he160_rate[0][2] = (((9800 as i32)) as u16);
__init[5].supported_he160_rate[1][0] = (0 as u16);
__init[6].beacon_rate_index = (((6 as i32)) as u8);
__init[6].supported_he20_rate[0][0] = (((1549 as i32)) as u16);
__init[6].supported_he20_rate[0][1] = (((1463 as i32)) as u16);
__init[6].supported_he20_rate[0][2] = (((1316 as i32)) as u16);
__init[6].supported_he20_rate[1][0] = (0 as u16);
__init[6].supported_he40_rate[0][0] = (((3097 as i32)) as u16);
__init[6].supported_he40_rate[0][1] = (((2925 as i32)) as u16);
__init[6].supported_he40_rate[0][2] = (((2633 as i32)) as u16);
__init[6].supported_he40_rate[1][0] = (0 as u16);
__init[6].supported_he80_rate[0][0] = (((6485 as i32)) as u16);
__init[6].supported_he80_rate[0][1] = (((6125 as i32)) as u16);
__init[6].supported_he80_rate[0][2] = (((5513 as i32)) as u16);
__init[6].supported_he80_rate[1][0] = (0 as u16);
__init[6].supported_he160_rate[0][0] = (((12971 as i32)) as u16);
__init[6].supported_he160_rate[0][1] = (((12250 as i32)) as u16);
__init[6].supported_he160_rate[0][2] = (((11025 as i32)) as u16);
__init[6].supported_he160_rate[1][0] = (0 as u16);
__init[7].beacon_rate_index = (((7 as i32)) as u8);
__init[7].supported_he20_rate[0][0] = (((1721 as i32)) as u16);
__init[7].supported_he20_rate[0][1] = (((1625 as i32)) as u16);
__init[7].supported_he20_rate[0][2] = (((1463 as i32)) as u16);
__init[7].supported_he20_rate[1][0] = (0 as u16);
__init[7].supported_he40_rate[0][0] = (((3441 as i32)) as u16);
__init[7].supported_he40_rate[0][1] = (((3250 as i32)) as u16);
__init[7].supported_he40_rate[0][2] = (((2925 as i32)) as u16);
__init[7].supported_he40_rate[1][0] = (0 as u16);
__init[7].supported_he80_rate[0][0] = (((7206 as i32)) as u16);
__init[7].supported_he80_rate[0][1] = (((6806 as i32)) as u16);
__init[7].supported_he80_rate[0][2] = (((6125 as i32)) as u16);
__init[7].supported_he80_rate[1][0] = (0 as u16);
__init[7].supported_he160_rate[0][0] = (((14412 as i32)) as u16);
__init[7].supported_he160_rate[0][1] = (((13611 as i32)) as u16);
__init[7].supported_he160_rate[0][2] = (((12250 as i32)) as u16);
__init[7].supported_he160_rate[1][0] = (0 as u16);
__init[8].beacon_rate_index = (((8 as i32)) as u8);
__init[8].supported_he20_rate[0][0] = (((2065 as i32)) as u16);
__init[8].supported_he20_rate[0][1] = (((1950 as i32)) as u16);
__init[8].supported_he20_rate[0][2] = (((1755 as i32)) as u16);
__init[8].supported_he20_rate[1][0] = (0 as u16);
__init[8].supported_he40_rate[0][0] = (((4129 as i32)) as u16);
__init[8].supported_he40_rate[0][1] = (((3900 as i32)) as u16);
__init[8].supported_he40_rate[0][2] = (((3510 as i32)) as u16);
__init[8].supported_he40_rate[1][0] = (0 as u16);
__init[8].supported_he80_rate[0][0] = (((8647 as i32)) as u16);
__init[8].supported_he80_rate[0][1] = (((8167 as i32)) as u16);
__init[8].supported_he80_rate[0][2] = (((7350 as i32)) as u16);
__init[8].supported_he80_rate[1][0] = (0 as u16);
__init[8].supported_he160_rate[0][0] = (((17294 as i32)) as u16);
__init[8].supported_he160_rate[0][1] = (((16333 as i32)) as u16);
__init[8].supported_he160_rate[0][2] = (((14700 as i32)) as u16);
__init[8].supported_he160_rate[1][0] = (0 as u16);
__init[9].beacon_rate_index = (((9 as i32)) as u8);
__init[9].supported_he20_rate[0][0] = (((2294 as i32)) as u16);
__init[9].supported_he20_rate[0][1] = (((2167 as i32)) as u16);
__init[9].supported_he20_rate[0][2] = (((1950 as i32)) as u16);
__init[9].supported_he20_rate[1][0] = (0 as u16);
__init[9].supported_he40_rate[0][0] = (((4588 as i32)) as u16);
__init[9].supported_he40_rate[0][1] = (((4333 as i32)) as u16);
__init[9].supported_he40_rate[0][2] = (((3900 as i32)) as u16);
__init[9].supported_he40_rate[1][0] = (0 as u16);
__init[9].supported_he80_rate[0][0] = (((9607 as i32)) as u16);
__init[9].supported_he80_rate[0][1] = (((9074 as i32)) as u16);
__init[9].supported_he80_rate[0][2] = (((8166 as i32)) as u16);
__init[9].supported_he80_rate[1][0] = (0 as u16);
__init[9].supported_he160_rate[0][0] = (((19215 as i32)) as u16);
__init[9].supported_he160_rate[0][1] = (((18148 as i32)) as u16);
__init[9].supported_he160_rate[0][2] = (((16333 as i32)) as u16);
__init[9].supported_he160_rate[1][0] = (0 as u16);
__init[10].beacon_rate_index = (((10 as i32)) as u8);
__init[10].supported_he20_rate[0][0] = (((2581 as i32)) as u16);
__init[10].supported_he20_rate[0][1] = (((2438 as i32)) as u16);
__init[10].supported_he20_rate[0][2] = (((2194 as i32)) as u16);
__init[10].supported_he20_rate[1][0] = (0 as u16);
__init[10].supported_he40_rate[0][0] = (((5162 as i32)) as u16);
__init[10].supported_he40_rate[0][1] = (((4875 as i32)) as u16);
__init[10].supported_he40_rate[0][2] = (((4388 as i32)) as u16);
__init[10].supported_he40_rate[1][0] = (0 as u16);
__init[10].supported_he80_rate[0][0] = (((10809 as i32)) as u16);
__init[10].supported_he80_rate[0][1] = (((10208 as i32)) as u16);
__init[10].supported_he80_rate[0][2] = (((9188 as i32)) as u16);
__init[10].supported_he80_rate[1][0] = (0 as u16);
__init[10].supported_he160_rate[0][0] = (((21618 as i32)) as u16);
__init[10].supported_he160_rate[0][1] = (((20417 as i32)) as u16);
__init[10].supported_he160_rate[0][2] = (((18375 as i32)) as u16);
__init[10].supported_he160_rate[1][0] = (0 as u16);
__init[11].beacon_rate_index = (((11 as i32)) as u8);
__init[11].supported_he20_rate[0][0] = (((2868 as i32)) as u16);
__init[11].supported_he20_rate[0][1] = (((2708 as i32)) as u16);
__init[11].supported_he20_rate[0][2] = (((2438 as i32)) as u16);
__init[11].supported_he20_rate[1][0] = (0 as u16);
__init[11].supported_he40_rate[0][0] = (((5735 as i32)) as u16);
__init[11].supported_he40_rate[0][1] = (((5417 as i32)) as u16);
__init[11].supported_he40_rate[0][2] = (((4875 as i32)) as u16);
__init[11].supported_he40_rate[1][0] = (0 as u16);
__init[11].supported_he80_rate[0][0] = (((12010 as i32)) as u16);
__init[11].supported_he80_rate[0][1] = (((11343 as i32)) as u16);
__init[11].supported_he80_rate[0][2] = (((10208 as i32)) as u16);
__init[11].supported_he80_rate[1][0] = (0 as u16);
__init[11].supported_he160_rate[0][0] = (((24019 as i32)) as u16);
__init[11].supported_he160_rate[0][1] = (((22685 as i32)) as u16);
__init[11].supported_he160_rate[0][2] = (((20416 as i32)) as u16);
__init[11].supported_he160_rate[1][0] = (0 as u16);
__init[12].beacon_rate_index = (((12 as i32)) as u8);
__init[12].supported_he20_rate[0][0] = (((3097 as i32)) as u16);
__init[12].supported_he20_rate[0][1] = (((2925 as i32)) as u16);
__init[12].supported_he20_rate[0][2] = (((2633 as i32)) as u16);
__init[12].supported_he20_rate[1][0] = (0 as u16);
__init[12].supported_he40_rate[0][0] = (((6194 as i32)) as u16);
__init[12].supported_he40_rate[0][1] = (((5850 as i32)) as u16);
__init[12].supported_he40_rate[0][2] = (((5265 as i32)) as u16);
__init[12].supported_he40_rate[1][0] = (0 as u16);
__init[12].supported_he80_rate[0][0] = (((12971 as i32)) as u16);
__init[12].supported_he80_rate[0][1] = (((12250 as i32)) as u16);
__init[12].supported_he80_rate[0][2] = (((11025 as i32)) as u16);
__init[12].supported_he80_rate[1][0] = (0 as u16);
__init[12].supported_he160_rate[0][0] = (((25941 as i32)) as u16);
__init[12].supported_he160_rate[0][1] = (((24500 as i32)) as u16);
__init[12].supported_he160_rate[0][2] = (((22050 as i32)) as u16);
__init[12].supported_he160_rate[1][0] = (0 as u16);
__init[13].beacon_rate_index = (((13 as i32)) as u8);
__init[13].supported_he20_rate[0][0] = (((3441 as i32)) as u16);
__init[13].supported_he20_rate[0][1] = (((3250 as i32)) as u16);
__init[13].supported_he20_rate[0][2] = (((2925 as i32)) as u16);
__init[13].supported_he20_rate[1][0] = (0 as u16);
__init[13].supported_he40_rate[0][0] = (((6882 as i32)) as u16);
__init[13].supported_he40_rate[0][1] = (((6500 as i32)) as u16);
__init[13].supported_he40_rate[0][2] = (((5850 as i32)) as u16);
__init[13].supported_he40_rate[1][0] = (0 as u16);
__init[13].supported_he80_rate[0][0] = (((14412 as i32)) as u16);
__init[13].supported_he80_rate[0][1] = (((13611 as i32)) as u16);
__init[13].supported_he80_rate[0][2] = (((12250 as i32)) as u16);
__init[13].supported_he80_rate[1][0] = (0 as u16);
__init[13].supported_he160_rate[0][0] = (((28824 as i32)) as u16);
__init[13].supported_he160_rate[0][1] = (((27222 as i32)) as u16);
__init[13].supported_he160_rate[0][2] = (((24500 as i32)) as u16);
__init[13].supported_he160_rate[1][0] = (0 as u16);
__init } };
}
use __globals::mcs_nss1;
use __globals::mcs_nss2;
use __globals::vht_mcs_nss1;
use __globals::vht_mcs_nss2;
use __globals::he_mcs_nss1;
use __globals::he_mcs_nss2;

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mcs_rate_match(mut raw_rate: u16, mut is_he: bool, mut nss1_rate: *const u16, mut nss2_rate: *const u16, mut nss: *mut u8, mut guard_interval: *mut u32) -> u16 {
    let mut gi_index: u8 = 0 as u8;
    let mut gi_index_max: u8 = (((2 as i32)) as u8);
    let mut ret_rate: u16 = (0 as u16);
    if is_he {
        gi_index_max = (((3 as i32)) as u8);
    }
    {
        gi_index = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = gi_index; let __nv = (__old).wrapping_add(1); gi_index = __nv; __old }; }
            if !(((((gi_index) as i32)) < (((gi_index_max) as i32)))) { break '__kf_loop_1; }
            if ((((raw_rate) as i32)) == ((((*(nss1_rate).wrapping_offset((gi_index) as isize))) as i32))) {
                (*(nss)) = (((1 as i32)) as u8);
                ret_rate = (*(nss1_rate).wrapping_offset((gi_index) as isize));
                break '__kf_loop_1;
            }
            if (((((((*(nss))) as i32)) == ((2 as i32)))) && (((((raw_rate) as i32)) == ((((*(nss2_rate).wrapping_offset((gi_index) as isize))) as i32))))) {
                ret_rate = (*(nss2_rate).wrapping_offset((gi_index) as isize));
                break '__kf_loop_1;
            }
        }
    }
    if (ret_rate) != 0 {
        if ((((gi_index) as i32)) == ((1 as i32))) {
            (*(guard_interval)) = (((if (((is_he) as i32)) != 0 { (2 as i32) } else { (1 as i32) })) as u32);
        } else {
            if (((((is_he) as i32)) != 0) && (((((gi_index) as i32)) == ((2 as i32))))) {
                (*(guard_interval)) = (((3 as i32)) as u32);
            } else {
                (*(guard_interval)) = (0 as u32);
            }
        }
    }
    return ret_rate;
}

// source line 342
unsafe extern "C" fn wma_match_he_rate(mut raw_rate: u16, mut rate_flags: u32, mut is_he_mcs_12_13_supported: bool, mut nss: *mut u8, mut dcm: *mut u8, mut guard_interval: *mut u32, mut mcs_rate_flag: *mut u32, mut p_index: *mut u8) -> u16 {
    let mut index: u8 = 0 as u8;
    let mut max_he_mcs_idx: u8 = 0 as u8;
    let mut dcm_index_max: u8 = 0 as u8;
    let mut dcm_index: u8 = 0 as u8;
    let mut match_rate: u16 = 0 as u16;
    let mut nss1_rate: *const u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u16);
    let mut nss2_rate: *const u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u16);
    '__lbl_rate_found: {
        index = (0 as u8);
        dcm_index_max = (((1 as i32)) as u8);
        dcm_index = (0 as u8);
        match_rate = (0 as u16);
        (*(p_index)) = (0 as u8);
        if (!((((rate_flags) & ((((3840 as i32)) as u32)))) != 0)) {
            return (0 as u16);
        }
        if is_he_mcs_12_13_supported {
            max_he_mcs_idx = (((14 as u64)) as u8);
        } else {
            max_he_mcs_idx = (((12 as u64)) as u8);
        }
        {
            index = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((((index) as i32)) < (((max_he_mcs_idx) as i32)))) { break '__kf_loop_1; }
                dcm_index_max = (((if ((((((((((index) as i32)) == ((0 as i32)))) || (((((index) as i32)) == ((1 as i32)))))) || (((((index) as i32)) == ((3 as i32)))))) || (((((index) as i32)) == ((4 as i32))))) { (2 as i32) } else { (1 as i32) })) as u8);
                {
                    dcm_index = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = dcm_index; let __nv = (__old).wrapping_add(1); dcm_index = __nv; __old }; }
                        if !(((((dcm_index) as i32)) < (((dcm_index_max) as i32)))) { break '__kf_loop_2; }
                        if (((rate_flags) & ((((2048 as i32)) as u32)))) != 0 {
                            nss1_rate = (((((((((((&raw const ((*((((&raw const (he_mcs_nss1))) as *const index_he_data_rate_type)).wrapping_offset((index) as isize))).supported_he160_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            nss2_rate = (((((((((((&raw const ((*((((&raw const (he_mcs_nss2))) as *const index_he_data_rate_type)).wrapping_offset((index) as isize))).supported_he160_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            match_rate = wma_mcs_rate_match(raw_rate, ((1 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                            if (match_rate) != 0 {
                                break '__lbl_rate_found;
                            }
                        }
                        if (((rate_flags) & ((((3072 as i32)) as u32)))) != 0 {
                            nss1_rate = (((((((((((&raw const ((*((((&raw const (he_mcs_nss1))) as *const index_he_data_rate_type)).wrapping_offset((index) as isize))).supported_he80_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            nss2_rate = (((((((((((&raw const ((*((((&raw const (he_mcs_nss2))) as *const index_he_data_rate_type)).wrapping_offset((index) as isize))).supported_he80_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            match_rate = wma_mcs_rate_match(raw_rate, ((1 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                            if (match_rate) != 0 {
                                { let __lp = (mcs_rate_flag) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2048 as i32)))) as u32))); *__lp = __nv; __nv };
                                break '__lbl_rate_found;
                            }
                        }
                        if (((rate_flags) & ((((3584 as i32)) as u32)))) != 0 {
                            nss1_rate = (((((((((((&raw const ((*((((&raw const (he_mcs_nss1))) as *const index_he_data_rate_type)).wrapping_offset((index) as isize))).supported_he40_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            nss2_rate = (((((((((((&raw const ((*((((&raw const (he_mcs_nss2))) as *const index_he_data_rate_type)).wrapping_offset((index) as isize))).supported_he40_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            match_rate = wma_mcs_rate_match(raw_rate, ((1 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                            if (match_rate) != 0 {
                                { let __lp = (mcs_rate_flag) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3072 as i32)))) as u32))); *__lp = __nv; __nv };
                                break '__lbl_rate_found;
                            }
                        }
                        if (((rate_flags) & ((((3840 as i32)) as u32)))) != 0 {
                            nss1_rate = (((((((((((&raw const ((*((((&raw const (he_mcs_nss1))) as *const index_he_data_rate_type)).wrapping_offset((index) as isize))).supported_he20_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            nss2_rate = (((((((((((&raw const ((*((((&raw const (he_mcs_nss2))) as *const index_he_data_rate_type)).wrapping_offset((index) as isize))).supported_he20_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            match_rate = wma_mcs_rate_match(raw_rate, ((1 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                            if (match_rate) != 0 {
                                { let __lp = (mcs_rate_flag) as *mut u32; let __old = *__lp; let __nv = (__old & ((((256 as i32)) as u32))); *__lp = __nv; __nv };
                                break '__lbl_rate_found;
                            }
                        }
                    }
                }
            }
        }
    } // label: rate_found
    if (match_rate) != 0 {
        if ((((dcm_index) as i32)) == ((1 as i32))) {
            (*(dcm)) = (((1 as i32)) as u8);
        }
        (*(p_index)) = index;
    }
    return match_rate;
    0 as u16
}

// source line 466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_mcs_idx(mut raw_rate: u16, mut rate_flags: u32, mut is_he_mcs_12_13_supported: bool, mut nss: *mut u8, mut dcm: *mut u8, mut guard_interval: *mut u32, mut mcs_rate_flag: *mut u32) -> u8 {
    let mut index: u8 = 0 as u8;
    let mut match_rate: u16 = 0 as u16;
    let mut max_ht_mcs_idx: u8 = 0 as u8;
    let mut nss1_rate: *const u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u16);
    let mut nss2_rate: *const u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u16);
    '__lbl_rate_found: {
        index = (0 as u8);
        match_rate = (0 as u16);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Rates from FW:  raw_rate:%d rate_flgs: 0x%x is_he_mcs_12_13_supported: %d nss: %d\0".as_ptr()) as *const u8), ((raw_rate) as i32), rate_flags, ((is_he_mcs_12_13_supported) as i32), (((*(nss))) as i32));
        (*(mcs_rate_flag)) = rate_flags;
        match_rate = wma_match_eht_rate(raw_rate, rate_flags, nss, dcm, guard_interval, mcs_rate_flag, (((&raw mut (index))) as *mut u8));
        if (match_rate) != 0 {
            break '__lbl_rate_found;
        }
        match_rate = wma_match_he_rate(raw_rate, rate_flags, is_he_mcs_12_13_supported, nss, dcm, guard_interval, mcs_rate_flag, (((&raw mut (index))) as *mut u8));
        if (match_rate) != 0 {
            break '__lbl_rate_found;
        }
        {
            index = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((((index) as u64)) < ((12 as u64)))) { break '__kf_loop_1; }
                if (((rate_flags) & ((((4096 as i32)) as u32)))) != 0 {
                    nss1_rate = (((((((&raw const ((*((((&raw const (vht_mcs_nss1))) as *const index_vht_data_rate_type)).wrapping_offset((index) as isize))).ht160_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                    nss2_rate = (((((((&raw const ((*((((&raw const (vht_mcs_nss2))) as *const index_vht_data_rate_type)).wrapping_offset((index) as isize))).ht160_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                    match_rate = wma_mcs_rate_match(raw_rate, ((0 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                    if (match_rate) != 0 {
                        break '__lbl_rate_found;
                    }
                }
                if (((rate_flags) & ((((4224 as i32)) as u32)))) != 0 {
                    nss1_rate = (((((((&raw const ((*((((&raw const (vht_mcs_nss1))) as *const index_vht_data_rate_type)).wrapping_offset((index) as isize))).ht80_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                    nss2_rate = (((((((&raw const ((*((((&raw const (vht_mcs_nss2))) as *const index_vht_data_rate_type)).wrapping_offset((index) as isize))).ht80_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                    match_rate = wma_mcs_rate_match(raw_rate, ((0 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                    if (match_rate) != 0 {
                        { let __lp = (mcs_rate_flag) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4096 as i32)))) as u32))); *__lp = __nv; __nv };
                        break '__lbl_rate_found;
                    }
                }
                if (((rate_flags) & ((((4288 as i32)) as u32)))) != 0 {
                    nss1_rate = (((((((&raw const ((*((((&raw const (vht_mcs_nss1))) as *const index_vht_data_rate_type)).wrapping_offset((index) as isize))).ht40_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                    nss2_rate = (((((((&raw const ((*((((&raw const (vht_mcs_nss2))) as *const index_vht_data_rate_type)).wrapping_offset((index) as isize))).ht40_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                    match_rate = wma_mcs_rate_match(raw_rate, ((0 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                    if (match_rate) != 0 {
                        { let __lp = (mcs_rate_flag) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((128 as i32)))) as u32))); *__lp = __nv; __nv };
                        break '__lbl_rate_found;
                    }
                }
                if (((rate_flags) & ((((4320 as i32)) as u32)))) != 0 {
                    nss1_rate = (((((((&raw const ((*((((&raw const (vht_mcs_nss1))) as *const index_vht_data_rate_type)).wrapping_offset((index) as isize))).ht20_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                    nss2_rate = (((((((&raw const ((*((((&raw const (vht_mcs_nss2))) as *const index_vht_data_rate_type)).wrapping_offset((index) as isize))).ht20_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                    match_rate = wma_mcs_rate_match(raw_rate, ((0 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                    if (match_rate) != 0 {
                        { let __lp = (mcs_rate_flag) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((192 as i32)))) as u32))); *__lp = __nv; __nv };
                        break '__lbl_rate_found;
                    }
                }
            }
        }
        max_ht_mcs_idx = (((8 as u64)) as u8);
        {
            index = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((((index) as i32)) < (((max_ht_mcs_idx) as i32)))) { break '__kf_loop_2; }
                if (((rate_flags) & ((((4 as i32)) as u32)))) != 0 {
                    nss1_rate = (((((((&raw const ((*((((&raw const (mcs_nss1))) as *const index_data_rate_type)).wrapping_offset((index) as isize))).ht40_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                    nss2_rate = (((((((&raw const ((*((((&raw const (mcs_nss2))) as *const index_data_rate_type)).wrapping_offset((index) as isize))).ht40_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                    match_rate = wma_mcs_rate_match(raw_rate, ((0 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                    if (match_rate) != 0 {
                        (*(mcs_rate_flag)) = (((4 as i32)) as u32);
                        if (((((*(nss))) as i32)) == ((2 as i32))) {
                            { let __old = index; let __nv = __old.wrapping_add(((((max_ht_mcs_idx) as i32)) as u8)); index = __nv; __nv };
                        }
                        break '__lbl_rate_found;
                    }
                }
                if (((rate_flags) & ((((6 as i32)) as u32)))) != 0 {
                    nss1_rate = (((((((&raw const ((*((((&raw const (mcs_nss1))) as *const index_data_rate_type)).wrapping_offset((index) as isize))).ht20_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                    nss2_rate = (((((((&raw const ((*((((&raw const (mcs_nss2))) as *const index_data_rate_type)).wrapping_offset((index) as isize))).ht20_rate)) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                    match_rate = wma_mcs_rate_match(raw_rate, ((0 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                    if (match_rate) != 0 {
                        (*(mcs_rate_flag)) = (((2 as i32)) as u32);
                        if (((((*(nss))) as i32)) == ((2 as i32))) {
                            { let __old = index; let __nv = __old.wrapping_add(((((max_ht_mcs_idx) as i32)) as u8)); index = __nv; __nv };
                        }
                        break '__lbl_rate_found;
                    }
                }
            }
        }
    } // label: rate_found
    if (((((match_rate) as i32)) != 0) && ((((*(guard_interval))) == ((((1 as i32)) as u32))))) {
        { let __lp = (mcs_rate_flag) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        { let __lp = (mcs_rate_flag) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Matched rate in table: %d index: %d mcs_rate_flag: 0x%x nss %d guard interval %d\0".as_ptr()) as *const u8), ((match_rate) as i32), ((index) as i32), (*(mcs_rate_flag)), (((*(nss))) as i32), (*(guard_interval)));
    return (((if (((match_rate) as i32)) != 0 { ((index) as i32) } else { (255 as i32) })) as u8);
    0 as u8
}

// source line 601
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_lost_link_info_handler(mut wma: *mut t_wma_handle, mut vdev_id: u32, mut rssi: i32) {
    let mut lost_link_info: *mut sir_lost_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_lost_link_info);
    let mut qdf_status: u32 = 0 as u32;
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    if ((vdev_id) >= ((((*(wma)).max_bssid) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_lost_link_info_handler\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    if (((((((wma_is_vdev_up(((vdev_id) as u8))) as i32)) != 0) && ((((((2 as i32)) as u32)) == (((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).r#type))))) && ((((0 as u32)) == (((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).sub_type)))) {
        lim_update_lost_link_rssi((*(wma)).mac_context, ((rssi) as u32));
        lost_link_info = ((__qdf_mem_malloc((8u64), ((b"wma_lost_link_info_handler\0".as_ptr()) as *const u8), (((618 as i32)) as u32))) as *mut sir_lost_link_info);
        if (!(!(lost_link_info).is_null())) {
            return;
        }
        (*(lost_link_info)).vdev_id = vdev_id;
        (*(lost_link_info)).rssi = rssi;
        (sme_msg).r#type = (((5254 as i32)) as u16);
        (sme_msg).bodyptr = ((lost_link_info) as *mut core::ffi::c_void);
        (sme_msg).bodyval = (0 as u32);
        qdf_status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (630 as i32), ((b"wma_lost_link_info_handler\0".as_ptr()) as *const u8));
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to post msg to SME\0".as_ptr()) as *const u8), ((b"wma_lost_link_info_handler\0".as_ptr()) as *const u8));
            __qdf_mem_free(((lost_link_info) as *mut core::ffi::c_void));
        }
    }
}

// source line 644
#[unsafe(no_mangle)]
pub unsafe extern "C" fn host_map_smps_mode(mut fw_smps_mode: u32) -> u32 {
    let mut smps_mode: u32 = (((3 as i32)) as u32);
    match ((fw_smps_mode) as i128) {
        2 => '__kf_sw_1: {
            smps_mode = (0 as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            smps_mode = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            smps_mode = (((3 as i32)) as u32);
        },
    }
    return smps_mode;
}

// source line 669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_smps_mode_to_force_mode_param(mut smps_mode: u8) -> i32 {
    let mut param: i32 = ((22 as i32)).wrapping_neg();
    match ((((smps_mode) as i32)) as i128) {
        0 => '__kf_sw_1: {
            param = (2 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            param = (3 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            param = (1 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: smps mode cannot be mapped :%d\0".as_ptr()) as *const u8), ((b"wma_smps_mode_to_force_mode_param\0".as_ptr()) as *const u8), ((smps_mode) as i32));
        },
    }
    return param;
}

// source line 691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_stats_ext_event_handler(mut handle: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_STATS_EXT_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_STATS_EXT_EVENTID_param_tlvs);
    let mut stats_ext_event: *mut tSirStatsExtEvent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSirStatsExtEvent);
    let mut stats_ext_info: *mut wmi_stats_ext_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_stats_ext_event_fixed_param);
    let mut status: u32 = 0 as u32;
    let mut cds_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut alloc_len: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut ext_stats: cdp_txrx_ext_stats = { let mut __init: cdp_txrx_ext_stats = core::mem::zeroed();
__init.tx_msdu_enqueue = (0 as u32);
__init };
    let mut event_data_capacity: u64 = (0 as u64);
    let mut soc_hdl: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    let mut link_stats: *mut wmi_partner_link_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_partner_link_stats);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Posting stats ext event to SME\0".as_ptr()) as *const u8));
    param_buf = ((event_buf) as *mut WMI_STATS_EXT_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats ext event buf\0".as_ptr()) as *const u8), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(param_buf)).num_partner_link_stats) != 0 {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"number of partner link stats:%d\0".as_ptr()) as *const u8), (*(param_buf)).num_partner_link_stats);
    }
    stats_ext_info = (*(param_buf)).fixed_param;
    { let __old = alloc_len; let __nv = __old.wrapping_add((((8u64)) as u32)); alloc_len = __nv; __nv };
    { let __old = alloc_len; let __nv = __old.wrapping_add((*(stats_ext_info)).data_len); alloc_len = __nv; __nv };
    { let __old = alloc_len; let __nv = __old.wrapping_add((((24u64)) as u32)); alloc_len = __nv; __nv };
    if ((*(param_buf)).num_partner_link_stats) != 0 {
        let mut total_data_len: u32 = (0 as u32);
        link_stats = (*(param_buf)).partner_link_stats;
        if !(link_stats).is_null() {
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(param_buf)).num_partner_link_stats))) { break '__kf_loop_1; }
                    let mut data_len: u32 = (((*(link_stats)).offset).wrapping_add((*(link_stats)).data_length));
                    if ((data_len) > (total_data_len)) {
                        total_data_len = data_len;
                    }
                    { let __old = link_stats; let __nv = (__old).wrapping_offset(1); link_stats = __nv; __old };
                }
            }
            if (!(!((*(param_buf)).partner_link_data).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: partner_link_data is NULL while partner_link_stats present\0".as_ptr()) as *const u8), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if ((total_data_len) > ((*(param_buf)).num_partner_link_data)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: partner_link_data out of bounds: required %u available %u\0".as_ptr()) as *const u8), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8), total_data_len, (*(param_buf)).num_partner_link_data);
                return ((22 as i32)).wrapping_neg();
            }
            { let __old = alloc_len; let __nv = __old.wrapping_add(total_data_len); alloc_len = __nv; __nv };
            { let __old = alloc_len; let __nv = __old.wrapping_add((((((((*(param_buf)).num_partner_link_stats) as u64)).wrapping_mul((24u64)))) as u32)); alloc_len = __nv; __nv };
        }
    }
    if (((((((*(stats_ext_info)).data_len) as u64)) > ((1516 as u64)))) || ((((*(stats_ext_info)).data_len) > ((*(param_buf)).num_data)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Excess data_len:%d, num_data:%d\0".as_ptr()) as *const u8), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8), (*(stats_ext_info)).data_len, (*(param_buf)).num_data);
        return ((22 as i32)).wrapping_neg();
    }
    stats_ext_event = ((__qdf_mem_malloc(((alloc_len) as u64), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8), (((770 as i32)) as u32))) as *mut tSirStatsExtEvent);
    if (!(!(stats_ext_event).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (!(!((*(param_buf)).data).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: stats ext event data TLV is NULL\0".as_ptr()) as *const u8), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((stats_ext_event) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    buf_ptr = (*(param_buf)).data;
    (*(stats_ext_event)).vdev_id = (*(stats_ext_info)).vdev_id;
    (*(stats_ext_event)).event_data_len = (*(stats_ext_info)).data_len;
    event_data_capacity = ((((alloc_len) as u64)).wrapping_sub((8u64)));
    if (((((*(stats_ext_event)).event_data_len) as u64)) > (event_data_capacity)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Initial event_data_len:%u exceeds capacity:%zu\0".as_ptr()) as *const u8), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8), (*(stats_ext_event)).event_data_len, event_data_capacity);
        __qdf_mem_free(((stats_ext_event) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_copy((((((&raw mut (*(stats_ext_event)).event_data)) as *mut u8)) as *mut core::ffi::c_void), ((buf_ptr) as *const core::ffi::c_void), (*(stats_ext_event)).event_data_len);
    cdp_txrx_ext_stats_request(soc_hdl, (0 as u8), (((&raw mut (ext_stats))) as *mut cdp_txrx_ext_stats));
    if (((((((*(stats_ext_event)).event_data_len) as u64)).wrapping_add((24u64)))) > (event_data_capacity)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ext stats copy overflow: used:%u add:%zu cap:%zu\0".as_ptr()) as *const u8), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8), (*(stats_ext_event)).event_data_len, (24u64), event_data_capacity);
        __qdf_mem_free(((stats_ext_event) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_copy(((((((&raw mut (*(stats_ext_event)).event_data)) as *mut u8)).wrapping_offset(((*(stats_ext_event)).event_data_len) as isize)) as *mut core::ffi::c_void), (((((&raw mut (ext_stats))) as *mut cdp_txrx_ext_stats)) as *const core::ffi::c_void), (((24u64)) as u32));
    { let __lp = ((&raw mut (*(stats_ext_event)).event_data_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((24u64)) as u32)); *__lp = __nv; __nv };
    if ((*(param_buf)).num_partner_link_stats) != 0 {
        link_stats = (*(param_buf)).partner_link_stats;
        if !(link_stats).is_null() {
            if (!(!((*(param_buf)).partner_link_data).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: partner_link_data is NULL\0".as_ptr()) as *const u8), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8));
                __qdf_mem_free(((stats_ext_event) as *mut core::ffi::c_void));
                return ((22 as i32)).wrapping_neg();
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(param_buf)).num_partner_link_stats))) { break '__kf_loop_2; }
                    if (((((*(link_stats)).offset) > ((*(param_buf)).num_partner_link_data))) || ((((*(link_stats)).data_length) > ((((*(param_buf)).num_partner_link_data).wrapping_sub((*(link_stats)).offset)))))) {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid partner_link_data bounds: offset %u len %u avail %u\0".as_ptr()) as *const u8), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8), (*(link_stats)).offset, (*(link_stats)).data_length, (*(param_buf)).num_partner_link_data);
                        __qdf_mem_free(((stats_ext_event) as *mut core::ffi::c_void));
                        return ((22 as i32)).wrapping_neg();
                    }
                    if (((((((((*(stats_ext_event)).event_data_len).wrapping_add((*(link_stats)).data_length))) as u64)).wrapping_add((24u64)))) > (event_data_capacity)) {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: partner_link copy overflow: used:%u link:%u ext:%zu cap:%zu\0".as_ptr()) as *const u8), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8), (*(stats_ext_event)).event_data_len, (*(link_stats)).data_length, (24u64), event_data_capacity);
                        __qdf_mem_free(((stats_ext_event) as *mut core::ffi::c_void));
                        return ((22 as i32)).wrapping_neg();
                    }
                    qdf_mem_copy(((((((&raw mut (*(stats_ext_event)).event_data)) as *mut u8)).wrapping_offset(((*(stats_ext_event)).event_data_len) as isize)) as *mut core::ffi::c_void), ((((*(param_buf)).partner_link_data).wrapping_offset(((*(link_stats)).offset) as isize)) as *const core::ffi::c_void), (*(link_stats)).data_length);
                    { let __lp = ((&raw mut (*(stats_ext_event)).event_data_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(link_stats)).data_length); *__lp = __nv; __nv };
                    qdf_mem_copy(((((((&raw mut (*(stats_ext_event)).event_data)) as *mut u8)).wrapping_offset(((*(stats_ext_event)).event_data_len) as isize)) as *mut core::ffi::c_void), (((((&raw mut (ext_stats))) as *mut cdp_txrx_ext_stats)) as *const core::ffi::c_void), (((24u64)) as u32));
                    { let __lp = ((&raw mut (*(stats_ext_event)).event_data_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((24u64)) as u32)); *__lp = __nv; __nv };
                    { let __old = link_stats; let __nv = (__old).wrapping_offset(1); link_stats = __nv; __old };
                }
            }
        }
    }
    (cds_msg).r#type = (((5209 as i32)) as u16);
    (cds_msg).bodyptr = ((stats_ext_event) as *mut core::ffi::c_void);
    (cds_msg).bodyval = (0 as u32);
    status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (cds_msg))) as *mut scheduler_msg), (875 as i32), ((b"wma_stats_ext_event_handler\0".as_ptr()) as *const u8));
    if ((status) != ((0 as u32))) {
        __qdf_mem_free(((stats_ext_event) as *mut core::ffi::c_void));
        return ((14 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"stats ext event Posted to SME\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_profile_data_report_event_handler(mut handle: *mut core::ffi::c_void, mut event_buf: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_WLAN_PROFILE_DATA_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_WLAN_PROFILE_DATA_EVENTID_param_tlvs);
    let mut profile_ctx: *mut _wmi_wlan_profile_ctx_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _wmi_wlan_profile_ctx_t);
    let mut profile_data: *mut _wmi_wlan_profile_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _wmi_wlan_profile_t);
    let mut i: u32 = (0 as u32);
    let mut entries: u32 = 0 as u32;
    let mut temp_str: [u8; 150] = core::mem::zeroed::<[u8; 150]>();
    param_buf = ((event_buf) as *mut WMI_WLAN_PROFILE_DATA_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid profile data event buf\0".as_ptr()) as *const u8), ((b"wma_profile_data_report_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    profile_ctx = (*(param_buf)).profile_ctx;
    entries = (*(profile_ctx)).bin_count;
    if ((entries) > ((*(param_buf)).num_profile_data)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW bin count %d more than data %d in TLV hdr\0".as_ptr()) as *const u8), ((b"wma_profile_data_report_event_handler\0".as_ptr()) as *const u8), entries, (*(param_buf)).num_profile_data);
        return ((22 as i32)).wrapping_neg();
    }
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"Profile data stats\n\0".as_ptr()) as *const u8));
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"TOT: %d\ntx_msdu_cnt: %d\ntx_mpdu_cnt: %d\ntx_ppdu_cnt: %d\nrx_msdu_cnt: %d\nrx_mpdu_cnt: %d\nbin_count: %d\n\0".as_ptr()) as *const u8), (*(profile_ctx)).tot, (*(profile_ctx)).tx_msdu_cnt, (*(profile_ctx)).tx_mpdu_cnt, (*(profile_ctx)).tx_ppdu_cnt, (*(profile_ctx)).rx_msdu_cnt, (*(profile_ctx)).rx_mpdu_cnt, (*(profile_ctx)).bin_count);
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"Profile ID: Count: TOT: Min: Max: hist_intvl: hist[0]: hist[1]:hist[2]\0".as_ptr()) as *const u8));
    profile_data = (*(param_buf)).profile_data;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (entries))) { break '__kf_loop_1; }
            if ((i) == ((((32 as i32)) as u32))) {
                break '__kf_loop_1;
            }
            snprintf((((&raw mut (temp_str))) as *mut u8), (150u64), ((b" %d : %d : %d : %d : %d : %d : %d : %d : %d\0".as_ptr()) as *const u8), ((*(profile_data).wrapping_offset((i) as isize))).id, ((*(profile_data).wrapping_offset((i) as isize))).cnt, ((*(profile_data).wrapping_offset((i) as isize))).tot, ((*(profile_data).wrapping_offset((i) as isize))).min, ((*(profile_data).wrapping_offset((i) as isize))).max, ((*(profile_data).wrapping_offset((i) as isize))).hist_intvl, (*((((&raw mut ((*(profile_data).wrapping_offset((i) as isize))).hist)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(profile_data).wrapping_offset((i) as isize))).hist)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut ((*(profile_data).wrapping_offset((i) as isize))).hist)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (temp_str))) as *mut u8));
        }
    }
    return (0 as i32);
}

// source line 1083
unsafe extern "C" fn wma_get_ll_stats_ext_buf(mut len: *mut u32, mut peer_num: u32, mut fixed_param: *mut wmi_report_stats_event_fixed_param) -> *mut tSirLLStatsResults {
    let mut buf: *mut tSirLLStatsResults = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSirLLStatsResults);
    let mut buf_len: u32 = 0 as u32;
    let mut total_array_len: u32 = 0 as u32;
    let mut total_peer_len: u32 = 0 as u32;
    let mut excess_data: bool = ((0 as i32)) != 0;
    if (((!(!(len).is_null()))) || ((!(!(fixed_param).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid input parameters\0".as_ptr()) as *const u8), ((b"wma_get_ll_stats_ext_buf\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSirLLStatsResults);
    }
    buf_len = (((92 as u64)) as u32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if (((((*(fixed_param)).num_chan_cca_stats) as u64)) > ((42 as u64))) {
                excess_data = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
            { let __old = buf_len; let __nv = __old.wrapping_add((((((((*(fixed_param)).num_chan_cca_stats) as u64)).wrapping_mul((36u64)))) as u32)); buf_len = __nv; __nv };
            if (((*(fixed_param)).tx_mpdu_aggr_array_len) > ((((1536 as i32)) as u32))) {
                excess_data = ((1 as i32)) != 0;
                break '__kf_loop_1;
            } else {
                total_array_len = (*(fixed_param)).tx_mpdu_aggr_array_len;
            }
            if (((*(fixed_param)).tx_succ_mcs_array_len) > ((((((1536 as i32)) as u32)).wrapping_sub(total_array_len)))) {
                excess_data = ((1 as i32)) != 0;
                break '__kf_loop_1;
            } else {
                { let __old = total_array_len; let __nv = __old.wrapping_add((*(fixed_param)).tx_succ_mcs_array_len); total_array_len = __nv; __nv };
            }
            if (((*(fixed_param)).tx_fail_mcs_array_len) > ((((((1536 as i32)) as u32)).wrapping_sub(total_array_len)))) {
                excess_data = ((1 as i32)) != 0;
                break '__kf_loop_1;
            } else {
                { let __old = total_array_len; let __nv = __old.wrapping_add((*(fixed_param)).tx_fail_mcs_array_len); total_array_len = __nv; __nv };
            }
            if (((*(fixed_param)).tx_ppdu_delay_array_len) > ((((((1536 as i32)) as u32)).wrapping_sub(total_array_len)))) {
                excess_data = ((1 as i32)) != 0;
                break '__kf_loop_1;
            } else {
                { let __old = total_array_len; let __nv = __old.wrapping_add((*(fixed_param)).tx_ppdu_delay_array_len); total_array_len = __nv; __nv };
            }
            if (((*(fixed_param)).rx_mpdu_aggr_array_len) > ((((((1536 as i32)) as u32)).wrapping_sub(total_array_len)))) {
                excess_data = ((1 as i32)) != 0;
                break '__kf_loop_1;
            } else {
                { let __old = total_array_len; let __nv = __old.wrapping_add((*(fixed_param)).rx_mpdu_aggr_array_len); total_array_len = __nv; __nv };
            }
            if (((*(fixed_param)).rx_mcs_array_len) > ((((((1536 as i32)) as u32)).wrapping_sub(total_array_len)))) {
                excess_data = ((1 as i32)) != 0;
                break '__kf_loop_1;
            } else {
                { let __old = total_array_len; let __nv = __old.wrapping_add((*(fixed_param)).rx_mcs_array_len); total_array_len = __nv; __nv };
            }
            if ((((total_array_len) as u64)) > ((96 as u64))) {
                excess_data = ((1 as i32)) != 0;
                break '__kf_loop_1;
            } else {
                total_peer_len = (((((((16 as u64)).wrapping_mul(((total_array_len) as u64)))).wrapping_add((640 as u64)))) as u32);
            }
            if ((total_peer_len) > ((((1536 as i32)) as u32))) {
                excess_data = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
            if ((((peer_num) as u64)) > ({ let __a: u64 = (((1536 as i32)) as u64); let __b: u64 = ((((total_peer_len) as u64)).wrapping_add((272u64))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
                excess_data = ((1 as i32)) != 0;
                break '__kf_loop_1;
            } else {
                { let __old = buf_len; let __nv = __old.wrapping_add(((((((peer_num) as u64)).wrapping_mul((((272u64)).wrapping_add(((total_peer_len) as u64)))))) as u32)); buf_len = __nv; __nv };
            }
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    if (((((excess_data) as i32)) != 0) || (((buf_len) > ((((1536 as i32)) as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess wmi buffer: peer %d cca %d tx_mpdu %d tx_succ%d tx_fail %d tx_ppdu %d rx_mpdu %d rx_mcs %d\0".as_ptr()) as *const u8), ((b"wma_get_ll_stats_ext_buf\0".as_ptr()) as *const u8), peer_num, (*(fixed_param)).num_chan_cca_stats, (*(fixed_param)).tx_mpdu_aggr_array_len, (*(fixed_param)).tx_succ_mcs_array_len, (*(fixed_param)).tx_fail_mcs_array_len, (*(fixed_param)).tx_ppdu_delay_array_len, (*(fixed_param)).rx_mpdu_aggr_array_len, (*(fixed_param)).rx_mcs_array_len);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSirLLStatsResults);
    }
    buf = ((__qdf_mem_malloc(((buf_len) as u64), ((b"wma_get_ll_stats_ext_buf\0".as_ptr()) as *const u8), (((1245 as i32)) as u32))) as *mut tSirLLStatsResults);
    if (!(!(buf).is_null())) {
        (*(len)) = (0 as u32);
    } else {
        (*(len)) = buf_len;
    }
    return buf;
}

// source line 1265
unsafe extern "C" fn wma_fill_tx_stats(mut ll_stats: *mut sir_wifi_ll_ext_stats, mut fix_param: *mut wmi_report_stats_event_fixed_param, mut param_buf: *mut WMI_REPORT_STATS_EVENTID_param_tlvs, mut buf: *mut *mut u8, mut buf_length: *mut u32) -> u32 {
    let mut result: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut wmi_peer_tx: *mut wmi_peer_ac_tx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_ac_tx_stats);
    let mut wmi_tx: *mut wmi_tx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tx_stats);
    let mut tx_stats: *mut sir_wifi_tx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_wifi_tx);
    let mut peer_stats: *mut sir_wifi_ll_ext_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_wifi_ll_ext_peer_stats);
    let mut tx_mpdu_aggr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tx_succ_mcs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tx_fail_mcs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tx_delay: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut len: u32 = 0 as u32;
    let mut dst_len: u32 = 0 as u32;
    let mut param_len: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut tx_mpdu_aggr_array_len: u32 = 0 as u32;
    let mut tx_succ_mcs_array_len: u32 = 0 as u32;
    let mut tx_fail_mcs_array_len: u32 = 0 as u32;
    let mut tx_delay_array_len: u32 = 0 as u32;
    result = (*(buf));
    dst_len = (*(buf_length));
    tx_mpdu_aggr_array_len = (*(fix_param)).tx_mpdu_aggr_array_len;
    (*(ll_stats)).tx_mpdu_aggr_array_len = tx_mpdu_aggr_array_len;
    tx_succ_mcs_array_len = (*(fix_param)).tx_succ_mcs_array_len;
    (*(ll_stats)).tx_succ_mcs_array_len = tx_succ_mcs_array_len;
    tx_fail_mcs_array_len = (*(fix_param)).tx_fail_mcs_array_len;
    (*(ll_stats)).tx_fail_mcs_array_len = tx_fail_mcs_array_len;
    tx_delay_array_len = (*(fix_param)).tx_ppdu_delay_array_len;
    (*(ll_stats)).tx_delay_array_len = tx_delay_array_len;
    wmi_peer_tx = (*(param_buf)).peer_ac_tx_stats;
    wmi_tx = (*(param_buf)).tx_stats;
    len = (((((((((((*(fix_param)).num_peer_ac_tx_stats).wrapping_mul((((4 as i32)) as u32)))).wrapping_mul(tx_mpdu_aggr_array_len))) as u64)).wrapping_mul((4u64)))) as u32);
    param_len = (((((((*(param_buf)).num_tx_mpdu_aggr) as u64)).wrapping_mul((4u64)))) as u32);
    if ((((((len) <= (dst_len))) && (((len) <= (param_len))))) && (!((*(param_buf)).tx_mpdu_aggr).is_null())) {
        tx_mpdu_aggr = ((result) as *mut u32);
        qdf_mem_copy(((tx_mpdu_aggr) as *mut core::ffi::c_void), (((*(param_buf)).tx_mpdu_aggr) as *const core::ffi::c_void), len);
        { let __old = result; let __nv = __old.wrapping_offset((len) as isize); result = __nv; __nv };
        { let __old = dst_len; let __nv = __old.wrapping_sub(len); dst_len = __nv; __nv };
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TX_MPDU_AGGR invalid arg, %d, %d, %d\0".as_ptr()) as *const u8), ((b"wma_fill_tx_stats\0".as_ptr()) as *const u8), len, dst_len, param_len);
        return (((16 as i32)) as u32);
    }
    len = (((((((((((*(fix_param)).num_peer_ac_tx_stats).wrapping_mul((((4 as i32)) as u32)))).wrapping_mul(tx_succ_mcs_array_len))) as u64)).wrapping_mul((4u64)))) as u32);
    param_len = (((((((*(param_buf)).num_tx_succ_mcs) as u64)).wrapping_mul((4u64)))) as u32);
    if ((((((len) <= (dst_len))) && (((len) <= (param_len))))) && (!((*(param_buf)).tx_succ_mcs).is_null())) {
        tx_succ_mcs = ((result) as *mut u32);
        qdf_mem_copy(((tx_succ_mcs) as *mut core::ffi::c_void), (((*(param_buf)).tx_succ_mcs) as *const core::ffi::c_void), len);
        { let __old = result; let __nv = __old.wrapping_offset((len) as isize); result = __nv; __nv };
        { let __old = dst_len; let __nv = __old.wrapping_sub(len); dst_len = __nv; __nv };
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TX_SUCC_MCS invalid arg, %d, %d, %d\0".as_ptr()) as *const u8), ((b"wma_fill_tx_stats\0".as_ptr()) as *const u8), len, dst_len, param_len);
        return (((16 as i32)) as u32);
    }
    len = (((((((((((*(fix_param)).num_peer_ac_tx_stats).wrapping_mul((((4 as i32)) as u32)))).wrapping_mul(tx_fail_mcs_array_len))) as u64)).wrapping_mul((4u64)))) as u32);
    param_len = (((((((*(param_buf)).num_tx_fail_mcs) as u64)).wrapping_mul((4u64)))) as u32);
    if ((((((len) <= (dst_len))) && (((len) <= (param_len))))) && (!((*(param_buf)).tx_fail_mcs).is_null())) {
        tx_fail_mcs = ((result) as *mut u32);
        qdf_mem_copy(((tx_fail_mcs) as *mut core::ffi::c_void), (((*(param_buf)).tx_fail_mcs) as *const core::ffi::c_void), len);
        { let __old = result; let __nv = __old.wrapping_offset((len) as isize); result = __nv; __nv };
        { let __old = dst_len; let __nv = __old.wrapping_sub(len); dst_len = __nv; __nv };
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TX_FAIL_MCS invalid arg, %d, %d %d\0".as_ptr()) as *const u8), ((b"wma_fill_tx_stats\0".as_ptr()) as *const u8), len, dst_len, param_len);
        return (((16 as i32)) as u32);
    }
    len = (((((((((((*(fix_param)).num_peer_ac_tx_stats).wrapping_mul((((4 as i32)) as u32)))).wrapping_mul(tx_delay_array_len))) as u64)).wrapping_mul((4u64)))) as u32);
    param_len = (((((((*(param_buf)).num_tx_ppdu_delay) as u64)).wrapping_mul((4u64)))) as u32);
    if ((((((len) <= (dst_len))) && (((len) <= (param_len))))) && (!((*(param_buf)).tx_ppdu_delay).is_null())) {
        tx_delay = ((result) as *mut u32);
        qdf_mem_copy(((tx_delay) as *mut core::ffi::c_void), (((*(param_buf)).tx_ppdu_delay) as *const core::ffi::c_void), len);
        { let __old = result; let __nv = __old.wrapping_offset((len) as isize); result = __nv; __nv };
        { let __old = dst_len; let __nv = __old.wrapping_sub(len); dst_len = __nv; __nv };
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TX_DELAY invalid arg, %d, %d, %d\0".as_ptr()) as *const u8), ((b"wma_fill_tx_stats\0".as_ptr()) as *const u8), len, dst_len, param_len);
        return (((16 as i32)) as u32);
    }
    peer_stats = (*(ll_stats)).peer_stats;
    if (((((!(!(wmi_peer_tx).is_null()))) || ((!(!(wmi_tx).is_null()))))) || ((!(!(peer_stats).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid arg, peer_tx %pK, wmi_tx %pK stats %pK\0".as_ptr()) as *const u8), ((b"wma_fill_tx_stats\0".as_ptr()) as *const u8), wmi_peer_tx, wmi_tx, peer_stats);
        return (((16 as i32)) as u32);
    }
    num_entries = (((*(fix_param)).num_peer_ac_tx_stats).wrapping_mul((((4 as i32)) as u32)));
    if ((num_entries) > ((*(param_buf)).num_tx_stats)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx stats invalid arg, %d\0".as_ptr()) as *const u8), ((b"wma_fill_tx_stats\0".as_ptr()) as *const u8), num_entries);
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(fix_param)).num_peer_ac_tx_stats))) { break '__kf_loop_1; }
            let mut peer_id: u32 = ((*(wmi_peer_tx).wrapping_offset((i) as isize))).peer_id;
            let mut ac: *mut sir_wifi_tx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_wifi_tx);
            let mut wmi_tx_stats: *mut wmi_tx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tx_stats);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((*(ll_stats)).peer_num) as u32)))) { break '__kf_loop_2; }
                    { let __old = peer_stats; let __nv = __old.wrapping_offset((j) as isize); peer_stats = __nv; __nv };
                    if (((((*(peer_stats)).peer_id) == (((((1 as i32)).wrapping_neg()) as u32)))) || ((((*(peer_stats)).peer_id) == (peer_id)))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((j) < ((((*(ll_stats)).peer_num) as u32))) {
                (*(peer_stats)).peer_id = ((*(wmi_peer_tx).wrapping_offset((i) as isize))).peer_id;
                (*(peer_stats)).vdev_id = ((*(wmi_peer_tx).wrapping_offset((i) as isize))).vdev_id;
                tx_stats = ((result) as *mut sir_wifi_tx);
                {
                    k = (0 as u32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                        if !(((k) < ((((4 as i32)) as u32)))) { break '__kf_loop_3; }
                        wmi_tx_stats = ((((wmi_tx).wrapping_offset((((((i).wrapping_mul((((4 as i32)) as u32)))).wrapping_add(k))) as isize))) as *mut wmi_tx_stats);
                        ac = ((((tx_stats).wrapping_offset((k) as isize))) as *mut sir_wifi_tx);
                        {
                            (*(ac)).msdus = (*(wmi_tx_stats)).tx_msdu_cnt;
                            (*(ac)).mpdus = (*(wmi_tx_stats)).tx_mpdu_cnt;
                            (*(ac)).ppdus = (*(wmi_tx_stats)).tx_ppdu_cnt;
                            (*(ac)).bytes = (*(wmi_tx_stats)).tx_bytes;
                            (*(ac)).drops = (*(wmi_tx_stats)).tx_msdu_drop_cnt;
                            (*(ac)).drop_bytes = (*(wmi_tx_stats)).tx_drop_bytes;
                            (*(ac)).retries = (*(wmi_tx_stats)).tx_mpdu_retry_cnt;
                            (*(ac)).failed = (*(wmi_tx_stats)).tx_mpdu_fail_cnt;
                        }
                        (*(ac)).mpdu_aggr_size = tx_mpdu_aggr;
                        (*(ac)).aggr_len = ((((((tx_mpdu_aggr_array_len) as u64)).wrapping_mul((4u64)))) as u32);
                        (*(ac)).success_mcs_len = ((((((tx_succ_mcs_array_len) as u64)).wrapping_mul((4u64)))) as u32);
                        (*(ac)).success_mcs = tx_succ_mcs;
                        (*(ac)).fail_mcs = tx_fail_mcs;
                        (*(ac)).fail_mcs_len = ((((((tx_fail_mcs_array_len) as u64)).wrapping_mul((4u64)))) as u32);
                        (*(ac)).delay = tx_delay;
                        (*(ac)).delay_len = ((((((tx_delay_array_len) as u64)).wrapping_mul((4u64)))) as u32);
                        ((*((((&raw mut (*(peer_stats)).ac_stats)) as *mut sir_wifi_ll_ext_wmm_ac_stats)).wrapping_offset((k) as isize))).tx_stats = ac;
                        ((*((((&raw mut (*(peer_stats)).ac_stats)) as *mut sir_wifi_ll_ext_wmm_ac_stats)).wrapping_offset((k) as isize))).r#type = k;
                        { let __old = tx_mpdu_aggr; let __nv = __old.wrapping_offset((tx_mpdu_aggr_array_len) as isize); tx_mpdu_aggr = __nv; __nv };
                        { let __old = tx_succ_mcs; let __nv = __old.wrapping_offset((tx_succ_mcs_array_len) as isize); tx_succ_mcs = __nv; __nv };
                        { let __old = tx_fail_mcs; let __nv = __old.wrapping_offset((tx_fail_mcs_array_len) as isize); tx_fail_mcs = __nv; __nv };
                        { let __old = tx_delay; let __nv = __old.wrapping_offset((tx_delay_array_len) as isize); tx_delay = __nv; __nv };
                    }
                }
                { let __old = result; let __nv = __old.wrapping_offset(((384 as u64)) as isize); result = __nv; __nv };
            } else {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: One peer TX info is dropped\0".as_ptr()) as *const u8), ((b"wma_fill_tx_stats\0".as_ptr()) as *const u8));
                { let __old = tx_mpdu_aggr; let __nv = __old.wrapping_offset((((tx_mpdu_aggr_array_len).wrapping_mul((((4 as i32)) as u32)))) as isize); tx_mpdu_aggr = __nv; __nv };
                { let __old = tx_succ_mcs; let __nv = __old.wrapping_offset((((tx_succ_mcs_array_len).wrapping_mul((((4 as i32)) as u32)))) as isize); tx_succ_mcs = __nv; __nv };
                { let __old = tx_fail_mcs; let __nv = __old.wrapping_offset((((tx_fail_mcs_array_len).wrapping_mul((((4 as i32)) as u32)))) as isize); tx_fail_mcs = __nv; __nv };
                { let __old = tx_delay; let __nv = __old.wrapping_offset((((tx_delay_array_len).wrapping_mul((((4 as i32)) as u32)))) as isize); tx_delay = __nv; __nv };
            }
        }
    }
    (*(buf)) = result;
    (*(buf_length)) = dst_len;
    return (0 as u32);
}

// source line 1435
unsafe extern "C" fn wma_fill_rx_stats(mut ll_stats: *mut sir_wifi_ll_ext_stats, mut fix_param: *mut wmi_report_stats_event_fixed_param, mut param_buf: *mut WMI_REPORT_STATS_EVENTID_param_tlvs, mut buf: *mut *mut u8, mut buf_length: *mut u32) -> u32 {
    let mut result: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut rx_mpdu_aggr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rx_mcs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut wmi_rx: *mut wmi_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_rx_stats);
    let mut wmi_peer_rx: *mut wmi_peer_ac_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_ac_rx_stats);
    let mut rx_stats: *mut sir_wifi_rx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_wifi_rx);
    let mut peer_stats: *mut sir_wifi_ll_ext_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_wifi_ll_ext_peer_stats);
    let mut len: u32 = 0 as u32;
    let mut dst_len: u32 = 0 as u32;
    let mut param_len: u32 = 0 as u32;
    let mut rx_mpdu_aggr_array_len: u32 = 0 as u32;
    let mut rx_mcs_array_len: u32 = 0 as u32;
    rx_mpdu_aggr_array_len = (*(fix_param)).rx_mpdu_aggr_array_len;
    (*(ll_stats)).rx_mpdu_aggr_array_len = rx_mpdu_aggr_array_len;
    rx_mcs_array_len = (*(fix_param)).rx_mcs_array_len;
    (*(ll_stats)).rx_mcs_array_len = rx_mcs_array_len;
    wmi_peer_rx = (*(param_buf)).peer_ac_rx_stats;
    wmi_rx = (*(param_buf)).rx_stats;
    result = (*(buf));
    dst_len = (*(buf_length));
    len = (((((4u64)).wrapping_mul((((((((*(fix_param)).num_peer_ac_rx_stats).wrapping_mul((((4 as i32)) as u32)))).wrapping_mul(rx_mpdu_aggr_array_len))) as u64)))) as u32);
    param_len = (((((((*(param_buf)).num_rx_mpdu_aggr) as u64)).wrapping_mul((4u64)))) as u32);
    if ((((((len) <= (dst_len))) && (((len) <= (param_len))))) && (!((*(param_buf)).rx_mpdu_aggr).is_null())) {
        rx_mpdu_aggr = ((result) as *mut u32);
        qdf_mem_copy(((rx_mpdu_aggr) as *mut core::ffi::c_void), (((*(param_buf)).rx_mpdu_aggr) as *const core::ffi::c_void), len);
        { let __old = result; let __nv = __old.wrapping_offset((len) as isize); result = __nv; __nv };
        { let __old = dst_len; let __nv = __old.wrapping_sub(len); dst_len = __nv; __nv };
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX_MPDU_AGGR invalid arg %d, %d, %d\0".as_ptr()) as *const u8), ((b"wma_fill_rx_stats\0".as_ptr()) as *const u8), len, dst_len, param_len);
        return (((16 as i32)) as u32);
    }
    len = (((((4u64)).wrapping_mul((((((((*(fix_param)).num_peer_ac_rx_stats).wrapping_mul((((4 as i32)) as u32)))).wrapping_mul(rx_mcs_array_len))) as u64)))) as u32);
    param_len = (((((((*(param_buf)).num_rx_mcs) as u64)).wrapping_mul((4u64)))) as u32);
    if ((((((len) <= (dst_len))) && (((len) <= (param_len))))) && (!((*(param_buf)).rx_mcs).is_null())) {
        rx_mcs = ((result) as *mut u32);
        qdf_mem_copy(((rx_mcs) as *mut core::ffi::c_void), (((*(param_buf)).rx_mcs) as *const core::ffi::c_void), len);
        { let __old = result; let __nv = __old.wrapping_offset((len) as isize); result = __nv; __nv };
        { let __old = dst_len; let __nv = __old.wrapping_sub(len); dst_len = __nv; __nv };
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RX_MCS invalid arg %d, %d, %d\0".as_ptr()) as *const u8), ((b"wma_fill_rx_stats\0".as_ptr()) as *const u8), len, dst_len, param_len);
        return (((16 as i32)) as u32);
    }
    peer_stats = (*(ll_stats)).peer_stats;
    if (((((!(!(wmi_peer_rx).is_null()))) || ((!(!(wmi_rx).is_null()))))) || ((!(!(peer_stats).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid arg, peer_rx %pK, wmi_rx %pK stats %pK\0".as_ptr()) as *const u8), ((b"wma_fill_rx_stats\0".as_ptr()) as *const u8), wmi_peer_rx, wmi_rx, peer_stats);
        return (((16 as i32)) as u32);
    }
    if (((*(param_buf)).num_rx_stats) < ((((*(fix_param)).num_peer_ac_rx_stats).wrapping_mul((((4 as i32)) as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Insufficient rx_stats buffer: available %d, required %d\0".as_ptr()) as *const u8), ((b"wma_fill_rx_stats\0".as_ptr()) as *const u8), (*(param_buf)).num_rx_stats, (((*(fix_param)).num_peer_ac_rx_stats).wrapping_mul((((4 as i32)) as u32))));
        return (((16 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(fix_param)).num_peer_ac_rx_stats))) { break '__kf_loop_1; }
            let mut peer_id: u32 = ((*(wmi_peer_rx).wrapping_offset((i) as isize))).peer_id;
            let mut ac: *mut sir_wifi_rx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_wifi_rx);
            let mut wmi_rx_stats: *mut wmi_rx_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_rx_stats);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((*(ll_stats)).peer_num) as u32)))) { break '__kf_loop_2; }
                    { let __old = peer_stats; let __nv = __old.wrapping_offset((j) as isize); peer_stats = __nv; __nv };
                    if (((((*(peer_stats)).peer_id) == (((((1 as i32)).wrapping_neg()) as u32)))) || ((((*(peer_stats)).peer_id) == (peer_id)))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((j) < ((((*(ll_stats)).peer_num) as u32))) {
                (*(peer_stats)).peer_id = ((*(wmi_peer_rx).wrapping_offset((i) as isize))).peer_id;
                (*(peer_stats)).vdev_id = ((*(wmi_peer_rx).wrapping_offset((i) as isize))).vdev_id;
                (*(peer_stats)).sta_ps_inds = ((*(wmi_peer_rx).wrapping_offset((i) as isize))).sta_ps_inds;
                (*(peer_stats)).sta_ps_durs = ((*(wmi_peer_rx).wrapping_offset((i) as isize))).sta_ps_durs;
                (*(peer_stats)).rx_probe_reqs = ((*(wmi_peer_rx).wrapping_offset((i) as isize))).rx_probe_reqs;
                (*(peer_stats)).rx_oth_mgmts = ((*(wmi_peer_rx).wrapping_offset((i) as isize))).rx_oth_mgmts;
                rx_stats = ((result) as *mut sir_wifi_rx);
                {
                    k = (0 as u32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                        if !(((k) < ((((4 as i32)) as u32)))) { break '__kf_loop_3; }
                        wmi_rx_stats = ((((wmi_rx).wrapping_offset((((((i).wrapping_mul((((4 as i32)) as u32)))).wrapping_add(k))) as isize))) as *mut wmi_rx_stats);
                        ac = ((((rx_stats).wrapping_offset((k) as isize))) as *mut sir_wifi_rx);
                        {
                            (*(ac)).mpdus = (*(wmi_rx_stats)).mac_rx_mpdu_cnt;
                            (*(ac)).bytes = (*(wmi_rx_stats)).mac_rx_bytes;
                            (*(ac)).ppdus = (*(wmi_rx_stats)).phy_rx_ppdu_cnt;
                            (*(ac)).ppdu_bytes = (*(wmi_rx_stats)).phy_rx_bytes;
                            (*(ac)).mpdu_retry = (*(wmi_rx_stats)).rx_mpdu_retry_cnt;
                            (*(ac)).mpdu_dup = (*(wmi_rx_stats)).rx_mpdu_dup_cnt;
                            (*(ac)).mpdu_discard = (*(wmi_rx_stats)).rx_mpdu_discard_cnt;
                        }
                        (*(ac)).mpdu_aggr = rx_mpdu_aggr;
                        (*(ac)).aggr_len = ((((((rx_mpdu_aggr_array_len) as u64)).wrapping_mul((4u64)))) as u32);
                        (*(ac)).mcs = rx_mcs;
                        (*(ac)).mcs_len = ((((((rx_mcs_array_len) as u64)).wrapping_mul((4u64)))) as u32);
                        ((*((((&raw mut (*(peer_stats)).ac_stats)) as *mut sir_wifi_ll_ext_wmm_ac_stats)).wrapping_offset((k) as isize))).rx_stats = ac;
                        ((*((((&raw mut (*(peer_stats)).ac_stats)) as *mut sir_wifi_ll_ext_wmm_ac_stats)).wrapping_offset((k) as isize))).r#type = k;
                        { let __old = rx_mpdu_aggr; let __nv = __old.wrapping_offset((rx_mpdu_aggr_array_len) as isize); rx_mpdu_aggr = __nv; __nv };
                        { let __old = rx_mcs; let __nv = __old.wrapping_offset((rx_mcs_array_len) as isize); rx_mcs = __nv; __nv };
                    }
                }
                { let __old = result; let __nv = __old.wrapping_offset(((256 as u64)) as isize); result = __nv; __nv };
            } else {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: One peer RX info is dropped\0".as_ptr()) as *const u8), ((b"wma_fill_rx_stats\0".as_ptr()) as *const u8));
                { let __old = rx_mpdu_aggr; let __nv = __old.wrapping_offset((((rx_mpdu_aggr_array_len).wrapping_mul((((4 as i32)) as u32)))) as isize); rx_mpdu_aggr = __nv; __nv };
                { let __old = rx_mcs; let __nv = __old.wrapping_offset((((rx_mcs_array_len).wrapping_mul((((4 as i32)) as u32)))) as isize); rx_mcs = __nv; __nv };
            }
        }
    }
    (*(buf)) = result;
    (*(buf_length)) = dst_len;
    return (0 as u32);
}

// source line 1566
unsafe extern "C" fn wma_ll_stats_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_REPORT_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_REPORT_STATS_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_report_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_report_stats_event_fixed_param);
    let mut link_stats_results: *mut tSirLLStatsResults = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSirLLStatsResults);
    let mut wmi_cca_stats: *mut wmi_chan_cca_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_chan_cca_stats);
    let mut wmi_peer_signal: *mut wmi_peer_signal_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_signal_stats);
    let mut ll_stats: *mut sir_wifi_ll_ext_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_wifi_ll_ext_stats);
    let mut peer_stats: *mut sir_wifi_ll_ext_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_wifi_ll_ext_peer_stats);
    let mut cca_stats: *mut sir_wifi_chan_cca_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_wifi_chan_cca_stats);
    let mut peer_signal: *mut sir_wifi_peer_signal_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_wifi_peer_signal_stats);
    let mut result: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u32 = 0 as u32;
    let mut peer_num: u32 = 0 as u32;
    let mut result_size: u32 = 0 as u32;
    let mut dst_len: u32 = 0 as u32;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut qdf_status: u32 = 0 as u32;
    mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_ll_stats_evt_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr. Exiting\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(mac)).sme).link_layer_stats_ext_cb).is_some())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"HDD callback is null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Posting MAC counters event to HDD\0".as_ptr()) as *const u8));
    param_buf = ((event) as *mut WMI_REPORT_STATS_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"param_buf is null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    fixed_param = (*(param_buf)).fixed_param;
    if (!(!(fixed_param).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"fixed_param is null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wmi_cca_stats = (*(param_buf)).chan_cca_stats;
    wmi_peer_signal = (*(param_buf)).peer_signal_stats;
    if (((((((*(fixed_param)).num_peer_signal_stats) > ((*(param_buf)).num_peer_signal_stats))) || ((((*(fixed_param)).num_peer_ac_tx_stats) > ((*(param_buf)).num_peer_ac_tx_stats))))) || ((((*(fixed_param)).num_peer_ac_rx_stats) > ((*(param_buf)).num_peer_ac_rx_stats)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess num_peer_signal_stats:%d, num_peer_ac_tx_stats:%d, num_peer_ac_rx_stats:%d\0".as_ptr()) as *const u8), ((b"wma_ll_stats_evt_handler\0".as_ptr()) as *const u8), (*(fixed_param)).num_peer_signal_stats, (*(fixed_param)).num_peer_ac_tx_stats, (*(fixed_param)).num_peer_ac_rx_stats);
        return ((22 as i32)).wrapping_neg();
    }
    peer_num = (if (((*(fixed_param)).num_peer_signal_stats) > ((*(fixed_param)).num_peer_ac_tx_stats)) { (*(fixed_param)).num_peer_signal_stats } else { (*(fixed_param)).num_peer_ac_tx_stats });
    peer_num = (if ((peer_num) > ((*(fixed_param)).num_peer_ac_rx_stats)) { peer_num } else { (*(fixed_param)).num_peer_ac_rx_stats });
    if ((peer_num) == ((0 as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    link_stats_results = wma_get_ll_stats_ext_buf((((&raw mut (result_size))) as *mut u32), peer_num, fixed_param);
    if (!(!(link_stats_results).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to allocate stats buffer\0".as_ptr()) as *const u8), ((b"wma_ll_stats_evt_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(link_stats_results)).paramId = (((1024 as i32)) as u32);
    (*(link_stats_results)).num_peers = peer_num;
    (*(link_stats_results)).peer_event_number = (((1 as i32)) as u32);
    (*(link_stats_results)).moreResultToFollow = (0 as u32);
    ll_stats = (((((&raw mut (*(link_stats_results)).results)) as *mut u8)) as *mut sir_wifi_ll_ext_stats);
    (*(ll_stats)).trigger_cond_id = (*(fixed_param)).trigger_cond_id;
    (*(ll_stats)).cca_chgd_bitmap = (*(fixed_param)).cca_chgd_bitmap;
    (*(ll_stats)).sig_chgd_bitmap = (*(fixed_param)).sig_chgd_bitmap;
    (*(ll_stats)).tx_chgd_bitmap = (*(fixed_param)).tx_chgd_bitmap;
    (*(ll_stats)).rx_chgd_bitmap = (*(fixed_param)).rx_chgd_bitmap;
    (*(ll_stats)).channel_num = (((*(fixed_param)).num_chan_cca_stats) as u8);
    (*(ll_stats)).peer_num = ((peer_num) as u8);
    result = (((&raw mut (*(ll_stats)).stats)) as *mut u8);
    if (!(!(result).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: result is null\0".as_ptr()) as *const u8), ((b"wma_ll_stats_evt_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((link_stats_results) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    peer_stats = ((result) as *mut sir_wifi_ll_ext_peer_stats);
    (*(ll_stats)).peer_stats = peer_stats;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < (peer_num))) && (!(peer_stats).is_null()))) { break '__kf_loop_1; }
            ((*(peer_stats).wrapping_offset((i) as isize))).peer_id = ((((1 as i32)).wrapping_neg()) as u32);
            ((*(peer_stats).wrapping_offset((i) as isize))).vdev_id = ((((1 as i32)).wrapping_neg()) as u32);
        }
    }
    { let __old = result_size; let __nv = __old.wrapping_sub((((64u64)) as u32)); result_size = __nv; __nv };
    dst_len = (((140u64)) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) < ((*(fixed_param)).num_peer_signal_stats))) && (!(peer_stats).is_null()))) && (!(wmi_peer_signal).is_null()))) { break '__kf_loop_2; }
            ((*(peer_stats).wrapping_offset((i) as isize))).peer_id = (*(wmi_peer_signal)).peer_id;
            ((*(peer_stats).wrapping_offset((i) as isize))).vdev_id = (*(wmi_peer_signal)).vdev_id;
            peer_signal = (((&raw mut ((*(peer_stats).wrapping_offset((i) as isize))).peer_signal_stats)) as *mut sir_wifi_peer_signal_stats);
            __qdf_trace_noop((((54 as i32)) as u32), ((b"%d antennas for peer %d\0".as_ptr()) as *const u8), (*(wmi_peer_signal)).num_chains_valid, (*(wmi_peer_signal)).peer_id);
            if ((((dst_len) <= (result_size))) && (!(peer_signal).is_null())) {
                (*(peer_signal)).vdev_id = (*(wmi_peer_signal)).vdev_id;
                (*(peer_signal)).peer_id = (*(wmi_peer_signal)).peer_id;
                (*(peer_signal)).num_chain = (*(wmi_peer_signal)).num_chains_valid;
                qdf_mem_copy((((((&raw mut (*(peer_signal)).per_ant_snr)) as *mut i32)) as *mut core::ffi::c_void), (((((&raw mut (*(wmi_peer_signal)).per_chain_snr)) as *mut i32)) as *const core::ffi::c_void), (((32u64)) as u32));
                qdf_mem_copy((((((&raw mut (*(peer_signal)).nf)) as *mut i32)) as *mut core::ffi::c_void), (((((&raw mut (*(wmi_peer_signal)).per_chain_nf)) as *mut i32)) as *const core::ffi::c_void), (((32u64)) as u32));
                qdf_mem_copy((((((&raw mut (*(peer_signal)).per_ant_rx_mpdus)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(wmi_peer_signal)).per_antenna_rx_mpdus)) as *mut u32)) as *const core::ffi::c_void), (((32u64)) as u32));
                qdf_mem_copy((((((&raw mut (*(peer_signal)).per_ant_tx_mpdus)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(wmi_peer_signal)).per_antenna_tx_mpdus)) as *mut u32)) as *const core::ffi::c_void), (((32u64)) as u32));
                { let __old = result_size; let __nv = __old.wrapping_sub(dst_len); result_size = __nv; __nv };
            } else {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length of PEER signal\0".as_ptr()) as *const u8), ((b"wma_ll_stats_evt_handler\0".as_ptr()) as *const u8));
            }
            { let __old = wmi_peer_signal; let __nv = (__old).wrapping_offset(1); wmi_peer_signal = __nv; __old };
        }
    }
    { let __old = result; let __nv = __old.wrapping_offset((((((peer_num) as u64)).wrapping_mul((272u64)))) as isize); result = __nv; __nv };
    cca_stats = ((result) as *mut sir_wifi_chan_cca_stats);
    (*(ll_stats)).cca = cca_stats;
    dst_len = (((36u64)) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) < ((((*(ll_stats)).channel_num) as u32)))) && (!(cca_stats).is_null()))) && (!(wmi_cca_stats).is_null()))) { break '__kf_loop_3; }
            if ((dst_len) <= (result_size)) {
                (*(cca_stats)).vdev_id = (*(wmi_cca_stats)).vdev_id;
                (*(cca_stats)).idle_time = (*(wmi_cca_stats)).idle_time;
                (*(cca_stats)).tx_time = (*(wmi_cca_stats)).tx_time;
                (*(cca_stats)).rx_in_bss_time = (*(wmi_cca_stats)).rx_in_bss_time;
                (*(cca_stats)).rx_out_bss_time = (*(wmi_cca_stats)).rx_out_bss_time;
                (*(cca_stats)).rx_busy_time = (*(wmi_cca_stats)).rx_busy_time;
                (*(cca_stats)).rx_in_bad_cond_time = (*(wmi_cca_stats)).rx_in_bad_cond_time;
                (*(cca_stats)).tx_in_bad_cond_time = (*(wmi_cca_stats)).tx_in_bad_cond_time;
                (*(cca_stats)).wlan_not_avail_time = (*(wmi_cca_stats)).wlan_not_avail_time;
                { let __old = result_size; let __nv = __old.wrapping_sub(dst_len); result_size = __nv; __nv };
            } else {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length of CCA\0".as_ptr()) as *const u8), ((b"wma_ll_stats_evt_handler\0".as_ptr()) as *const u8));
            }
            { let __old = cca_stats; let __nv = (__old).wrapping_offset(1); cca_stats = __nv; __old };
        }
    }
    { let __old = result; let __nv = __old.wrapping_offset((((((i) as u64)).wrapping_mul((36u64)))) as isize); result = __nv; __nv };
    qdf_status = wma_fill_tx_stats(ll_stats, fixed_param, param_buf, (((&raw mut (result))) as *mut *mut u8), (((&raw mut (result_size))) as *mut u32));
    if (((0 as u32)) == (qdf_status)) {
        qdf_status = wma_fill_rx_stats(ll_stats, fixed_param, param_buf, (((&raw mut (result))) as *mut *mut u8), (((&raw mut (result_size))) as *mut u32));
    }
    if (((0 as u32)) == (qdf_status)) {
        (sme_msg).r#type = (((5257 as i32)) as u16);
        (sme_msg).bodyptr = ((link_stats_results) as *mut core::ffi::c_void);
        (sme_msg).bodyval = (0 as u32);
        qdf_status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (1748 as i32), ((b"wma_ll_stats_evt_handler\0".as_ptr()) as *const u8));
    }
    if (!((((0 as u32)) == (qdf_status)))) {
        __qdf_mem_free(((link_stats_results) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1760
unsafe extern "C" fn wma_get_mlo_per_link_stats_cap(mut wmi_handle: *mut wmi_unified) -> bool {
    return wmi_service_enabled(wmi_handle, (((297 as i32)) as u32));
}

// source line 1780
unsafe extern "C" fn wma_get_dp_peer_stats(mut wmi_handle: *mut wmi_unified, mut dp_stats: *mut cdp_peer_stats, mut peer_mac: *mut u8) -> u32 {
    let mut dp_soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_get_dp_peer_stats\0".as_ptr()) as *const u8));
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = cdp_peer_get_vdevid(((dp_soc) as *mut cdp_soc_t), peer_mac, (((&raw mut (vdev_id))) as *mut u8));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to find peer [%pM]\0".as_ptr()) as *const u8), ((b"wma_get_dp_peer_stats\0".as_ptr()) as *const u8), peer_mac);
        return status;
    }
    if (!(wma_get_mlo_per_link_stats_cap(wmi_handle))) {
        return cdp_host_get_peer_stats(((dp_soc) as *mut cdp_soc_t), vdev_id, peer_mac, dp_stats);
    }
    return ucfg_dp_get_per_link_peer_stats(((dp_soc) as *mut cdp_soc_t), vdev_id, peer_mac, dp_stats, (((3 as i32)) as u32), (((1 as i32)) as u8));
}

// source line 1812
unsafe extern "C" fn wma_unified_link_peer_stats_event_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_tlvs: *mut WMI_PEER_LINK_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_LINK_STATS_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_peer_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_stats_event_fixed_param);
    let mut peer_stats: *mut wmi_peer_link_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_link_stats);
    let mut temp_peer_stats: *mut wmi_peer_link_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_link_stats);
    let mut rate_stats: *mut wmi_rate_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_rate_stats);
    let mut link_stats_results: *mut tSirLLStatsResults = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSirLLStatsResults);
    let mut results: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut t_peer_stats: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut t_rate_stats: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut count: u32 = 0 as u32;
    let mut rate_cnt: u32 = 0 as u32;
    let mut total_num_rates: u32 = (0 as u32);
    let mut next_res_offset: u32 = 0 as u32;
    let mut next_peer_offset: u32 = 0 as u32;
    let mut next_rate_offset: u32 = 0 as u32;
    let mut peer_info_size: u64 = 0 as u64;
    let mut peer_stats_size: u64 = 0 as u64;
    let mut rate_stats_size: u64 = 0 as u64;
    let mut link_stats_results_size: u64 = 0 as u64;
    let mut excess_data: bool = ((0 as i32)) != 0;
    let mut buf_len: u32 = (0 as u32);
    let mut dp_stats: *mut cdp_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
    let mut status: u32 = 0 as u32;
    let mut mcs_index: u8 = 0 as u8;
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_unified_link_peer_stats_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr. Exiting\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(mac)).sme).link_layer_stats_cb).is_some())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"HDD callback is null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_tlvs = ((cmd_param_info) as *mut WMI_PEER_LINK_STATS_EVENTID_param_tlvs);
    if (!(!(param_tlvs).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats event\0".as_ptr()) as *const u8), ((b"wma_unified_link_peer_stats_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    fixed_param = (*(param_tlvs)).fixed_param;
    peer_stats = (*(param_tlvs)).peer_stats;
    rate_stats = (*(param_tlvs)).peer_rate_stats;
    if (((((!(!(fixed_param).is_null()))) || ((!(!(peer_stats).is_null()))))) || (((((*(peer_stats)).num_rates) != 0) && ((!(!(rate_stats).is_null())))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param_tlvs for Peer Stats\0".as_ptr()) as *const u8), ((b"wma_unified_link_peer_stats_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if (((((((*(fixed_param)).num_peers) as u64)) > ((64 as u64)))) || ((((*(fixed_param)).num_peers) > ((*(param_tlvs)).num_peer_stats)))) {
                excess_data = ((1 as i32)) != 0;
                break '__kf_loop_1;
            } else {
                buf_len = (((((((*(fixed_param)).num_peers) as u64)).wrapping_mul((24u64)))) as u32);
            }
            temp_peer_stats = peer_stats;
            {
                count = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                    if !(((count) < ((*(fixed_param)).num_peers))) { break '__kf_loop_2; }
                    if (((((*(temp_peer_stats)).num_rates) as u64)) > ((42 as u64))) {
                        excess_data = ((1 as i32)) != 0;
                        break '__kf_loop_2;
                    } else {
                        { let __old = total_num_rates; let __nv = __old.wrapping_add((*(temp_peer_stats)).num_rates); total_num_rates = __nv; __nv };
                        if ((((((total_num_rates) as u64)) > ((42 as u64)))) || (((total_num_rates) > ((*(param_tlvs)).num_peer_rate_stats)))) {
                            excess_data = ((1 as i32)) != 0;
                            break '__kf_loop_2;
                        }
                        { let __old = buf_len; let __nv = __old.wrapping_add((((((((*(temp_peer_stats)).num_rates) as u64)).wrapping_mul((36u64)))) as u32)); buf_len = __nv; __nv };
                    }
                    { let __old = temp_peer_stats; let __nv = (__old).wrapping_offset(1); temp_peer_stats = __nv; __old };
                }
            }
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    if (((((excess_data) as i32)) != 0) || (((((buf_len) as u64)) > ((1512 as u64))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess wmi buffer: rates:%d, peers:%d\0".as_ptr()) as *const u8), ((b"wma_unified_link_peer_stats_event_handler\0".as_ptr()) as *const u8), (*(peer_stats)).num_rates, (*(fixed_param)).num_peers);
        return ((22 as i32)).wrapping_neg();
    }
    peer_stats_size = (4u64);
    peer_info_size = (20u64);
    rate_stats_size = (32u64);
    link_stats_results_size = (((((((28u64)).wrapping_add(peer_stats_size))).wrapping_add((((((*(fixed_param)).num_peers) as u64)).wrapping_mul(peer_info_size))))).wrapping_add(((((total_num_rates) as u64)).wrapping_mul(rate_stats_size))));
    link_stats_results = ((__qdf_mem_malloc(link_stats_results_size, ((b"wma_unified_link_peer_stats_event_handler\0".as_ptr()) as *const u8), (((1915 as i32)) as u32))) as *mut tSirLLStatsResults);
    if (!(!(link_stats_results).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    qdf_mem_zero(((link_stats_results) as *mut core::ffi::c_void), ((link_stats_results_size) as u32));
    (*(link_stats_results)).paramId = (((4 as i32)) as u32);
    (*(link_stats_results)).rspId = (*(fixed_param)).request_id;
    (*(link_stats_results)).ifaceId = ((((*(fixed_param)).vdev_id_info).vdev_id) as u8);
    (*(link_stats_results)).num_peers = (*(fixed_param)).num_peers;
    (*(link_stats_results)).peer_event_number = (*(fixed_param)).peer_event_number;
    (*(link_stats_results)).moreResultToFollow = (*(fixed_param)).more_data;
    qdf_mem_copy((((((&raw mut (*(link_stats_results)).results)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(fixed_param)).num_peers)) as *mut u32)) as *const core::ffi::c_void), ((peer_stats_size) as u32));
    dp_stats = ((__qdf_mem_malloc((4032u64), ((b"wma_unified_link_peer_stats_event_handler\0".as_ptr()) as *const u8), (((1930 as i32)) as u32))) as *mut cdp_peer_stats);
    if (!(!(dp_stats).is_null())) {
        __qdf_mem_free(((link_stats_results) as *mut core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    results = (((&raw mut (*(link_stats_results)).results)) as *mut u8);
    t_peer_stats = ((peer_stats) as *mut u8);
    t_rate_stats = ((rate_stats) as *mut u8);
    next_res_offset = ((peer_stats_size) as u32);
    next_peer_offset = (((4 as u64)) as u32);
    next_rate_offset = (((4 as u64)) as u32);
    {
        rate_cnt = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = rate_cnt; let __nv = (__old).wrapping_add(1); rate_cnt = __nv; __old }; }
            if !(((rate_cnt) < ((*(fixed_param)).num_peers))) { break '__kf_loop_3; }
            qdf_mem_copy((((results).wrapping_offset((next_res_offset) as isize)) as *mut core::ffi::c_void), (((t_peer_stats).wrapping_offset((next_peer_offset) as isize)) as *const core::ffi::c_void), ((peer_info_size) as u32));
            { let __old = next_res_offset; let __nv = __old.wrapping_add(((peer_info_size) as u32)); next_res_offset = __nv; __nv };
            peer_mac = (((((&raw mut (*(peer_stats)).peer_mac_address)) as *mut _wmi_mac_addr)) as *mut u8);
            status = wma_get_dp_peer_stats((((*(wma_handle)).wmi_handle) as *mut wmi_unified), dp_stats, peer_mac);
            {
                count = (0 as u32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                    if !(((count) < ((*(peer_stats)).num_rates))) { break '__kf_loop_4; }
                    mcs_index = (((((((*(rate_stats)).rate) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                    if (((0 as u32)) == (status)) {
                        if ((((mcs_index) as i32)) < ((17 as i32))) {
                            (*(rate_stats)).rx_mpdu = (*((((&raw mut ((*(dp_stats)).rx).rx_mpdu_cnt)) as *mut u32)).wrapping_offset((mcs_index) as isize));
                        } else {
                            (*(rate_stats)).rx_mpdu = (0 as u32);
                        }
                    }
                    { let __old = rate_stats; let __nv = (__old).wrapping_offset(1); rate_stats = __nv; __old };
                    qdf_mem_copy((((results).wrapping_offset((next_res_offset) as isize)) as *mut core::ffi::c_void), (((t_rate_stats).wrapping_offset((next_rate_offset) as isize)) as *const core::ffi::c_void), ((rate_stats_size) as u32));
                    { let __old = next_res_offset; let __nv = __old.wrapping_add(((rate_stats_size) as u32)); next_res_offset = __nv; __nv };
                    { let __old = next_rate_offset; let __nv = __old.wrapping_add((((36u64)) as u32)); next_rate_offset = __nv; __nv };
                }
            }
            { let __old = next_peer_offset; let __nv = __old.wrapping_add((((24u64)) as u32)); next_peer_offset = __nv; __nv };
            { let __old = peer_stats; let __nv = (__old).wrapping_offset(1); peer_stats = __nv; __old };
        }
    }
    __qdf_mem_free(((dp_stats) as *mut core::ffi::c_void));
    ((((*(mac)).sme).link_layer_stats_cb).unwrap_unchecked())((*(mac)).hdd_handle, (4338 as i32), link_stats_results, ((*(mac)).sme).ll_stats_context);
    __qdf_mem_free(((link_stats_results) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 1993
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_unified_link_stats_results_mem_free(mut link_stats_results: *mut tSirLLStatsResults) {
    let mut rs_results: *mut wifi_radio_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_radio_stats);
    let mut i: u32 = (0 as u32);
    if (!(!(link_stats_results).is_null())) {
        return;
    }
    rs_results = (((((((((&raw mut (*(link_stats_results)).results)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut wifi_radio_stats);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (tSirLLStatsResults::__fld_get_num_radio(((link_stats_results) as *const tSirLLStatsResults))))) { break '__kf_loop_1; }
            if !((*(rs_results)).tx_time_per_power_level).is_null() {
                __qdf_mem_free((((*(rs_results)).tx_time_per_power_level) as *mut core::ffi::c_void));
                (*(rs_results)).tx_time_per_power_level = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            }
            if !((*(rs_results)).channels).is_null() {
                __qdf_mem_free((((*(rs_results)).channels) as *mut core::ffi::c_void));
                (*(rs_results)).channels = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_channel_stats);
            }
            { let __old = rs_results; let __nv = (__old).wrapping_offset(1); rs_results = __nv; __old };
        }
    }
}

// source line 2019
unsafe extern "C" fn __wma_unified_radio_tx_mem_free(mut wma_handle: *mut t_wma_handle) -> i32 {
    wma_unified_link_stats_results_mem_free((*(wma_handle)).link_stats_results);
    __qdf_mem_free((((*(wma_handle)).link_stats_results) as *mut core::ffi::c_void));
    (*(wma_handle)).link_stats_results = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSirLLStatsResults);
    return (0 as i32);
}

// source line 2035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_unified_radio_tx_mem_free(mut handle: *mut core::ffi::c_void) -> i32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut ret: i32 = 0 as i32;
    if (!(!((*(wma_handle)).link_stats_results).is_null())) {
        return (0 as i32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"free link_stats_results\0".as_ptr()) as *const u8));
    qdf_mutex_acquire((((&raw mut (*(wma_handle)).radio_stats_lock)) as *mut qdf_lock_s));
    ret = __wma_unified_radio_tx_mem_free(wma_handle);
    qdf_mutex_release((((&raw mut (*(wma_handle)).radio_stats_lock)) as *mut qdf_lock_s));
    return ret;
}

// source line 2051
unsafe extern "C" fn __wma_unified_radio_tx_power_level_stats_event_handler(mut wma_handle: *mut t_wma_handle, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut param_tlvs: *mut WMI_RADIO_TX_POWER_LEVEL_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_RADIO_TX_POWER_LEVEL_STATS_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_tx_power_level_stats_evt_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tx_power_level_stats_evt_fixed_param);
    let mut tx_power_level_values: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut link_stats_results: *mut tSirLLStatsResults = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSirLLStatsResults);
    let mut rs_results: *mut wifi_radio_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_radio_stats);
    let mut max_total_num_tx_power_levels: u32 = 0 as u32;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    '__lbl_post_stats: {
        max_total_num_tx_power_levels = (((1024 as i32)) as u32);
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"__wma_unified_radio_tx_power_level_stats_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
        if (!(!(mac).is_null())) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr. Exiting\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!((((*(mac)).sme).link_layer_stats_cb).is_some())) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"HDD callback is null\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        param_tlvs = ((cmd_param_info) as *mut WMI_RADIO_TX_POWER_LEVEL_STATS_EVENTID_param_tlvs);
        if (!(!(param_tlvs).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid tx power level stats event\0".as_ptr()) as *const u8), ((b"__wma_unified_radio_tx_power_level_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        fixed_param = (*(param_tlvs)).fixed_param;
        if (!(!(fixed_param).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param_tlvs for Radio tx_power level Stats\0".as_ptr()) as *const u8), ((b"__wma_unified_radio_tx_power_level_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        link_stats_results = (*(wma_handle)).link_stats_results;
        if (!(!(link_stats_results).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_stats_results is NULL\0".as_ptr()) as *const u8), ((b"__wma_unified_radio_tx_power_level_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((((((*(fixed_param)).num_tx_power_levels) as u64)) > ((378 as u64)))) || ((((*(fixed_param)).num_tx_power_levels) > ((*(param_tlvs)).num_tx_time_per_power_level)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess tx_power buffers:%d, num_tx_time_per_power_level:%d\0".as_ptr()) as *const u8), ((b"__wma_unified_radio_tx_power_level_stats_event_handler\0".as_ptr()) as *const u8), (*(fixed_param)).num_tx_power_levels, (*(param_tlvs)).num_tx_time_per_power_level);
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(fixed_param)).radio_id) >= (tSirLLStatsResults::__fld_get_num_radio(((link_stats_results) as *const tSirLLStatsResults)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid radio_id %d num_radio %d\0".as_ptr()) as *const u8), ((b"__wma_unified_radio_tx_power_level_stats_event_handler\0".as_ptr()) as *const u8), (*(fixed_param)).radio_id, tSirLLStatsResults::__fld_get_num_radio(((link_stats_results) as *const tSirLLStatsResults)));
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(fixed_param)).total_num_tx_power_levels) > (max_total_num_tx_power_levels)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Invalid total_num_tx_power_levels %d\0".as_ptr()) as *const u8), (*(fixed_param)).total_num_tx_power_levels);
            return ((22 as i32)).wrapping_neg();
        }
        rs_results = ((((((((((&raw mut (*(link_stats_results)).results)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut wifi_radio_stats)).wrapping_offset(((*(fixed_param)).radio_id) as isize);
        tx_power_level_values = (((*(param_tlvs)).tx_time_per_power_level) as *mut u8);
        if ((((*(rs_results)).total_num_tx_power_levels) != 0) && ((((*(fixed_param)).total_num_tx_power_levels) > ((*(rs_results)).total_num_tx_power_levels)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess tx_power buffers:%d, total_num_tx_power_levels:%d\0".as_ptr()) as *const u8), ((b"__wma_unified_radio_tx_power_level_stats_event_handler\0".as_ptr()) as *const u8), (*(fixed_param)).total_num_tx_power_levels, (*(rs_results)).total_num_tx_power_levels);
            return ((22 as i32)).wrapping_neg();
        }
        (*(rs_results)).total_num_tx_power_levels = (*(fixed_param)).total_num_tx_power_levels;
        if (!(((*(rs_results)).total_num_tx_power_levels) != 0)) {
            { let __lp = ((&raw mut (*(link_stats_results)).nr_received)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__lbl_post_stats;
        }
        if (((((*(fixed_param)).power_level_offset) > ((*(rs_results)).total_num_tx_power_levels))) || ((((*(fixed_param)).num_tx_power_levels) > ((((*(rs_results)).total_num_tx_power_levels).wrapping_sub((*(fixed_param)).power_level_offset)))))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid offset %d total_num %d num %d\0".as_ptr()) as *const u8), ((b"__wma_unified_radio_tx_power_level_stats_event_handler\0".as_ptr()) as *const u8), (*(fixed_param)).power_level_offset, (*(rs_results)).total_num_tx_power_levels, (*(fixed_param)).num_tx_power_levels);
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*(rs_results)).tx_time_per_power_level).is_null())) {
            (*(rs_results)).tx_time_per_power_level = ((__qdf_mem_malloc((((4u64)).wrapping_mul((((*(rs_results)).total_num_tx_power_levels) as u64))), ((b"__wma_unified_radio_tx_power_level_stats_event_handler\0".as_ptr()) as *const u8), (((2154 as i32)) as u32))) as *mut u32);
            if (!(!((*(rs_results)).tx_time_per_power_level).is_null())) {
                (*(rs_results)).total_num_tx_power_levels = (0 as u32);
                { let __lp = ((&raw mut (*(link_stats_results)).nr_received)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__lbl_post_stats;
            }
        }
        qdf_mem_copy((((((((*(rs_results)).tx_time_per_power_level).wrapping_offset(((*(fixed_param)).power_level_offset) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((tx_power_level_values) as *const core::ffi::c_void), (((((4u64)).wrapping_mul((((*(fixed_param)).num_tx_power_levels) as u64)))) as u32));
        if (((*(rs_results)).total_num_tx_power_levels) == ((((*(fixed_param)).num_tx_power_levels).wrapping_add((*(fixed_param)).power_level_offset)))) {
            (*(link_stats_results)).moreResultToFollow = (0 as u32);
            { let __lp = ((&raw mut (*(link_stats_results)).nr_received)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"num tx pwr lvls %u num tx pwr lvls %u pwr lvl offset %u radio_id %u moretofollow: %u nr_received: %u\0".as_ptr()) as *const u8), (*(fixed_param)).total_num_tx_power_levels, (*(fixed_param)).num_tx_power_levels, (*(fixed_param)).power_level_offset, (*(fixed_param)).radio_id, (*(link_stats_results)).moreResultToFollow, (*(link_stats_results)).nr_received);
        if ((*(link_stats_results)).moreResultToFollow) != 0 {
            return (0 as i32);
        }
    } // label: post_stats
    if ((tSirLLStatsResults::__fld_get_num_radio(((link_stats_results) as *const tSirLLStatsResults))) != ((*(link_stats_results)).nr_received)) {
        return (0 as i32);
    }
    ((((*(mac)).sme).link_layer_stats_cb).unwrap_unchecked())((*(mac)).hdd_handle, (4338 as i32), link_stats_results, ((*(mac)).sme).ll_stats_context);
    return (0 as i32);
    0 as i32
}

// source line 2214
unsafe extern "C" fn wma_unified_radio_tx_power_level_stats_event_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut ret: i32 = 0 as i32;
    qdf_mutex_acquire((((&raw mut (*(wma_handle)).radio_stats_lock)) as *mut qdf_lock_s));
    ret = __wma_unified_radio_tx_power_level_stats_event_handler(wma_handle, cmd_param_info, len);
    qdf_mutex_release((((&raw mut (*(wma_handle)).radio_stats_lock)) as *mut qdf_lock_s));
    return ret;
}

// source line 2232
unsafe extern "C" fn wma_copy_chan_stats(mut num_chan: u32, mut channels: *mut wifi_channel_stats, mut rs_results: *mut wifi_radio_stats) -> i32 {
    let mut num_chan_in_prev_event: u32 = (*(rs_results)).num_channels;
    let mut channels_in_prev_event: *mut wifi_channel_stats = (*(rs_results)).channels;
    if (!(!((*(rs_results)).channels).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Num of channels in first event %d\0".as_ptr()) as *const u8), num_chan);
        (*(rs_results)).num_channels = num_chan;
        (*(rs_results)).channels = channels;
        return (0 as i32);
    }
    if (((((*(rs_results)).num_channels).wrapping_add(num_chan))) > ((((102 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: total chan stats num unexpected %d new %d\0".as_ptr()) as *const u8), ((b"wma_copy_chan_stats\0".as_ptr()) as *const u8), (*(rs_results)).num_channels, num_chan);
        __qdf_mem_free(((channels) as *mut core::ffi::c_void));
        return (0 as i32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Num of channels in Second event %d\0".as_ptr()) as *const u8), num_chan);
    { let __lp = ((&raw mut (*(rs_results)).num_channels)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(num_chan); *__lp = __nv; __nv };
    (*(rs_results)).channels = ((__qdf_mem_malloc((((((*(rs_results)).num_channels) as u64)).wrapping_mul((32u64))), ((b"wma_copy_chan_stats\0".as_ptr()) as *const u8), (((2257 as i32)) as u32))) as *mut wifi_channel_stats);
    if (!(!((*(rs_results)).channels).is_null())) {
        __qdf_mem_free(((channels) as *mut core::ffi::c_void));
        __qdf_mem_free(((channels_in_prev_event) as *mut core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    qdf_mem_copy((((*(rs_results)).channels) as *mut core::ffi::c_void), ((channels_in_prev_event) as *const core::ffi::c_void), ((((((num_chan_in_prev_event) as u64)).wrapping_mul((32u64)))) as u32));
    qdf_mem_copy(((((*(rs_results)).channels).wrapping_offset((num_chan_in_prev_event) as isize)) as *mut core::ffi::c_void), ((channels) as *const core::ffi::c_void), ((((((num_chan) as u64)).wrapping_mul((32u64)))) as u32));
    __qdf_mem_free(((channels) as *mut core::ffi::c_void));
    __qdf_mem_free(((channels_in_prev_event) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 2288
unsafe extern "C" fn __wma_unified_link_radio_stats_event_handler(mut wma_handle: *mut t_wma_handle, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut param_tlvs: *mut WMI_RADIO_LINK_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_RADIO_LINK_STATS_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_radio_link_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_radio_link_stats_event_fixed_param);
    let mut radio_stats: *mut wmi_radio_link_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_radio_link_stats);
    let mut channel_stats: *mut wmi_channel_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_channel_stats);
    let mut link_stats_results: *mut tSirLLStatsResults = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSirLLStatsResults);
    let mut results: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut t_radio_stats: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut t_channel_stats: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut next_chan_offset: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut num_chan_in_this_event: u32 = 0 as u32;
    let mut radio_stats_size: u64 = 0 as u64;
    let mut chan_stats_size: u64 = 0 as u64;
    let mut link_stats_results_size: u64 = 0 as u64;
    let mut rs_results: *mut wifi_radio_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_radio_stats);
    let mut chn_results: *mut wifi_channel_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_channel_stats);
    let mut channels_in_this_event: *mut wifi_channel_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_channel_stats);
    let mut per_chan_rx_tx_time_enabled: bool = false;
    let mut status: i32 = 0 as i32;
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut stats_len: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut cfg: *mut wma_ini_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_ini_config);
    let mut exclude_selftx_from_cca_busy: bool = false;
    '__lbl_link_radio_stats_cb: {
        num_chan_in_this_event = (0 as u32);
        rs_results = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_radio_stats);
        per_chan_rx_tx_time_enabled = ((0 as i32)) != 0;
        stats_len = (0 as u32);
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
        cfg = wma_get_ini_handle(wma_handle);
        if (!(!(mac).is_null())) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr. Exiting\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(cfg).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL WMA ini handle\0".as_ptr()) as *const u8), ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        exclude_selftx_from_cca_busy = (*(cfg)).exclude_selftx_from_cca_busy;
        if (!((((*(mac)).sme).link_layer_stats_cb).is_some())) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"HDD callback is null\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        param_tlvs = ((cmd_param_info) as *mut WMI_RADIO_LINK_STATS_EVENTID_param_tlvs);
        if (!(!(param_tlvs).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats event\0".as_ptr()) as *const u8), ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        fixed_param = (*(param_tlvs)).fixed_param;
        if ((((!(fixed_param).is_null()) && ((!(((*(fixed_param)).num_radio) != 0))))) && ((!(((*(fixed_param)).more_radio_events) != 0)))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"FW indicates dummy link radio stats\0".as_ptr()) as *const u8));
            if (!(!((*(wma_handle)).link_stats_results).is_null())) {
                (*(wma_handle)).link_stats_results = ((__qdf_mem_malloc((28u64), ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8), (((2349 as i32)) as u32))) as *mut tSirLLStatsResults);
                if (!(!((*(wma_handle)).link_stats_results).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
            }
            wma_unified_link_stats_results_mem_free((*(wma_handle)).link_stats_results);
            link_stats_results = (*(wma_handle)).link_stats_results;
            tSirLLStatsResults::__fld_set_num_radio(((link_stats_results) as *mut tSirLLStatsResults), (*(fixed_param)).num_radio);
            break '__lbl_link_radio_stats_cb;
        }
        radio_stats = (*(param_tlvs)).radio_stats;
        channel_stats = (*(param_tlvs)).channel_stats;
        if (((((!(!(fixed_param).is_null()))) || ((!(!(radio_stats).is_null()))))) || (((((*(radio_stats)).num_channels) != 0) && ((!(!(channel_stats).is_null())))))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param_tlvs for Radio Stats\0".as_ptr()) as *const u8), ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(radio_stats)).num_channels) > ((((102 as i32)) as u32)))) || ((((*(radio_stats)).num_channels) > ((*(param_tlvs)).num_channel_stats)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Too many channels %d\0".as_ptr()) as *const u8), ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8), (*(radio_stats)).num_channels);
            return ((22 as i32)).wrapping_neg();
        }
        radio_stats_size = (80u64);
        chan_stats_size = (32u64);
        if (((((*(fixed_param)).num_radio) as u64)) > ({ let __a: u64 = (4294967267 as u64); let __b: u64 = radio_stats_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess num_radio %d is leading to int overflow\0".as_ptr()) as *const u8), ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8), (*(fixed_param)).num_radio);
            return ((22 as i32)).wrapping_neg();
        }
        link_stats_results_size = (((28u64)).wrapping_add((((((*(fixed_param)).num_radio) as u64)).wrapping_mul(radio_stats_size))));
        if (((*(radio_stats)).radio_id) >= ((*(fixed_param)).num_radio)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid radio id:%d, num radio:%d\0".as_ptr()) as *const u8), ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8), (*(radio_stats)).radio_id, (*(fixed_param)).num_radio);
            return ((22 as i32)).wrapping_neg();
        }
        if ((!((*(wma_handle)).link_stats_results).is_null()) && ((!((tSirLLStatsResults::__fld_get_num_radio((((*(wma_handle)).link_stats_results) as *const tSirLLStatsResults))) != 0)))) {
            __wma_unified_radio_tx_mem_free(wma_handle);
        }
        if (!(!((*(wma_handle)).link_stats_results).is_null())) {
            (*(wma_handle)).link_stats_results = ((__qdf_mem_malloc(link_stats_results_size, ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8), (((2403 as i32)) as u32))) as *mut tSirLLStatsResults);
            if (!(!((*(wma_handle)).link_stats_results).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
        }
        link_stats_results = (*(wma_handle)).link_stats_results;
        if ((tSirLLStatsResults::__fld_get_num_radio(((link_stats_results) as *const tSirLLStatsResults))) == ((0 as u32))) {
            tSirLLStatsResults::__fld_set_num_radio(((link_stats_results) as *mut tSirLLStatsResults), (*(fixed_param)).num_radio);
        } else {
            if ((tSirLLStatsResults::__fld_get_num_radio(((link_stats_results) as *const tSirLLStatsResults))) < ((*(fixed_param)).num_radio)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid following WMI_RADIO_LINK_STATS_EVENTID. Discarding this set\0".as_ptr()) as *const u8), ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Radio stats Fixed Param: req_id: %u num_radio: %u more_radio_events: %u more_channels %u\0".as_ptr()) as *const u8), (*(fixed_param)).request_id, (*(fixed_param)).num_radio, (*(fixed_param)).more_radio_events, (*(fixed_param)).more_channels);
        results = (((&raw mut (*(link_stats_results)).results)) as *mut u8);
        t_radio_stats = ((radio_stats) as *mut u8);
        t_channel_stats = ((channel_stats) as *mut u8);
        rs_results = (((((((results).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut wifi_radio_stats)).wrapping_offset(((*(radio_stats)).radio_id) as isize);
        if (!(((*(rs_results)).more_channels) != 0)) {
            (*(rs_results)).radio = (*(radio_stats)).radio_id;
            (*(rs_results)).on_time = (*(radio_stats)).on_time;
            (*(rs_results)).tx_time = (*(radio_stats)).tx_time;
            (*(rs_results)).rx_time = (*(radio_stats)).rx_time;
            (*(rs_results)).on_time_scan = (*(radio_stats)).on_time_scan;
            (*(rs_results)).on_time_nbd = (*(radio_stats)).on_time_nbd;
            (*(rs_results)).on_time_gscan = (*(radio_stats)).on_time_gscan;
            (*(rs_results)).on_time_roam_scan = (*(radio_stats)).on_time_roam_scan;
            (*(rs_results)).on_time_pno_scan = (*(radio_stats)).on_time_pno_scan;
            (*(rs_results)).on_time_hs20 = (*(radio_stats)).on_time_hs20;
            (*(rs_results)).on_time_host_scan = (*(radio_stats)).on_time_host_scan;
            (*(rs_results)).on_time_lpi_scan = (*(radio_stats)).on_time_lpi_scan;
            if !((*(rs_results)).channels).is_null() {
                __qdf_mem_free((((*(rs_results)).channels) as *mut core::ffi::c_void));
                (*(rs_results)).channels = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_channel_stats);
            }
        }
        (*(rs_results)).total_num_tx_power_levels = (0 as u32);
        if !((*(rs_results)).tx_time_per_power_level).is_null() {
            __qdf_mem_free((((*(rs_results)).tx_time_per_power_level) as *mut core::ffi::c_void));
            (*(rs_results)).tx_time_per_power_level = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        }
        per_chan_rx_tx_time_enabled = wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((215 as i32)) as u32));
        if (!(per_chan_rx_tx_time_enabled)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"LL Stats per channel tx time and rx time are not supported.\0".as_ptr()) as *const u8));
        }
        (*(rs_results)).more_channels = (*(fixed_param)).more_channels;
        num_chan_in_this_event = (*(radio_stats)).num_channels;
        if (num_chan_in_this_event) != 0 {
            channels_in_this_event = ((__qdf_mem_malloc((((((*(radio_stats)).num_channels) as u64)).wrapping_mul(chan_stats_size)), ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8), (((2472 as i32)) as u32))) as *mut wifi_channel_stats);
            if (!(!(channels_in_this_event).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            chn_results = ((((channels_in_this_event).wrapping_offset(((0 as i32)) as isize))) as *mut wifi_channel_stats);
            next_chan_offset = (((4 as u64)) as u32);
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Channel Stats Info, radio id %d, total channels %d\0".as_ptr()) as *const u8), (*(radio_stats)).radio_id, (*(radio_stats)).num_channels);
            info = ((__qdf_mem_malloc((((350 as i32)) as u64), ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8), (((2482 as i32)) as u32))) as *mut u8);
            if (!(!(info).is_null())) {
                __qdf_mem_free(((channels_in_this_event) as *mut core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            {
                count = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                    if !(((count) < ((*(radio_stats)).num_channels))) { break '__kf_loop_1; }
                    if (((((exclude_selftx_from_cca_busy) as i32)) != 0) && ((((*(channel_stats)).cca_busy_time) >= ((*(channel_stats)).tx_time)))) {
                        { let __lp = ((&raw mut (*(channel_stats)).cca_busy_time)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(channel_stats)).tx_time); *__lp = __nv; __nv };
                    }
                    ret = scnprintf((info).wrapping_offset((stats_len) as isize), (((((((350 as i32)) as u32)).wrapping_sub(stats_len))) as u64), ((b" %d[%d][%d][%d]\0".as_ptr()) as *const u8), (*(channel_stats)).center_freq, (*(channel_stats)).channel_width, (*(channel_stats)).center_freq0, (*(channel_stats)).center_freq1);
                    if ((ret) <= ((0 as i32))) {
                        break '__kf_loop_1;
                    }
                    { let __old = stats_len; let __nv = __old.wrapping_add(((ret) as u32)); stats_len = __nv; __nv };
                    ret = scnprintf((info).wrapping_offset((stats_len) as isize), (((((((350 as i32)) as u32)).wrapping_sub(stats_len))) as u64), ((b"[%d][%d][%d][%d]\0".as_ptr()) as *const u8), (*(channel_stats)).radio_awake_time, (*(channel_stats)).cca_busy_time, (*(channel_stats)).tx_time, (*(channel_stats)).rx_time);
                    if ((ret) <= ((0 as i32))) {
                        break '__kf_loop_1;
                    }
                    { let __old = stats_len; let __nv = __old.wrapping_add(((ret) as u32)); stats_len = __nv; __nv };
                    if ((stats_len) >= ((((278 as i32)) as u32))) {
                        __qdf_trace_noop((((49 as i32)) as u32), ((b"freq[width][freq0][freq1][awake time][cca busy time][tx time][rx time] :%s\0".as_ptr()) as *const u8), info);
                        stats_len = (0 as u32);
                    }
                    { let __old = channel_stats; let __nv = (__old).wrapping_offset(1); channel_stats = __nv; __old };
                    qdf_mem_copy(((chn_results) as *mut core::ffi::c_void), (((t_channel_stats).wrapping_offset((next_chan_offset) as isize)) as *const core::ffi::c_void), ((chan_stats_size) as u32));
                    { let __old = chn_results; let __nv = (__old).wrapping_offset(1); chn_results = __nv; __old };
                    { let __old = next_chan_offset; let __nv = __old.wrapping_add((((36u64)) as u32)); next_chan_offset = __nv; __nv };
                }
            }
            if (stats_len) != 0 {
                __qdf_trace_noop((((49 as i32)) as u32), ((b"freq[width][freq0][freq1][awake time][cca busy time][tx time][rx time] :%s\0".as_ptr()) as *const u8), info);
            }
            __qdf_mem_free(((info) as *mut core::ffi::c_void));
            status = wma_copy_chan_stats(num_chan_in_this_event, channels_in_this_event, rs_results);
            if (status) != 0 {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to copy channel stats\0".as_ptr()) as *const u8), ((b"__wma_unified_link_radio_stats_event_handler\0".as_ptr()) as *const u8));
                return status;
            }
        }
    } // label: link_radio_stats_cb
    (*(link_stats_results)).paramId = (((1 as i32)) as u32);
    (*(link_stats_results)).rspId = (*(fixed_param)).request_id;
    (*(link_stats_results)).ifaceId = ((((*(fixed_param)).vdev_id_info).vdev_id) as u8);
    (*(link_stats_results)).peer_event_number = (0 as u32);
    (*(link_stats_results)).moreResultToFollow = (*(fixed_param)).more_radio_events;
    if ((((!(rs_results).is_null()) && (((*(rs_results)).more_channels) != 0))) || (((*(link_stats_results)).moreResultToFollow) != 0)) {
        return (0 as i32);
    }
    if (tSirLLStatsResults::__fld_get_num_radio(((link_stats_results) as *const tSirLLStatsResults))) != 0 {
        { let __lp = ((&raw mut (*(link_stats_results)).nr_received)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if ((tSirLLStatsResults::__fld_get_num_radio(((link_stats_results) as *const tSirLLStatsResults))) != ((*(link_stats_results)).nr_received)) {
            return (0 as i32);
        }
    }
    ((((*(mac)).sme).link_layer_stats_cb).unwrap_unchecked())((*(mac)).hdd_handle, (4338 as i32), link_stats_results, ((*(mac)).sme).ll_stats_context);
    return (0 as i32);
    0 as i32
}

// source line 2596
unsafe extern "C" fn wma_unified_link_radio_stats_event_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut ret: i32 = 0 as i32;
    qdf_mutex_acquire((((&raw mut (*(wma_handle)).radio_stats_lock)) as *mut qdf_lock_s));
    ret = __wma_unified_link_radio_stats_event_handler(wma_handle, cmd_param_info, len);
    qdf_mutex_release((((&raw mut (*(wma_handle)).radio_stats_lock)) as *mut qdf_lock_s));
    return ret;
}

// source line 2709
#[inline(always)]
unsafe extern "C" fn wma_peer_ps_evt_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    return (0 as i32);
}

// source line 2723
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_register_ll_stats_event_handler(mut wma_handle: *mut t_wma_handle) {
    if (__wma_validate_handle(wma_handle, ((b"wma_register_ll_stats_event_handler\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((87 as i32)) as u32), Some(wma_unified_link_iface_stats_event_handler), (0 as u8));
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((88 as i32)) as u32), Some(wma_unified_link_peer_stats_event_handler), (0 as u8));
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((89 as i32)) as u32), Some(wma_unified_link_radio_stats_event_handler), (0 as u8));
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((182 as i32)) as u32), Some(wma_unified_radio_tx_power_level_stats_event_handler), (0 as u8));
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((43 as i32)) as u32), Some(wma_peer_ps_evt_handler), (0 as u8));
    wmi_unified_register_event_handler((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((183 as i32)) as u32), Some(wma_ll_stats_evt_handler), (0 as u8));
}

// source line 2755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_ll_stats_clear_req(mut wma: *mut t_wma_handle, mut clearReq: *mut tSirLLStatsClearReq) -> u32 {
    let mut addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cmd: ll_stats_clear_params = { let mut __init: ll_stats_clear_params = core::mem::zeroed();
__init.req_id = (0 as u32);
__init };
    let mut ret: i32 = 0 as i32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((!(!(clearReq).is_null()))) || ((!(!(wma).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: input pointer is NULL\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_clear_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev = ((*((*(wma)).interfaces).wrapping_offset(((*(clearReq)).staId) as isize))).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_clear_req\0".as_ptr()) as *const u8), (((*(clearReq)).staId) as i32));
        return (((16 as i32)) as u32);
    }
    (cmd).stop_req = (*(clearReq)).stopReq;
    (cmd).vdev_id = (*(clearReq)).staId;
    (cmd).stats_clear_mask = (*(clearReq)).statsClearReqMask;
    vdev = ((*((*(wma)).interfaces).wrapping_offset(((*(clearReq)).staId) as isize))).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_clear_req\0".as_ptr()) as *const u8), (((*(clearReq)).staId) as i32));
        return (((16 as i32)) as u32);
    }
    addr = wlan_vdev_mlme_get_macaddr(vdev);
    if (!(!(addr).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get macaddr for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_clear_req\0".as_ptr()) as *const u8), (((*(clearReq)).staId) as i32));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut ((cmd).peer_macaddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    ret = ((wmi_unified_process_ll_stats_clear_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((((&raw mut (cmd))) as *mut ll_stats_clear_params)) as *const ll_stats_clear_params))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send clear link stats req\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_clear_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2805
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_ll_stats_set_req(mut wma: *mut t_wma_handle, mut setReq: *mut tSirLLStatsSetReq) -> u32 {
    let mut cmd: ll_stats_set_params = { let mut __init: ll_stats_set_params = core::mem::zeroed();
__init.req_id = (0 as u32);
__init };
    let mut ret: i32 = 0 as i32;
    if (((!(!(setReq).is_null()))) || ((!(!(wma).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: input pointer is NULL\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_set_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (cmd).mpdu_size_threshold = (*(setReq)).mpduSizeThreshold;
    (cmd).aggressive_statistics_gathering = (*(setReq)).aggressiveStatisticsGathering;
    ret = ((wmi_unified_process_ll_stats_set_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (((((&raw mut (cmd))) as *mut ll_stats_set_params)) as *const ll_stats_set_params))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send set link stats request\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_set_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2832
unsafe extern "C" fn wma_send_ll_stats_get_cmd(mut wma_handle: *mut t_wma_handle, mut cmd: *mut ll_stats_get_params, mut is_unified_ll_stats: bool) -> u32 {
    if (!((((((is_unified_ll_stats) as i32)) != 0) && (((((*((*(wma_handle)).interfaces).wrapping_offset(((*(cmd)).vdev_id) as isize))).r#type) == ((((2 as i32)) as u32))))))) {
        return wmi_unified_process_ll_stats_get_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((cmd) as *const ll_stats_get_params));
    }
    return wmi_process_unified_ll_stats_get_sta_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((cmd) as *const ll_stats_get_params));
}

// source line 2857
unsafe extern "C" fn wma_update_params_for_mlo_stats(mut wma: *mut t_wma_handle, mut getReq: *mut tSirLLStatsGetReq, mut cmd: *mut ll_stats_get_params) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mld_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(cmd)).is_mlo_req = (*(getReq)).is_mlo_req;
    vdev = ((*((*(wma)).interfaces).wrapping_offset(((*(getReq)).staId) as isize))).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_update_params_for_mlo_stats\0".as_ptr()) as *const u8), (((*(getReq)).staId) as i32));
        return (((16 as i32)) as u32);
    }
    if (*(getReq)).is_mlo_req {
        (*(cmd)).vdev_id_bitmap = (*(getReq)).mlo_vdev_id_bitmap;
        mld_addr = wlan_vdev_mlme_get_mldaddr(vdev);
        if (!(!(mld_addr).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mld_macaddr for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_update_params_for_mlo_stats\0".as_ptr()) as *const u8), (((*(getReq)).staId) as i32));
            return (((16 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut ((*(cmd)).mld_macaddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((mld_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 2895
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_process_ll_stats_get_req(mut wma: *mut t_wma_handle, mut getReq: *mut tSirLLStatsGetReq) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cmd: ll_stats_get_params = { let mut __init: ll_stats_get_params = core::mem::zeroed();
__init.req_id = (0 as u32);
__init };
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    if (((!(!(getReq).is_null()))) || ((!(!(wma).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: input pointer is NULL\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_get_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (!(wma_is_vdev_valid((((*(getReq)).staId) as u32)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d not created yet\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_get_req\0".as_ptr()) as *const u8), (((*(getReq)).staId) as i32));
        return (((16 as i32)) as u32);
    }
    (cmd).req_id = (*(getReq)).reqId;
    (cmd).param_id_mask = (*(getReq)).paramIdMask;
    (cmd).vdev_id = (*(getReq)).staId;
    vdev = ((*((*(wma)).interfaces).wrapping_offset(((*(getReq)).staId) as isize))).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_get_req\0".as_ptr()) as *const u8), (((*(getReq)).staId) as i32));
        return (((16 as i32)) as u32);
    }
    addr = wlan_vdev_mlme_get_macaddr(vdev);
    if (!(!(addr).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get macaddr for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_get_req\0".as_ptr()) as *const u8), (((*(getReq)).staId) as i32));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut ((cmd).peer_macaddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    if ((*(getReq)).mlo_vdev_id_bitmap) != 0 {
        status = wma_update_params_for_mlo_stats(wma, getReq, (((&raw mut (cmd))) as *mut ll_stats_get_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update params for mlo_stats\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_get_req\0".as_ptr()) as *const u8));
            return status;
        }
    }
    ret = ((wma_send_ll_stats_get_cmd(wma, (((&raw mut (cmd))) as *mut ll_stats_get_params), (*(getReq)).is_unified_ll_stats)) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send get link stats request\0".as_ptr()) as *const u8), ((b"wma_process_ll_stats_get_req\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2956
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_unified_link_iface_stats_event_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_tlvs: *mut WMI_IFACE_LINK_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_IFACE_LINK_STATS_EVENTID_param_tlvs);
    let mut fixed_param: *mut wmi_iface_link_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_iface_link_stats_event_fixed_param);
    let mut link_stats: *mut wmi_iface_link_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_iface_link_stats);
    let mut iface_link_stats: *mut wmi_iface_link_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_iface_link_stats);
    let mut ac_stats: *mut wmi_wmm_ac_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_wmm_ac_stats);
    let mut iface_ac_stats: *mut wmi_wmm_ac_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_wmm_ac_stats);
    let mut offload_stats: *mut wmi_iface_offload_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_iface_offload_stats);
    let mut iface_offload_stats: *mut wmi_iface_offload_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_iface_offload_stats);
    let mut powersave_stats: *mut wmi_iface_powersave_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_iface_powersave_stats);
    let mut link_stats_results: *mut tSirLLStatsResults = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tSirLLStatsResults);
    let mut iface_stat: *mut wifi_interface_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wifi_interface_stats);
    let mut count: u32 = 0 as u32;
    let mut link_stats_size: u64 = 0 as u64;
    let mut ac_stats_size: u64 = 0 as u64;
    let mut iface_info_size: u64 = 0 as u64;
    let mut link_stats_results_size: u64 = 0 as u64;
    let mut offload_stats_size: u64 = 0 as u64;
    let mut total_ac_size: u64 = 0 as u64;
    let mut total_offload_size: u64 = 0 as u64;
    let mut db2dbm_enabled: bool = false;
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_unified_link_iface_stats_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr. Exiting\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(mac)).sme).link_layer_stats_cb).is_some())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"HDD callback is null\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_tlvs = ((cmd_param_info) as *mut WMI_IFACE_LINK_STATS_EVENTID_param_tlvs);
    if (!(!(param_tlvs).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats event\0".as_ptr()) as *const u8), ((b"wma_unified_link_iface_stats_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    fixed_param = (*(param_tlvs)).fixed_param;
    link_stats = (*(param_tlvs)).iface_link_stats;
    ac_stats = (*(param_tlvs)).ac;
    offload_stats = (*(param_tlvs)).iface_offload_stats;
    if (((((((!(!(fixed_param).is_null()))) || ((!(!(link_stats).is_null()))))) || (((((*(link_stats)).num_ac) != 0) && ((!(!(ac_stats).is_null()))))))) || (((((*(fixed_param)).num_offload_stats) != 0) && ((!(!(offload_stats).is_null())))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param_tlvs for Iface Stats\0".as_ptr()) as *const u8), ((b"wma_unified_link_iface_stats_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(link_stats)).num_ac) > ((((4 as i32)) as u32)))) || ((((*(link_stats)).num_ac) > ((*(param_tlvs)).num_ac)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Excess data received from firmware num_ac %d, param_tlvs->num_ac %d\0".as_ptr()) as *const u8), ((b"wma_unified_link_iface_stats_event_handler\0".as_ptr()) as *const u8), (*(link_stats)).num_ac, (*(param_tlvs)).num_ac);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(fixed_param)).num_offload_stats) > ((((8 as i32)) as u32)))) || ((((*(fixed_param)).num_offload_stats) > ((*(param_tlvs)).num_iface_offload_stats)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Excess num offload stats recvd from fw: %d, um_iface_offload_stats: %d\0".as_ptr()) as *const u8), ((b"wma_unified_link_iface_stats_event_handler\0".as_ptr()) as *const u8), (*(fixed_param)).num_offload_stats, (*(param_tlvs)).num_iface_offload_stats);
        return ((22 as i32)).wrapping_neg();
    }
    link_stats_size = (648u64);
    iface_info_size = (64u64);
    ac_stats_size = (68u64);
    offload_stats_size = (20u64);
    total_ac_size = ((ac_stats_size).wrapping_mul((((4 as i32)) as u64)));
    total_offload_size = ((((offload_stats_size).wrapping_mul((((8 as i32)) as u64)))).wrapping_add((4u64)));
    link_stats_results_size = (((28u64)).wrapping_add(link_stats_size));
    link_stats_results = ((__qdf_mem_malloc(link_stats_results_size, ((b"wma_unified_link_iface_stats_event_handler\0".as_ptr()) as *const u8), (((3038 as i32)) as u32))) as *mut tSirLLStatsResults);
    if (!(!(link_stats_results).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    qdf_mem_zero(((link_stats_results) as *mut core::ffi::c_void), ((link_stats_results_size) as u32));
    (*(link_stats_results)).paramId = (((2 as i32)) as u32);
    (*(link_stats_results)).rspId = (*(fixed_param)).request_id;
    (*(link_stats_results)).ifaceId = (((*(fixed_param)).vdev_id) as u8);
    (*(link_stats_results)).num_peers = (*(link_stats)).num_peers;
    (*(link_stats_results)).peer_event_number = (0 as u32);
    (*(link_stats_results)).moreResultToFollow = (0 as u32);
    iface_stat = (((((&raw mut (*(link_stats_results)).results)) as *mut u8)) as *mut wifi_interface_stats);
    iface_link_stats = (((&raw mut (*(iface_stat)).link_stats)) as *mut wmi_iface_link_stats);
    (*(iface_link_stats)) = (*(link_stats));
    db2dbm_enabled = wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((171 as i32)) as u32));
    if (!(db2dbm_enabled)) {
        { let __lp = ((&raw mut (*(iface_link_stats)).rssi_mgmt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((96 as i32)).wrapping_neg()) as u32)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(iface_link_stats)).rssi_data)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((96 as i32)).wrapping_neg()) as u32)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(iface_link_stats)).rssi_ack)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((96 as i32)).wrapping_neg()) as u32)); *__lp = __nv; __nv };
    }
    ((*(iface_stat)).info).roaming = (*(link_stats)).roam_state;
    ((*(iface_stat)).info).time_slice_duty_cycle = (((*(link_stats)).time_slice_duty_cycle) as u8);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"db2dbm: %d, rssi_mgmt: %d, rssi_data: %d, rssi_ack: %d, beacon_rx %u, time_slice_duty_cycle %u\0".as_ptr()) as *const u8), ((db2dbm_enabled) as i32), (*(iface_link_stats)).rssi_mgmt, (*(iface_link_stats)).rssi_data, (*(iface_link_stats)).rssi_ack, (*(iface_link_stats)).beacon_rx, ((((*(iface_stat)).info).time_slice_duty_cycle) as i32));
    iface_ac_stats = (((((((&raw mut (*(iface_stat)).ac_stats)) as *mut wmi_wmm_ac_stats)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_wmm_ac_stats);
    {
        count = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < ((*(link_stats)).num_ac))) { break '__kf_loop_1; }
            (*(iface_ac_stats)) = (*(ac_stats));
            { let __old = ac_stats; let __nv = (__old).wrapping_offset(1); ac_stats = __nv; __old };
            { let __old = iface_ac_stats; let __nv = (__old).wrapping_offset(1); iface_ac_stats = __nv; __old };
        }
    }
    (*(iface_stat)).num_offload_stats = (*(fixed_param)).num_offload_stats;
    iface_offload_stats = (((((((&raw mut (*(iface_stat)).offload_stats)) as *mut wmi_iface_offload_stats)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_iface_offload_stats);
    {
        count = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < ((*(fixed_param)).num_offload_stats))) { break '__kf_loop_2; }
            (*(iface_offload_stats)) = (*(offload_stats));
            { let __old = offload_stats; let __nv = (__old).wrapping_offset(1); offload_stats = __nv; __old };
            { let __old = iface_offload_stats; let __nv = (__old).wrapping_offset(1); iface_offload_stats = __nv; __old };
        }
    }
    powersave_stats = (*(param_tlvs)).iface_powersave_stats;
    if !(powersave_stats).is_null() {
        (*(iface_stat)).powersave_stats = (*(powersave_stats));
    }
    (*(iface_stat)).vdev_id = (((*(fixed_param)).vdev_id) as u8);
    ((((*(mac)).sme).link_layer_stats_cb).unwrap_unchecked())((*(mac)).hdd_handle, (4338 as i32), link_stats_results, ((*(mac)).sme).ll_stats_context);
    __qdf_mem_free(((link_stats_results) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 3135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_config_stats_ext_threshold(mut wma: *mut t_wma_handle, mut thresh: *mut sir_ll_ext_stats_threshold) {
    let mut status: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut tag: u32 = 0 as u32;
    let mut hdr_len: u32 = 0 as u32;
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut cmd: *mut wmi_pdev_set_stats_threshold_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pdev_set_stats_threshold_cmd_fixed_param);
    let mut cca: *mut wmi_chan_cca_stats_thresh = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_chan_cca_stats_thresh);
    let mut signal: *mut wmi_peer_signal_stats_thresh = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_signal_stats_thresh);
    let mut tx: *mut wmi_tx_stats_thresh = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_tx_stats_thresh);
    let mut rx: *mut wmi_rx_stats_thresh = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_rx_stats_thresh);
    if (!(!(thresh).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid threshold input\0".as_ptr()) as *const u8), ((b"wma_config_stats_ext_threshold\0".as_ptr()) as *const u8));
        return;
    }
    len = (((216 as u64)) as u32);
    buf = wmi_buf_alloc_fl((((*(wma)).wmi_handle) as *mut wmi_unified), len, ((b"wma_config_stats_ext_threshold\0".as_ptr()) as *const u8), (((3159 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return;
    }
    buf_ptr = qdf_nbuf_data(buf);
    tag = (((581 as i32)) as u32);
    hdr_len = (((28 as u64)) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting fixed parameters. tag=%d, len=%d\0".as_ptr()) as *const u8), tag, hdr_len);
    cmd = ((buf_ptr) as *mut wmi_pdev_set_stats_threshold_cmd_fixed_param);
    (*((((&raw mut (*(cmd)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((tag) << (((16 as i32)) as u32))) | (((hdr_len) & ((((65535 as i32)) as u32)))));
    (*(cmd)).enable_thresh = (*(thresh)).enable;
    (*(cmd)).use_thresh_bitmap = (*(thresh)).enable_bitmap;
    (*(cmd)).gbl_thresh = (*(thresh)).global_threshold;
    (*(cmd)).cca_thresh_enable_bitmap = (*(thresh)).cca_bitmap;
    (*(cmd)).signal_thresh_enable_bitmap = (*(thresh)).signal_bitmap;
    (*(cmd)).tx_thresh_enable_bitmap = (*(thresh)).tx_bitmap;
    (*(cmd)).rx_thresh_enable_bitmap = (*(thresh)).rx_bitmap;
    len = (((32u64)) as u32);
    { { let __v: u32 = (((577 as i32)) as u32); tag = __v; __v }; { let __v: u32 = (((32 as u64)) as u32); hdr_len = __v; __v } };
    cca = (((buf_ptr).wrapping_offset((len) as isize)) as *mut wmi_chan_cca_stats_thresh);
    (*((((&raw mut (*(cca)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((tag) << (((16 as i32)) as u32))) | (((hdr_len) & ((((65535 as i32)) as u32)))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting cca parameters. tag=%d, len=%d\0".as_ptr()) as *const u8), tag, hdr_len);
    (*(cca)).idle_time = ((*(thresh)).cca).idle_time;
    (*(cca)).tx_time = ((*(thresh)).cca).tx_time;
    (*(cca)).rx_in_bss_time = ((*(thresh)).cca).rx_in_bss_time;
    (*(cca)).rx_out_bss_time = ((*(thresh)).cca).rx_out_bss_time;
    (*(cca)).rx_busy_time = ((*(thresh)).cca).rx_busy_time;
    (*(cca)).rx_in_bad_cond_time = ((*(thresh)).cca).rx_in_bad_cond_time;
    (*(cca)).tx_in_bad_cond_time = ((*(thresh)).cca).tx_in_bad_cond_time;
    (*(cca)).wlan_not_avail_time = ((*(thresh)).cca).wlan_not_avail_time;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"idle time=%d, tx_time=%d, in_bss=%d, out_bss=%d\0".as_ptr()) as *const u8), (*(cca)).idle_time, (*(cca)).tx_time, (*(cca)).rx_in_bss_time, (*(cca)).rx_out_bss_time);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"rx_busy=%d, rx_bad=%d, tx_bad=%d, not_avail=%d\0".as_ptr()) as *const u8), (*(cca)).rx_busy_time, (*(cca)).rx_in_bad_cond_time, (*(cca)).tx_in_bad_cond_time, (*(cca)).wlan_not_avail_time);
    { let __old = len; let __nv = __old.wrapping_add((((36u64)) as u32)); len = __nv; __nv };
    signal = (((buf_ptr).wrapping_offset((len) as isize)) as *mut wmi_peer_signal_stats_thresh);
    tag = (((578 as i32)) as u32);
    hdr_len = (((8 as u64)) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting signal parameters. tag=%d, len=%d\0".as_ptr()) as *const u8), tag, hdr_len);
    (*((((&raw mut (*(signal)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((tag) << (((16 as i32)) as u32))) | (((hdr_len) & ((((65535 as i32)) as u32)))));
    (*(signal)).per_chain_snr = ((*(thresh)).signal).snr;
    (*(signal)).per_chain_nf = ((*(thresh)).signal).nf;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"snr=%d, nf=%d\0".as_ptr()) as *const u8), (*(signal)).per_chain_snr, (*(signal)).per_chain_nf);
    { let __old = len; let __nv = __old.wrapping_add((((12u64)) as u32)); len = __nv; __nv };
    tx = (((buf_ptr).wrapping_offset((len) as isize)) as *mut wmi_tx_stats_thresh);
    tag = (((579 as i32)) as u32);
    hdr_len = (((52 as u64)) as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting TX parameters. tag=%d, len=%d\0".as_ptr()) as *const u8), tag, len);
    (*((((&raw mut (*(tx)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((tag) << (((16 as i32)) as u32))) | (((hdr_len) & ((((65535 as i32)) as u32)))));
    (*(tx)).tx_msdu_cnt = ((*(thresh)).tx).msdu;
    (*(tx)).tx_mpdu_cnt = ((*(thresh)).tx).mpdu;
    (*(tx)).tx_ppdu_cnt = ((*(thresh)).tx).ppdu;
    (*(tx)).tx_bytes = ((*(thresh)).tx).bytes;
    (*(tx)).tx_msdu_drop_cnt = ((*(thresh)).tx).msdu_drop;
    (*(tx)).tx_drop_bytes = ((*(thresh)).tx).byte_drop;
    (*(tx)).tx_mpdu_retry_cnt = ((*(thresh)).tx).mpdu_retry;
    (*(tx)).tx_mpdu_fail_cnt = ((*(thresh)).tx).mpdu_fail;
    (*(tx)).tx_ppdu_fail_cnt = ((*(thresh)).tx).ppdu_fail;
    (*(tx)).tx_mpdu_aggr = ((*(thresh)).tx).aggregation;
    (*(tx)).tx_succ_mcs = ((*(thresh)).tx).succ_mcs;
    (*(tx)).tx_fail_mcs = ((*(thresh)).tx).fail_mcs;
    (*(tx)).tx_ppdu_delay = ((*(thresh)).tx).delay;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"msdu=%d, mpdu=%d, ppdu=%d, bytes=%d, msdu_drop=%d\0".as_ptr()) as *const u8), (*(tx)).tx_msdu_cnt, (*(tx)).tx_mpdu_cnt, (*(tx)).tx_ppdu_cnt, (*(tx)).tx_bytes, (*(tx)).tx_msdu_drop_cnt);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"byte_drop=%d, mpdu_retry=%d, mpdu_fail=%d, ppdu_fail=%d\0".as_ptr()) as *const u8), (*(tx)).tx_drop_bytes, (*(tx)).tx_mpdu_retry_cnt, (*(tx)).tx_mpdu_fail_cnt, (*(tx)).tx_ppdu_fail_cnt);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"aggr=%d, succ_mcs=%d, fail_mcs=%d, delay=%d\0".as_ptr()) as *const u8), (*(tx)).tx_mpdu_aggr, (*(tx)).tx_succ_mcs, (*(tx)).tx_fail_mcs, (*(tx)).tx_ppdu_delay);
    { let __old = len; let __nv = __old.wrapping_add((((56u64)) as u32)); len = __nv; __nv };
    rx = (((buf_ptr).wrapping_offset((len) as isize)) as *mut wmi_rx_stats_thresh);
    { { let __v: u32 = (((580 as i32)) as u32); tag = __v; __v }; { let __v: u32 = (((56 as u64)) as u32); hdr_len = __v; __v } };
    (*((((&raw mut (*(rx)).tlv_header)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((((tag) << (((16 as i32)) as u32))) | (((hdr_len) & ((((65535 as i32)) as u32)))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting RX parameters. tag=%d, len=%d\0".as_ptr()) as *const u8), tag, hdr_len);
    (*(rx)).mac_rx_mpdu_cnt = ((*(thresh)).rx).mpdu;
    (*(rx)).mac_rx_bytes = ((*(thresh)).rx).bytes;
    (*(rx)).phy_rx_ppdu_cnt = ((*(thresh)).rx).ppdu;
    (*(rx)).phy_rx_bytes = ((*(thresh)).rx).ppdu_bytes;
    (*(rx)).rx_disorder_cnt = ((*(thresh)).rx).disorder;
    (*(rx)).rx_mpdu_retry_cnt = ((*(thresh)).rx).mpdu_retry;
    (*(rx)).rx_mpdu_dup_cnt = ((*(thresh)).rx).mpdu_dup;
    (*(rx)).rx_mpdu_discard_cnt = ((*(thresh)).rx).mpdu_discard;
    (*(rx)).rx_mpdu_aggr = ((*(thresh)).rx).aggregation;
    (*(rx)).rx_mcs = ((*(thresh)).rx).mcs;
    (*(rx)).sta_ps_inds = ((*(thresh)).rx).ps_inds;
    (*(rx)).sta_ps_durs = ((*(thresh)).rx).ps_durs;
    (*(rx)).rx_probe_reqs = ((*(thresh)).rx).probe_reqs;
    (*(rx)).rx_oth_mgmts = ((*(thresh)).rx).other_mgmt;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"rx_mpdu=%d, rx_bytes=%d, rx_ppdu=%d, rx_pbytes=%d\0".as_ptr()) as *const u8), (*(rx)).mac_rx_mpdu_cnt, (*(rx)).mac_rx_bytes, (*(rx)).phy_rx_ppdu_cnt, (*(rx)).phy_rx_bytes);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"disorder=%d, rx_dup=%d, rx_aggr=%d, rx_mcs=%d\0".as_ptr()) as *const u8), (*(rx)).rx_disorder_cnt, (*(rx)).rx_mpdu_dup_cnt, (*(rx)).rx_mpdu_aggr, (*(rx)).rx_mcs);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"rx_ind=%d, rx_dur=%d, rx_probe=%d, rx_mgmt=%d\0".as_ptr()) as *const u8), (*(rx)).sta_ps_inds, (*(rx)).sta_ps_durs, (*(rx)).rx_probe_reqs, (*(rx)).rx_oth_mgmts);
    { let __old = len; let __nv = __old.wrapping_add((((60u64)) as u32)); len = __nv; __nv };
    qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: WMA --> WMI_PDEV_SET_STATS_THRESHOLD_CMDID(0x%x), length=%d\0".as_ptr()) as *const u8), ((b"wma_config_stats_ext_threshold\0".as_ptr()) as *const u8), (16423 as i32), len);
    status = wmi_unified_cmd_send_fl((((*(wma)).wmi_handle) as *mut wmi_unified), buf, len, (((16423 as i32)) as u32), ((b"wma_config_stats_ext_threshold\0".as_ptr()) as *const u8), (((3273 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        wmi_buf_free(buf);
    }
}

// source line 3286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_post_link_status(mut pGetLinkStatus: *mut sAniGetLinkStatus, mut link_status: u8) {
    let mut qdf_status: u32 = (0 as u32);
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    (*(pGetLinkStatus)).linkStatus = link_status;
    (sme_msg).r#type = (((5219 as i32)) as u16);
    (sme_msg).bodyptr = ((pGetLinkStatus) as *mut core::ffi::c_void);
    (sme_msg).bodyval = (0 as u32);
    qdf_status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (3299 as i32), ((b"wma_post_link_status\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to post link status ind msg\0".as_ptr()) as *const u8), ((b"wma_post_link_status\0".as_ptr()) as *const u8));
        __qdf_mem_free(((pGetLinkStatus) as *mut core::ffi::c_void));
    }
}

// source line 3306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_link_status_event_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_UPDATE_VDEV_RATE_STATS_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_UPDATE_VDEV_RATE_STATS_EVENTID_param_tlvs);
    let mut event: *mut wmi_vdev_rate_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_rate_stats_event_fixed_param);
    let mut ht_info: *mut wmi_vdev_rate_ht_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_rate_ht_info);
    let mut intr: *mut wma_txrx_node = (*(wma)).interfaces;
    let mut link_status: u8 = (0 as u8);
    let mut i: u32 = 0 as u32;
    let mut rate_flag: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    param_buf = ((cmd_param_info) as *mut WMI_UPDATE_VDEV_RATE_STATS_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats event\0".as_ptr()) as *const u8), ((b"wma_link_status_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event = (*(param_buf)).fixed_param;
    ht_info = (*(param_buf)).ht_info;
    if (!(!(ht_info).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ht_info\0".as_ptr()) as *const u8), ((b"wma_link_status_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"num_vdev_stats: %d\0".as_ptr()) as *const u8), (*(event)).num_vdev_stats);
    if (((((((*(event)).num_vdev_stats) as u64)) > ((63 as u64)))) || ((((*(event)).num_vdev_stats) > ((*(param_buf)).num_ht_info)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: excess vdev_stats buffers:%d, num_ht_info:%d\0".as_ptr()) as *const u8), ((b"wma_link_status_event_handler\0".as_ptr()) as *const u8), (*(event)).num_vdev_stats, (*(param_buf)).num_ht_info);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(wma_is_vdev_valid((*(ht_info)).vdevid))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdevid %d\0".as_ptr()) as *const u8), ((b"wma_link_status_event_handler\0".as_ptr()) as *const u8), (*(ht_info)).vdevid);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(((*(intr).wrapping_offset(((*(ht_info)).vdevid) as isize))).vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is NULL\0".as_ptr()) as *const u8), ((b"wma_link_status_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wma_get_vdev_rate_flag(((*(intr).wrapping_offset(((*(ht_info)).vdevid) as isize))).vdev, (((&raw mut (rate_flag))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get rate flag\0".as_ptr()) as *const u8), ((b"wma_link_status_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < ((*(event)).num_vdev_stats))) && (!(ht_info).is_null()))) { break '__kf_loop_1; }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"vdevId:%d  tx_nss:%d rx_nss:%d tx_preamble:%d rx_preamble:%d\0".as_ptr()) as *const u8), (*(ht_info)).vdevid, (*(ht_info)).tx_nss, (*(ht_info)).rx_nss, (*(ht_info)).tx_preamble, (*(ht_info)).rx_preamble);
            if (((((*(ht_info)).vdevid) < ((((*(wma)).max_bssid) as u32)))) && (!(((*(intr).wrapping_offset(((*(ht_info)).vdevid) as isize))).plink_status_req).is_null())) {
                if ((((*(ht_info)).tx_nss) != 0) || (((*(ht_info)).rx_nss) != 0)) {
                    link_status = (((2 as i32)) as u8);
                }
                if (((((*(ht_info)).tx_preamble) == ((((3 as i32)) as u32)))) || ((((*(ht_info)).rx_preamble) == ((((3 as i32)) as u32))))) {
                    { let __old = link_status; let __nv = (__old | ((((1 as i32)) as u8))); link_status = __nv; __nv };
                }
                if ((((((*(intr).wrapping_offset(((*(ht_info)).vdevid) as isize))).nss) as i32)) == ((2 as i32))) {
                    { let __old = link_status; let __nv = (__old | ((((8 as i32)) as u8))); link_status = __nv; __nv };
                }
                if (((rate_flag) & ((((224 as i32)) as u32)))) != 0 {
                    { let __old = link_status; let __nv = (__old | ((((4 as i32)) as u8))); link_status = __nv; __nv };
                }
                wma_post_link_status(((((*(intr).wrapping_offset(((*(ht_info)).vdevid) as isize))).plink_status_req) as *mut sAniGetLinkStatus), link_status);
                ((*(intr).wrapping_offset(((*(ht_info)).vdevid) as isize))).plink_status_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                link_status = (0 as u8);
            }
            { let __old = ht_info; let __nv = (__old).wrapping_offset(1); ht_info = __nv; __old };
        }
    }
    return (0 as i32);
}

// source line 3396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_rso_cmd_status_event_handler(mut vdev_id: u8, mut notif: u32) -> i32 {
    let mut rso_status: *mut rso_cmd_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_cmd_status);
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut qdf_status: u32 = 0 as u32;
    rso_status = ((__qdf_mem_malloc((8u64), ((b"wma_rso_cmd_status_event_handler\0".as_ptr()) as *const u8), (((3402 as i32)) as u32))) as *mut rso_cmd_status);
    if (!(!(rso_status).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(rso_status)).vdev_id = ((vdev_id) as u32);
    if ((notif) == ((((4 as i32)) as u32))) {
        (*(rso_status)).status = ((1 as i32)) != 0;
    } else {
        if ((notif) == ((((5 as i32)) as u32))) {
            (*(rso_status)).status = ((0 as i32)) != 0;
        }
    }
    (sme_msg).r#type = (((5256 as i32)) as u16);
    (sme_msg).bodyptr = ((rso_status) as *mut core::ffi::c_void);
    (sme_msg).bodyval = (0 as u32);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Post RSO cmd status to SME\0".as_ptr()) as *const u8));
    qdf_status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (3418 as i32), ((b"wma_rso_cmd_status_event_handler\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to post RSO cmd status to SME\0".as_ptr()) as *const u8), ((b"wma_rso_cmd_status_event_handler\0".as_ptr()) as *const u8));
        __qdf_mem_free(((rso_status) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 3432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_link_speed(mut link_speed: u32) -> u32 {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut ls_ind: *mut link_speed_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut link_speed_info);
    mac_ctx = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_send_link_speed\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac_ctx).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NULL mac ptr. Exiting\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ls_ind = ((__qdf_mem_malloc((12u64), ((b"wma_send_link_speed\0".as_ptr()) as *const u8), (((3443 as i32)) as u32))) as *mut link_speed_info);
    if (!(!(ls_ind).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(ls_ind)).estLinkSpeed = link_speed;
    if (((*(mac_ctx)).sme).link_speed_cb).is_some() {
        ((((*(mac_ctx)).sme).link_speed_cb).unwrap_unchecked())(ls_ind, ((*(mac_ctx)).sme).link_speed_context);
    } else {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"link_speed_cb is null\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((ls_ind) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 3466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_link_speed_event_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_PEER_ESTIMATED_LINKSPEED_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_ESTIMATED_LINKSPEED_EVENTID_param_tlvs);
    let mut event: *mut wmi_peer_estimated_linkspeed_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_estimated_linkspeed_event_fixed_param);
    let mut qdf_status: u32 = 0 as u32;
    param_buf = ((cmd_param_info) as *mut WMI_PEER_ESTIMATED_LINKSPEED_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid linkspeed event\0".as_ptr()) as *const u8), ((b"wma_link_speed_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event = (*(param_buf)).fixed_param;
    qdf_status = wma_send_link_speed((*(event)).est_linkspeed_kbps);
    if (!((((0 as u32)) == (qdf_status)))) {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_unified_debug_print_event_handler(mut handle: *mut core::ffi::c_void, mut datap: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_DEBUG_PRINT_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_DEBUG_PRINT_EVENTID_param_tlvs);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut datalen: u32 = 0 as u32;
    param_buf = ((datap) as *mut WMI_DEBUG_PRINT_EVENTID_param_tlvs);
    if (((!(!(param_buf).is_null()))) || ((!(!((*(param_buf)).data).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get NULL point message from FW\0".as_ptr()) as *const u8), ((b"wma_unified_debug_print_event_handler\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    data = (*(param_buf)).data;
    datalen = (*(param_buf)).num_data;
    if ((((datalen) <= ((0 as u32)))) || (((datalen) > ((((1536 as i32)) as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid data len %d, valid range (1-%d)\0".as_ptr()) as *const u8), ((b"wma_unified_debug_print_event_handler\0".as_ptr()) as *const u8), datalen, (1536 as i32));
        return (16 as i32);
    }
    (*(data).wrapping_offset((((datalen).wrapping_sub((((1 as i32)) as u32)))) as isize)) = (0 as u8);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"FIRMWARE:%s\0".as_ptr()) as *const u8), data);
    return (0 as i32);
}

// source line 3537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_peer_phymode(mut nw_type: u32, mut sta_type: u8, mut is_ht: u8, mut ch_width: u8, mut is_vht: u8, mut is_he: bool, mut is_eht: bool) -> u32 {
    let mut phymode: u32 = (0 as u32);
    match ((nw_type) as i128) {
        1 => '__kf_sw_1: {
            if (((4 as i32)) == (((sta_type) as i32))) {
                if is_he {
                    phymode = (((22 as i32)) as u32);
                } else {
                    if (is_vht) != 0 {
                        phymode = (((12 as i32)) as u32);
                    } else {
                        if (is_ht) != 0 {
                            phymode = (((6 as i32)) as u32);
                        } else {
                            phymode = (((2 as i32)) as u32);
                        }
                    }
                }
            } else {
                phymode = (((2 as i32)) as u32);
                if (((((((((is_ht) as i32)) != 0) || ((((is_vht) as i32)) != 0))) || ((((is_he) as i32)) != 0))) || ((((is_eht) as i32)) != 0)) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HT/VHT is enabled with 11B NW type\0".as_ptr()) as *const u8), ((b"wma_peer_phymode\0".as_ptr()) as *const u8));
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (!((((((((((is_ht) as i32)) != 0) || ((((is_vht) as i32)) != 0))) || ((((is_he) as i32)) != 0))) || ((((is_eht) as i32)) != 0)))) {
                phymode = (((3 as i32)) as u32);
                break '__kf_sw_1;
            }
            if (((1 as i32)) < (((ch_width) as i32))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 80/160 MHz BW sent in 11G, configured 40MHz\0".as_ptr()) as *const u8), ((b"wma_peer_phymode\0".as_ptr()) as *const u8));
            }
            if (ch_width) != 0 {
                phymode = (((if (((is_eht) as i32)) != 0 { (36 as i32) } else { (if (((is_he) as i32)) != 0 { (26 as i32) } else { (if (((is_vht) as i32)) != 0 { (16 as i32) } else { (10 as i32) }) }) })) as u32);
            } else {
                phymode = (((if (((is_eht) as i32)) != 0 { (32 as i32) } else { (if (((is_he) as i32)) != 0 { (22 as i32) } else { (if (((is_vht) as i32)) != 0 { (12 as i32) } else { (6 as i32) }) }) })) as u32);
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            if (!((((((((((is_ht) as i32)) != 0) || ((((is_vht) as i32)) != 0))) || ((((is_he) as i32)) != 0))) || ((((is_eht) as i32)) != 0)))) {
                phymode = (((1 as i32)) as u32);
                break '__kf_sw_1;
            }
            if is_eht {
                if ((((ch_width) as i32)) == ((3 as i32))) {
                    phymode = (((39 as i32)) as u32);
                } else {
                    if ((((ch_width) as i32)) == ((7 as i32))) {
                        phymode = (((40 as i32)) as u32);
                    } else {
                        if ((((ch_width) as i32)) == ((2 as i32))) {
                            phymode = (((37 as i32)) as u32);
                        } else {
                            phymode = (((if (((ch_width) as i32)) != 0 { (33 as i32) } else { (31 as i32) })) as u32);
                        }
                    }
                }
            } else {
                if is_he {
                    if ((((ch_width) as i32)) == ((3 as i32))) {
                        phymode = (((29 as i32)) as u32);
                    } else {
                        if ((((ch_width) as i32)) == ((4 as i32))) {
                            phymode = (((30 as i32)) as u32);
                        } else {
                            if ((((ch_width) as i32)) == ((2 as i32))) {
                                phymode = (((27 as i32)) as u32);
                            } else {
                                phymode = (((if (((ch_width) as i32)) != 0 { (23 as i32) } else { (21 as i32) })) as u32);
                            }
                        }
                    }
                } else {
                    if (is_vht) != 0 {
                        if ((((ch_width) as i32)) == ((3 as i32))) {
                            phymode = (((19 as i32)) as u32);
                        } else {
                            if ((((ch_width) as i32)) == ((4 as i32))) {
                                phymode = (((20 as i32)) as u32);
                            } else {
                                if ((((ch_width) as i32)) == ((2 as i32))) {
                                    phymode = (((17 as i32)) as u32);
                                } else {
                                    phymode = (((if (((ch_width) as i32)) != 0 { (13 as i32) } else { (11 as i32) })) as u32);
                                }
                            }
                        }
                    } else {
                        phymode = (((if (((ch_width) as i32)) != 0 { (7 as i32) } else { (5 as i32) })) as u32);
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid nw type %d\0".as_ptr()) as *const u8), ((b"wma_peer_phymode\0".as_ptr()) as *const u8), nw_type);
            break '__kf_sw_1;
        },
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"nw_type %d is_ht %d ch_width %d is_vht %d is_he %d is_eht %d phymode %d\0".as_ptr()) as *const u8), nw_type, ((is_ht) as i32), ((ch_width) as i32), ((is_vht) as i32), ((is_he) as i32), ((is_eht) as i32), phymode);
    return phymode;
}

// source line 3655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_txrx_fw_stats_reset(mut wma_handle: *mut t_wma_handle, mut vdev_id: u8, mut value: u32) -> i32 {
    let mut req: ol_txrx_stats_req = core::mem::zeroed::<ol_txrx_stats_req>();
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_txrx_fw_stats_reset\0".as_ptr()) as *const u8));
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SOC context is NULL\0".as_ptr()) as *const u8), ((b"wma_txrx_fw_stats_reset\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_zero((((((&raw mut (req))) as *mut ol_txrx_stats_req)) as *mut core::ffi::c_void), (((64u64)) as u32));
    (req).stats_type_reset_mask = value;
    cdp_fw_stats_get(((soc) as *mut cdp_soc_t), vdev_id, (((&raw mut (req))) as *mut ol_txrx_stats_req), ((0 as i32)) != 0, ((0 as i32)) != 0);
    return (0 as i32);
}

// source line 3694
unsafe extern "C" fn wma_is_valid_fw_stats_cmd(mut value: u32) -> bool {
    if ((((((((value) > ((((17 as i32)) as u32)))) || (((value) == ((((14 as i32)) as u32)))))) || (((value) == ((((15 as i32)) as u32)))))) || (((value) == ((((16 as i32)) as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not supported\0".as_ptr()) as *const u8), ((b"wma_is_valid_fw_stats_cmd\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 3715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_txrx_fw_stats_level(mut wma_handle: *mut t_wma_handle, mut vdev_id: u8, mut value: u32) -> i32 {
    let mut req: ol_txrx_stats_req = core::mem::zeroed::<ol_txrx_stats_req>();
    let mut l_up_mask: u32 = 0 as u32;
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_set_txrx_fw_stats_level\0".as_ptr()) as *const u8));
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SOC context is NULL\0".as_ptr()) as *const u8), ((b"wma_set_txrx_fw_stats_level\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((wma_is_valid_fw_stats_cmd(value)) as i32)) == ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_zero((((((&raw mut (req))) as *mut ol_txrx_stats_req)) as *mut core::ffi::c_void), (((64u64)) as u32));
    ((req).print).verbose = (1 as i32);
    l_up_mask = (((((1 as i32)) << ((((value).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32);
    (req).stats_type_upload_mask = l_up_mask;
    cdp_fw_stats_get(((soc) as *mut cdp_soc_t), vdev_id, (((&raw mut (req))) as *mut ol_txrx_stats_req), ((0 as i32)) != 0, ((1 as i32)) != 0);
    return (0 as i32);
}

// source line 3749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_cca_stats(mut wma_handle: *mut t_wma_handle, mut vdev_id: u8) -> u32 {
    if (wmi_unified_congestion_request_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id)) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to congestion request to fw\0".as_ptr()) as *const u8), ((b"wma_get_cca_stats\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 3767
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_beacon_buffer_by_vdev_id(mut vdev_id: u8, mut buffer_size: *mut u32) -> *mut core::ffi::c_void {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut beacon: *mut beacon_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_info);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_size: u32 = 0 as u32;
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_get_beacon_buffer_by_vdev_id\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if ((((vdev_id) as i32)) >= ((((*(wma)).max_bssid) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id %u\0".as_ptr()) as *const u8), ((b"wma_get_beacon_buffer_by_vdev_id\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if (!(wma_is_vdev_in_ap_mode(wma, vdev_id))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdevid %d is not in AP mode\0".as_ptr()) as *const u8), ((b"wma_get_beacon_buffer_by_vdev_id\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    beacon = ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).beacon;
    if (!(!(beacon).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: beacon invalid\0".as_ptr()) as *const u8), ((b"wma_get_beacon_buffer_by_vdev_id\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    qdf_spin_lock_bh((((&raw mut (*(beacon)).lock)) as *mut qdf_spinlock), ((b"wma_get_beacon_buffer_by_vdev_id\0".as_ptr()) as *const u8));
    buf_size = ((qdf_nbuf_len((*(beacon)).buf)) as u32);
    buf = ((__qdf_mem_malloc(((buf_size) as u64), ((b"wma_get_beacon_buffer_by_vdev_id\0".as_ptr()) as *const u8), (((3798 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        qdf_spin_unlock_bh((((&raw mut (*(beacon)).lock)) as *mut qdf_spinlock));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    qdf_mem_copy(((buf) as *mut core::ffi::c_void), ((qdf_nbuf_data((*(beacon)).buf)) as *const core::ffi::c_void), buf_size);
    qdf_spin_unlock_bh((((&raw mut (*(beacon)).lock)) as *mut qdf_spinlock));
    if !(buffer_size).is_null() {
        (*(buffer_size)) = buf_size;
    }
    return ((buf) as *mut core::ffi::c_void);
}

// source line 3814
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_vdev_address_by_vdev_id(mut vdev_id: u8) -> *mut u8 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_get_vdev_address_by_vdev_id\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if ((((vdev_id) as i32)) >= ((((*(wma)).max_bssid) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id %u\0".as_ptr()) as *const u8), ((b"wma_get_vdev_address_by_vdev_id\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    vdev = ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev for vdev_id %u\0".as_ptr()) as *const u8), ((b"wma_get_vdev_address_by_vdev_id\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return wlan_vdev_mlme_get_macaddr(vdev);
}

// source line 3835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_ndi_update_connection_info(mut vdev_id: u8, mut ndp_chan_info: *mut nan_datapath_channel_info) -> u32 {
    let mut wma_iface_entry: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_ndi_update_connection_info\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((16 as i32)) as u32);
    }
    wma_iface_entry = wma_get_interface_by_vdev_id(vdev_id);
    if (!(!(wma_iface_entry).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't find vdev_id %d in WMA table\0".as_ptr()) as *const u8), ((b"wma_ndi_update_connection_info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    if (((((7 as i32)) as u32)) != ((*(wma_iface_entry)).r#type)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Given vdev id(%d) not of type NDI!\0".as_ptr()) as *const u8), ((b"wma_ndi_update_connection_info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    if (!(!(ndp_chan_info).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Provided chan info is NULL!\0".as_ptr()) as *const u8), ((b"wma_ndi_update_connection_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(wma_iface_entry)).chan_width = (*(ndp_chan_info)).ch_width;
    (*(wma_iface_entry)).ch_freq = (*(ndp_chan_info)).freq;
    (*(wma_iface_entry)).nss = (((*(ndp_chan_info)).nss) as u8);
    wlan_mlme_set_vdev_mac_id((*(wma)).pdev, vdev_id, (((*(ndp_chan_info)).mac_id) as u32));
    return (0 as u32);
}

// source line 3875
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_interface_by_vdev_id(mut vdev_id: u8) -> *mut wma_txrx_node {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_get_interface_by_vdev_id\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    }
    if ((((vdev_id) as i32)) >= ((((*(wma)).max_bssid) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id %u\0".as_ptr()) as *const u8), ((b"wma_get_interface_by_vdev_id\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    }
    return (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
}

// source line 3916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_intf_hw_mode_params(mut vdev_id: u32, mut mac_id: u32, mut cfgd_hw_mode_index: u32) {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut hw_mode: policy_mgr_hw_mode_params = core::mem::zeroed::<policy_mgr_hw_mode_params>();
    let mut status: u32 = 0 as u32;
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_update_intf_hw_mode_params\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    if (!(!((*(wma)).interfaces).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface is NULL\0".as_ptr()) as *const u8), ((b"wma_update_intf_hw_mode_params\0".as_ptr()) as *const u8));
        return;
    }
    status = policy_mgr_get_hw_mode_from_idx((*(wma)).psoc, cfgd_hw_mode_index, (((&raw mut (hw_mode))) as *mut policy_mgr_hw_mode_params));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfgd_hw_mode_index %d not found\0".as_ptr()) as *const u8), ((b"wma_update_intf_hw_mode_params\0".as_ptr()) as *const u8), cfgd_hw_mode_index);
        return;
    }
    wlan_mlme_set_vdev_mac_id((*(wma)).pdev, ((vdev_id) as u8), mac_id);
    if ((mac_id) == ((0 as u32))) {
        ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).tx_streams = (((hw_mode).mac0_tx_ss) as u32);
    } else {
        ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).tx_streams = (((hw_mode).mac1_tx_ss) as u32);
    }
}

// source line 3953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_vht_ch_width() -> u32 {
    let mut fw_ch_wd: u32 = (((1 as i32)) as u32);
    let mut wm_hdl: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_get_vht_ch_width\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    let mut vht_cap_info: i32 = 0 as i32;
    if (!(!(wm_hdl).is_null())) {
        return fw_ch_wd;
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle((*(wm_hdl)).psoc);
    if (!(!(tgt_hdl).is_null())) {
        return fw_ch_wd;
    }
    vht_cap_info = target_if_get_vht_cap_info(tgt_hdl);
    if (((vht_cap_info) & ((8 as i32)))) != 0 {
        fw_ch_wd = (((3 as i32)) as u32);
    } else {
        if (((vht_cap_info) & ((4 as i32)))) != 0 {
            fw_ch_wd = (((2 as i32)) as u32);
        }
    }
    return fw_ch_wd;
}

// source line 3984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_num_of_setbits_from_bitmask(mut mask: u32) -> u32 {
    let mut num_of_setbits: u32 = (0 as u32);
    '__kf_loop_1: while (mask) != 0 {
        { let __old = mask; let __nv = (__old & (((mask).wrapping_sub((((1 as i32)) as u32))))); mask = __nv; __nv };
        { let __old = num_of_setbits; let __nv = (__old).wrapping_add(1); num_of_setbits = __nv; __old };
    }
    return num_of_setbits;
}

// source line 4001
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_is_csa_offload_enabled() -> bool {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_is_csa_offload_enabled\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((21 as i32)) as u32));
}

// source line 4012
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_is_mbssid_enabled() -> bool {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_is_mbssid_enabled\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((157 as i32)) as u32));
}

// source line 4035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_config_debug_module_cmd(mut wmi_handle: *mut wmi_unified, mut param: u32, mut val: u32, mut module_id_bitmap: *mut u32, mut bitmap_len: u32) -> u32 {
    let mut dbg_param: dbglog_params = core::mem::zeroed::<dbglog_params>();
    (dbg_param).param = param;
    (dbg_param).val = val;
    (dbg_param).module_id_bitmap = module_id_bitmap;
    (dbg_param).bitmap_len = bitmap_len;
    return wmi_unified_dbglog_cmd_send(wmi_handle, (((&raw mut (dbg_param))) as *mut dbglog_params));
}

// source line 4059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_is_p2p_lo_capable() -> bool {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_is_p2p_lo_capable\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if !(wma).is_null() {
        return wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((120 as i32)) as u32));
    }
    return ((0 as i32)) != 0;
}

// source line 4074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_roam_scan_ch(mut wmi_handle: *mut wmi_unified, mut vdev_id: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut roam_ch: *mut roam_scan_ch_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_scan_ch_resp);
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    if (!(wma_is_vdev_valid(((vdev_id) as u32)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d is not active\0".as_ptr()) as *const u8), ((b"wma_get_roam_scan_ch\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = wmi_unified_get_roam_scan_ch_list(wmi_handle, vdev_id);
    if (((0 as u32)) == (status)) {
        return status;
    }
    roam_ch = ((__qdf_mem_malloc((16u64), ((b"wma_get_roam_scan_ch\0".as_ptr()) as *const u8), (((4089 as i32)) as u32))) as *mut roam_scan_ch_resp);
    if (!(!(roam_ch).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(roam_ch)).command_resp = (((1 as i32)) as u32);
    (*(roam_ch)).num_channels = (0 as u16);
    (*(roam_ch)).chan_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    (*(roam_ch)).vdev_id = ((vdev_id) as u16);
    (sme_msg).r#type = (((5280 as i32)) as u16);
    (sme_msg).bodyptr = ((roam_ch) as *mut core::ffi::c_void);
    if (scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (4102 as i32), ((b"wma_get_roam_scan_ch\0".as_ptr()) as *const u8))) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to post msg to SME\0".as_ptr()) as *const u8), ((b"wma_get_roam_scan_ch\0".as_ptr()) as *const u8));
        __qdf_mem_free(((roam_ch) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    return status;
}

// source line 4112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_capability_enhanced_mcast_filter() -> bool {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_capability_enhanced_mcast_filter\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if !(wma).is_null() {
        return wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((117 as i32)) as u32));
    }
    return ((0 as i32)) != 0;
}

// source line 4125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_is_vdev_up(mut vdev_id: u8) -> bool {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_is_vdev_up\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return ((0 as i32)) != 0;
    }
    return wlan_is_vdev_id_up((*(wma)).pdev, vdev_id);
}

// source line 4135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_acquire_wakelock(mut wl: *mut qdf_wake_lock, mut msec: u32) {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_acquire_wakelock\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    cds_host_diag_log_work(wl, msec, (((16 as i32)) as u32));
    qdf_wake_lock_timeout_acquire(wl, msec);
    qdf_runtime_pm_prevent_suspend((((&raw mut (*(wma)).wmi_cmd_rsp_runtime_lock)) as *mut qdf_runtime_lock));
}

// source line 4144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_release_wakelock(mut wl: *mut qdf_wake_lock) {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_release_wakelock\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    qdf_wake_lock_release(wl, (((16 as i32)) as u32));
    qdf_runtime_pm_allow_suspend((((&raw mut (*(wma)).wmi_cmd_rsp_runtime_lock)) as *mut qdf_runtime_lock));
}

// source line 4152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_vdev_stop_to_fw(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> u32 {
    let mut status: u32 = (((16 as i32)) as u32);
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    if (!(wma_is_vdev_valid(((vdev_id) as u32)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id:%d\0".as_ptr()) as *const u8), ((b"wma_send_vdev_stop_to_fw\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return status;
    }
    wlan_mlme_reset_sta_keepalive_period((*(wma)).psoc, (*(iface)).vdev);
    (*(iface)).bss_max_idle_period = (0 as u16);
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj((*(iface)).vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev mlme obj for vdev id %d\0".as_ptr()) as *const u8), ((b"wma_send_vdev_stop_to_fw\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return status;
    }
    qdf_mem_copy(((mlme_get_dynamic_vdev_config((*(iface)).vdev)) as *mut core::ffi::c_void), ((mlme_get_ini_vdev_config((*(iface)).vdev)) as *const core::ffi::c_void), (((56u64)) as u32));
    status = vdev_mgr_stop_send(vdev_mlme);
    mlme_set_chan_switch_in_progress((*(vdev_mlme)).vdev, ((0 as i32)) != 0);
    return status;
}

// source line 4192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_rcpi_req(mut handle: *mut core::ffi::c_void, mut rcpi_request: *mut sme_rcpi_req) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut cmd: rcpi_req = { let mut __init: rcpi_req = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut node_rcpi_req: *mut sme_rcpi_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_rcpi_req);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    iface = (((((*(wma_handle)).interfaces).wrapping_offset(((*(rcpi_request)).session_id) as isize))) as *mut wma_txrx_node);
    if !((*(iface)).rcpi_req).is_null() {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: previous rcpi request is pending\0".as_ptr()) as *const u8), ((b"wma_get_rcpi_req\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    node_rcpi_req = ((__qdf_mem_malloc((32u64), ((b"wma_get_rcpi_req\0".as_ptr()) as *const u8), (((4208 as i32)) as u32))) as *mut sme_rcpi_req);
    if (!(!(node_rcpi_req).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(node_rcpi_req)) = (*(rcpi_request));
    (*(iface)).rcpi_req = node_rcpi_req;
    (cmd).vdev_id = (*(rcpi_request)).session_id;
    qdf_mem_copy((((((&raw mut (cmd).mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(rcpi_request)).mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (cmd).measurement_type = (*(rcpi_request)).measurement_type;
    if (wmi_unified_send_request_get_rcpi_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((&raw mut (cmd))) as *mut rcpi_req))) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_REQUEST_RCPI_CMDID\0".as_ptr()) as *const u8), ((b"wma_get_rcpi_req\0".as_ptr()) as *const u8));
        (*(iface)).rcpi_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_rcpi_req);
        __qdf_mem_free(((node_rcpi_req) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 4232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_rcpi_event_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut res: rcpi_res = { let mut __init: rcpi_res = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut rcpi_req: *mut sme_rcpi_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_rcpi_req);
    let mut qdf_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut status: u32 = (0 as u32);
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    status = wmi_extract_rcpi_response_event((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((cmd_param_info) as *mut core::ffi::c_void), (((&raw mut (res))) as *mut rcpi_res));
    if ((status) == ((((4 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((res).vdev_id) >= ((((*(wma_handle)).max_bssid) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: received invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_rcpi_event_handler\0".as_ptr()) as *const u8), (res).vdev_id);
        return ((22 as i32)).wrapping_neg();
    }
    iface = (((((*(wma_handle)).interfaces).wrapping_offset(((res).vdev_id) as isize))) as *mut wma_txrx_node);
    if (!(!((*(iface)).rcpi_req).is_null())) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rcpi_req buffer not available\0".as_ptr()) as *const u8), ((b"wma_rcpi_event_handler\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    rcpi_req = (*(iface)).rcpi_req;
    if (!(((*(rcpi_req)).rcpi_callback).is_some())) {
        (*(iface)).rcpi_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_rcpi_req);
        __qdf_mem_free(((rcpi_req) as *mut core::ffi::c_void));
        return (0 as i32);
    }
    if (((((((((res).measurement_type) == ((((5 as i32)) as u32)))) || ((((res).vdev_id) != ((*(rcpi_req)).session_id))))) || ((((res).measurement_type) != ((*(rcpi_req)).measurement_type))))) || ((qdf_mem_cmp((((((&raw mut (res).mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(rcpi_req)).mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
        qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid rcpi_response\0".as_ptr()) as *const u8), ((b"wma_rcpi_event_handler\0".as_ptr()) as *const u8));
        (*(iface)).rcpi_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_rcpi_req);
        __qdf_mem_free(((rcpi_req) as *mut core::ffi::c_void));
        return (0 as i32);
    }
    qdf_mem_copy((((((&raw mut (qdf_mac))) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (res).mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (((*(rcpi_req)).rcpi_callback).unwrap_unchecked())((*(rcpi_req)).rcpi_context, qdf_mac, (res).rcpi_value, status);
    (*(iface)).rcpi_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_rcpi_req);
    __qdf_mem_free(((rcpi_req) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 4285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_vdev_down_to_fw(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> u32 {
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (*(iface)).vdev;
    if (!(wma_is_vdev_valid(((vdev_id) as u32)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id:%d\0".as_ptr()) as *const u8), ((b"wma_send_vdev_down_to_fw\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev mlme obj for vdev id %d\0".as_ptr()) as *const u8), ((b"wma_send_vdev_down_to_fw\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    return vdev_mgr_down_send(vdev_mlme);
}

// source line 4306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wmi_to_sir_peer_type(mut r#type: u32) -> u32 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cannot map wmi_peer_type %d to HAL peer type\0".as_ptr()) as *const u8), ((b"wmi_to_sir_peer_type\0".as_ptr()) as *const u8), r#type);
            return (((6 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 4335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_vc_mode_config(mut wma_handle: *mut core::ffi::c_void, mut vc_bitmap: u32) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut wma: *mut t_wma_handle = ((wma_handle) as *mut t_wma_handle);
    let mut pdevparam: pdev_params = core::mem::zeroed::<pdev_params>();
    (pdevparam).param_id = (((154 as i32)) as u32);
    (pdevparam).param_value = vc_bitmap;
    ret = ((wmi_unified_pdev_param_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (pdevparam))) as *mut pdev_params), (0 as u8))) as i32);
    if (ret) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to Set Voltage Corner config (0x%x)\0".as_ptr()) as *const u8), ((b"wma_set_vc_mode_config\0".as_ptr()) as *const u8), vc_bitmap);
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Successfully Set Voltage Corner config (0x%x)\0".as_ptr()) as *const u8), vc_bitmap);
    return (0 as u32);
}

// source line 4361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_chip_power_save_failure_detected_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_PDEV_CHIP_POWER_SAVE_FAILURE_DETECTED_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_CHIP_POWER_SAVE_FAILURE_DETECTED_EVENTID_param_tlvs);
    let mut event: *mut wmi_chip_power_save_failure_detected_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_chip_power_save_failure_detected_fixed_param);
    let mut pwr_save_fail_params: chip_pwr_save_fail_detected_params = core::mem::zeroed::<chip_pwr_save_fail_detected_params>();
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_chip_power_save_failure_detected_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (__wma_validate_handle(wma, ((b"wma_chip_power_save_failure_detected_handler\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(mac).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(mac)).sme).chip_power_save_fail_cb).is_some())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Callback not registered\0".as_ptr()) as *const u8), ((b"wma_chip_power_save_failure_detected_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((cmd_param_info) as *mut WMI_PDEV_CHIP_POWER_SAVE_FAILURE_DETECTED_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pwr_save_fail_params breached event\0".as_ptr()) as *const u8), ((b"wma_chip_power_save_failure_detected_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event = (*(param_buf)).fixed_param;
    (pwr_save_fail_params).failure_reason_code = (*(event)).power_save_failure_reason_code;
    (*((((&raw mut (pwr_save_fail_params).wake_lock_bitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(event)).protocol_wake_lock_bitmap)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (pwr_save_fail_params).wake_lock_bitmap)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(event)).protocol_wake_lock_bitmap)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (pwr_save_fail_params).wake_lock_bitmap)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (*(event)).protocol_wake_lock_bitmap)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
    (*((((&raw mut (pwr_save_fail_params).wake_lock_bitmap)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (*(event)).protocol_wake_lock_bitmap)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    ((((*(mac)).sme).chip_power_save_fail_cb).unwrap_unchecked())((*(mac)).hdd_handle, (((&raw mut (pwr_save_fail_params))) as *mut chip_pwr_save_fail_detected_params));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Invoke HDD pwr_save_fail callback\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 4406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_roam_scan_stats_event_handler(mut handle: *mut core::ffi::c_void, mut event: *mut u8, mut len: u32) -> i32 {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut roam_scan_stats_req: *mut sir_roam_scan_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_roam_scan_stats);
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut res: *mut wmi_roam_scan_stats_res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res);
    let mut ret: i32 = 0 as i32;
    let mut vdev_id: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_free_res: {
        '__lbl_free_roam_scan_stats_req: {
            roam_scan_stats_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_roam_scan_stats);
            iface = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
            res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res);
            ret = (0 as i32);
            wma_handle = ((handle) as *mut t_wma_handle);
            if (__wma_validate_handle(wma_handle, ((b"wma_roam_scan_stats_event_handler\0".as_ptr()) as *const u8))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            wmi_handle = (((*(wma_handle)).wmi_handle) as *mut wmi_unified);
            if (__wmi_validate_handle(wmi_handle, ((b"wma_roam_scan_stats_event_handler\0".as_ptr()) as *const u8))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            status = wmi_extract_roam_scan_stats_res_evt(wmi_handle, ((event) as *mut core::ffi::c_void), (((&raw mut (vdev_id))) as *mut u32), (((&raw mut (res))) as *mut *mut wmi_roam_scan_stats_res));
            if ((vdev_id) >= ((((*(wma_handle)).max_bssid) as u32))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Received invalid vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_roam_scan_stats_event_handler\0".as_ptr()) as *const u8), vdev_id);
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_free_res;
            }
            iface = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
            if (!(!(iface).is_null())) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Interface not available for vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_roam_scan_stats_event_handler\0".as_ptr()) as *const u8), vdev_id);
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_free_res;
            }
            roam_scan_stats_req = (*(iface)).roam_scan_stats_req;
            (*(iface)).roam_scan_stats_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_roam_scan_stats);
            if (!(!(roam_scan_stats_req).is_null())) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No pending request vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_roam_scan_stats_event_handler\0".as_ptr()) as *const u8), vdev_id);
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_free_res;
            }
            if (((((!((((0 as u32)) == (status))))) || ((!(((*(roam_scan_stats_req)).cb).is_some()))))) || ((((*(roam_scan_stats_req)).vdev_id) != (vdev_id)))) {
                qdf_trace_msg((((49 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam_scan_stats buffer not available\0".as_ptr()) as *const u8), ((b"wma_roam_scan_stats_event_handler\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_free_roam_scan_stats_req;
            }
            (((*(roam_scan_stats_req)).cb).unwrap_unchecked())((*(roam_scan_stats_req)).context, res);
        } // label: free_roam_scan_stats_req
        __qdf_mem_free(((roam_scan_stats_req) as *mut core::ffi::c_void));
        roam_scan_stats_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_roam_scan_stats);
    } // label: free_res
    __qdf_mem_free(((res) as *mut core::ffi::c_void));
    res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_stats_res);
    return ret;
    0 as i32
}

// source line 4474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_roam_scan_stats(mut handle: *mut core::ffi::c_void, mut req: *mut sir_roam_scan_stats) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut cmd: wmi_roam_scan_stats_req = { let mut __init: wmi_roam_scan_stats_req = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut node_req: *mut sir_roam_scan_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_roam_scan_stats);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    iface = (((((*(wma_handle)).interfaces).wrapping_offset(((*(req)).vdev_id) as isize))) as *mut wma_txrx_node);
    if !((*(iface)).roam_scan_stats_req).is_null() {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: previous roam scan stats req is pending\0".as_ptr()) as *const u8), ((b"wma_get_roam_scan_stats\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    node_req = ((__qdf_mem_malloc((24u64), ((b"wma_get_roam_scan_stats\0".as_ptr()) as *const u8), (((4490 as i32)) as u32))) as *mut sir_roam_scan_stats);
    if (!(!(node_req).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(node_req)) = (*(req));
    (*(iface)).roam_scan_stats_req = node_req;
    (cmd).vdev_id = (*(req)).vdev_id;
    if (wmi_unified_send_roam_scan_stats_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((&raw mut (cmd))) as *mut wmi_roam_scan_stats_req))) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send WMI_REQUEST_ROAM_SCAN_STATS_CMDID\0".as_ptr()) as *const u8), ((b"wma_get_roam_scan_stats\0".as_ptr()) as *const u8));
        (*(iface)).roam_scan_stats_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_roam_scan_stats);
        __qdf_mem_free(((node_req) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 4511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_remove_bss_peer_on_failure(mut wma: *mut t_wma_handle, mut vdev_id: u8) {
    let mut pdev_id: u8 = (0 as u8);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_remove_bss_peer_on_failure\0".as_ptr()) as *const u8));
    let mut status: u32 = 0 as u32;
    let mut bss_peer: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    status = wlan_vdev_get_bss_peer_mac((*(iface)).vdev, (((&raw mut (bss_peer))) as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        return;
    }
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: connect failure for vdev %d\0".as_ptr()) as *const u8), ((b"wma_remove_bss_peer_on_failure\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    if (!(cdp_find_peer_exist(((soc) as *mut cdp_soc_t), pdev_id, (((&raw mut (bss_peer).bytes)) as *mut u8)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find peer %pM\0".as_ptr()) as *const u8), ((b"wma_remove_bss_peer_on_failure\0".as_ptr()) as *const u8), (((&raw mut (bss_peer).bytes)) as *mut u8));
        return;
    }
    wma_delete_peer_mlo((*(wma)).psoc, (((&raw mut (bss_peer).bytes)) as *mut u8));
    wma_remove_peer(wma, (((&raw mut (bss_peer).bytes)) as *mut u8), vdev_id, ((0 as i32)) != 0);
}

// source line 4538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_remove_bss_peer_before_join(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut cm_join_req: *mut core::ffi::c_void) -> u32 {
    let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut del_req: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut qdf_status: u32 = 0 as u32;
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut mode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((!(!(wma).is_null()))) || ((!(!((*(wma)).interfaces).is_null())))) {
        return (((16 as i32)) as u32);
    }
    if ((((vdev_id) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id %d\0".as_ptr()) as *const u8), ((b"wma_remove_bss_peer_before_join\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    vdev = ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev, %d\0".as_ptr()) as *const u8), ((b"wma_remove_bss_peer_before_join\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((mode) != ((0 as u32)))) && (((mode) != ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unexpected mode %d vdev %d\0".as_ptr()) as *const u8), ((b"wma_remove_bss_peer_before_join\0".as_ptr()) as *const u8), mode, ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    qdf_status = wlan_vdev_get_bss_peer_mac(vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bssid for vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_remove_bss_peer_before_join\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return qdf_status;
    }
    mac_addr = (((&raw mut (bssid).bytes)) as *mut u8);
    wma_delete_peer_mlo((*(wma)).psoc, mac_addr);
    qdf_status = wma_remove_peer(wma, mac_addr, vdev_id, ((0 as i32)) != 0);
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_remove_peer failed vdev_id:%d\0".as_ptr()) as *const u8), ((b"wma_remove_bss_peer_before_join\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return qdf_status;
    }
    if cds_is_driver_recovering() {
        return (((16 as i32)) as u32);
    }
    if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((110 as i32)) as u32)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Wait for the peer delete. vdev_id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        del_req = wma_fill_hold_req(wma, vdev_id, (((4131 as i32)) as u32), (((9 as i32)) as u8), mac_addr, cm_join_req, (((8000 as i32)) as u32));
        if (!(!(del_req).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate request. vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_remove_bss_peer_before_join\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            qdf_status = (((2 as i32)) as u32);
        } else {
            qdf_status = (((24 as i32)) as u32);
        }
    }
    return qdf_status;
}

// source line 4607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_sta_vdev_up_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_sta_vdev_up_send\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut status: u32 = 0 as u32;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id((*(vdev_mlme)).vdev);
    iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    (((*(vdev_mlme)).proto).sta).assoc_id = (*(iface)).aid;
    status = vdev_mgr_up_send(vdev_mlme);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev up cmd: vdev %d\0".as_ptr()) as *const u8), ((b"wma_sta_vdev_up_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        status = (((16 as i32)) as u32);
    } else {
        wma_set_vdev_mgmt_rate(wma, vdev_id);
        if (*(iface)).beacon_filter_enabled {
            wma_add_beacon_filter(((wma) as *mut core::ffi::c_void), (((&raw mut (*(iface)).beacon_filter)) as *mut beacon_filter_param));
        }
    }
    return (0 as u32);
}

// source line 4638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_hidden_ssid_restart_in_progress(mut iface: *mut wma_txrx_node) -> bool {
    if (!(!(iface).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ap_mlme_is_hidden_ssid_restart_in_progress((*(iface)).vdev);
}

// source line 4646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_channel_switch_in_progress(mut iface: *mut wma_txrx_node) -> bool {
    if (!(!(iface).is_null())) {
        return ((0 as i32)) != 0;
    }
    return mlme_is_chan_switch_in_progress((*(iface)).vdev);
}

// source line 4654
unsafe extern "C" fn wma_vdev_send_start_resp(mut wma: *mut t_wma_handle, mut add_bss_rsp: *mut add_bss_rsp) -> u32 {
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending add bss rsp to umac(vdev %d status %d)\0".as_ptr()) as *const u8), (((*(add_bss_rsp)).vdev_id) as i32), (*(add_bss_rsp)).status);
    lim_handle_add_bss_rsp((*(wma)).mac_context, add_bss_rsp);
    return (0 as u32);
}

// source line 4664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_sta_mlme_vdev_start_continue(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_sta_mlme_vdev_start_continue\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut assoc_type: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        return (((16 as i32)) as u32);
    }
    if mlme_is_chan_switch_in_progress((*(vdev_mlme)).vdev) {
        mlme_set_chan_switch_in_progress((*(vdev_mlme)).vdev, ((0 as i32)) != 0);
        lim_process_switch_channel_rsp((*(wma)).mac_context, ((data) as *mut vdev_start_response));
        return (0 as u32);
    }
    assoc_type = mlme_get_assoc_type((*(vdev_mlme)).vdev);
    match ((assoc_type) as i128) {
        0 | 1 => '__kf_sw_1: {
            lim_process_switch_channel_rsp((*(wma)).mac_context, ((data) as *mut vdev_start_response));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            lim_handle_add_bss_rsp((*(wma)).mac_context, ((data) as *mut add_bss_rsp));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: assoc_type %d is invalid\0".as_ptr()) as *const u8), ((b"wma_sta_mlme_vdev_start_continue\0".as_ptr()) as *const u8), assoc_type);
        },
    }
    return (0 as u32);
}

// source line 4695
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_ap_mlme_vdev_start_continue(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut status: u32 = (0 as u32);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    let mut vdev_id: u8 = 0 as u8;
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_ap_mlme_vdev_start_continue\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    if mlme_is_chan_switch_in_progress(vdev) {
        mlme_set_chan_switch_in_progress(vdev, ((0 as i32)) != 0);
        lim_process_switch_channel_rsp((*(wma)).mac_context, ((data) as *mut vdev_start_response));
    } else {
        if ap_mlme_is_hidden_ssid_restart_in_progress(vdev) {
            vdev_id = ((*(vdev)).vdev_objmgr).vdev_id;
            lim_process_mlm_update_hidden_ssid_rsp((*(wma)).mac_context, vdev_id);
            ap_mlme_set_hidden_ssid_restart_in_progress(vdev, ((0 as i32)) != 0);
        } else {
            status = wma_vdev_send_start_resp(wma, ((data) as *mut add_bss_rsp));
        }
    }
    return status;
}

// source line 4722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mlme_vdev_stop_continue(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    return __wma_handle_vdev_stop_rsp(((data) as *mut vdev_stop_response));
}

// source line 4729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_ap_mlme_vdev_down_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_ap_mlme_vdev_down_send\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    return wma_send_vdev_down(wma, ((data) as *mut del_bss_resp));
}

// source line 4741
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mlme_vdev_notify_down_complete(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut status: u32 = 0 as u32;
    let mut vdev_stop_type: u32 = 0 as u32;
    let mut resp: *mut del_bss_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut del_bss_resp);
    '__lbl_end: {
        resp = ((data) as *mut del_bss_resp);
        if (((((mlme_is_connection_fail((*(vdev_mlme)).vdev)) as i32)) != 0) || ((((mlme_get_vdev_start_failed((*(vdev_mlme)).vdev)) as i32)) != 0)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Vdev start req failed, no action required\0".as_ptr()) as *const u8));
            mlme_set_connection_fail((*(vdev_mlme)).vdev, ((0 as i32)) != 0);
            mlme_set_vdev_start_failed((*(vdev_mlme)).vdev, ((0 as i32)) != 0);
            return (0 as u32);
        }
        wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_mlme_vdev_notify_down_complete\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if (!(!(wma).is_null())) {
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        status = mlme_get_vdev_stop_type(((*((*(wma)).interfaces).wrapping_offset(((*(resp)).vdev_id) as isize))).vdev, (((&raw mut (vdev_stop_type))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev stop type for vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_mlme_vdev_notify_down_complete\0".as_ptr()) as *const u8), (((*(resp)).vdev_id) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        mlme_set_vdev_stop_type(((*((*(wma)).interfaces).wrapping_offset(((*(resp)).vdev_id) as isize))).vdev, (0 as u32));
        if ((vdev_stop_type) == ((((4174 as i32)) as u32))) {
            (*(resp)).status = (0 as u32);
            wma_send_msg_high_priority(wma, (((4175 as i32)) as u16), ((resp) as *mut core::ffi::c_void), (0 as u32));
            return (0 as u32);
        }
        if ((vdev_stop_type) == ((((4173 as i32)) as u32))) {
            lim_join_result_callback((*(wma)).mac_context, wlan_vdev_get_id((*(vdev_mlme)).vdev));
        } else {
            wma_send_del_bss_response(wma, resp);
            return (0 as u32);
        }
    } // label: end
    __qdf_mem_free(((resp) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 4800
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_ap_mlme_vdev_stop_start_send(mut vdev_mlme: *mut vdev_mlme_obj, mut r#type: u32, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut add_bss_rsp: *mut add_bss_rsp = ((data) as *mut add_bss_rsp);
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_ap_mlme_vdev_stop_start_send\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (wma_send_vdev_stop_to_fw(wma, (*(add_bss_rsp)).vdev_id)) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev stop for vdev id %d\0".as_ptr()) as *const u8), ((b"wma_ap_mlme_vdev_stop_start_send\0".as_ptr()) as *const u8), (((*(add_bss_rsp)).vdev_id) as i32));
    }
    wma_remove_bss_peer_on_failure(wma, (*(add_bss_rsp)).vdev_id);
    return wma_vdev_send_start_resp(wma, add_bss_rsp);
}

// source line 4821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mon_mlme_vdev_start_continue(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_mon_mlme_vdev_start_continue\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut info: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut interval: u8 = (((1 as i32)) as u8);
    let mut status: u32 = 0 as u32;
    let mut pdev: i32 = 0 as i32;
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    if mlme_is_chan_switch_in_progress((*(vdev_mlme)).vdev) {
        mlme_set_chan_switch_in_progress((*(vdev_mlme)).vdev, ((0 as i32)) != 0);
    }
    pdev = ((target_if_mc_cp_get_mac_id(vdev_mlme)) as i32);
    status = ((wma_cli_set_command(((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32), (30 as i32), (0 as u32), (2 as i32))) as u32);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to clear fw stats request = %d\0".as_ptr()) as *const u8), ((b"wma_mon_mlme_vdev_start_continue\0".as_ptr()) as *const u8), status);
    }
    (info).vdev_id = ((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as u32);
    (info).pdev_id = ((pdev) as u32);
    status = tgt_send_mc_cp_stats_req(wlan_vdev_get_psoc((*(vdev_mlme)).vdev), (((1 as i32)) as u32), (((&raw mut (info))) as *mut request_info));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send fw stats request = %d\0".as_ptr()) as *const u8), ((b"wma_mon_mlme_vdev_start_continue\0".as_ptr()) as *const u8), status);
    }
    status = ((wma_cli_set2_command(((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as i32), (30 as i32), ((((((interval) as i32)).wrapping_mul((2000 as i32)))) as u32), ((pdev) as u32), (2 as i32))) as u32);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send fw stats request = %d\0".as_ptr()) as *const u8), ((b"wma_mon_mlme_vdev_start_continue\0".as_ptr()) as *const u8), status);
    }
    lim_process_switch_channel_rsp((*(wma)).mac_context, ((data) as *mut vdev_start_response));
    return (0 as u32);
}

// source line 4882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mon_mlme_vdev_up_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_mon_mlme_vdev_up_send\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut status: u32 = 0 as u32;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id((*(vdev_mlme)).vdev);
    iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    (((*(vdev_mlme)).proto).sta).assoc_id = (0 as u16);
    status = vdev_mgr_up_send(vdev_mlme);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev up cmd: vdev %d\0".as_ptr()) as *const u8), ((b"wma_mon_mlme_vdev_up_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    return status;
}

// source line 4904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mon_mlme_vdev_stop_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_mon_mlme_vdev_stop_send\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut status: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id((*(vdev_mlme)).vdev);
    status = wma_send_vdev_stop_to_fw(wma, vdev_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev stop cmd: vdev %d\0".as_ptr()) as *const u8), ((b"wma_mon_mlme_vdev_stop_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_vdev_mlme_sm_deliver_evt((*(vdev_mlme)).vdev, (((26 as i32)) as u32), (0 as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return status;
}

// source line 4929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mon_mlme_vdev_down_send(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_mon_mlme_vdev_down_send\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut status: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id((*(vdev_mlme)).vdev);
    status = wma_send_vdev_down_to_fw(wma, vdev_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev down cmd: vdev %d\0".as_ptr()) as *const u8), ((b"wma_mon_mlme_vdev_down_send\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_vdev_mlme_sm_deliver_evt((*(vdev_mlme)).vdev, (((27 as i32)) as u32), (0 as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return status;
}

// source line 4954
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_mon_mlme_vdev_stop_resp(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut qdf_status: u32 = (0 as u32);
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    (sme_msg).r#type = (((5303 as i32)) as u16);
    (sme_msg).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (sme_msg).bodyval = ((wlan_vdev_get_id((*(vdev_mlme)).vdev)) as u32);
    qdf_status = scheduler_post_message_debug((((54 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (4965 as i32), ((b"wma_mon_mlme_vdev_stop_resp\0".as_ptr()) as *const u8));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to post set vdev stop response\0".as_ptr()) as *const u8), ((b"wma_mon_mlme_vdev_stop_resp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 5092
unsafe extern "C" fn wma_send_cold_boot_cal_data(mut data: *mut u8, mut event: *mut wmi_cold_boot_cal_data_fixed_param) -> u32 {
    let mut log_ptr: *mut host_log_cold_boot_cal_data_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut host_log_cold_boot_cal_data_type);
    {
        log_ptr = ((__qdf_mem_malloc((2072u64), ((b"wma_send_cold_boot_cal_data\0".as_ptr()) as *const u8), (((5099 as i32)) as u32))) as *mut host_log_cold_boot_cal_data_type);
        if !(log_ptr).is_null() {
            host_diag_log_set_code(((log_ptr) as *mut core::ffi::c_void), (((6680 as i32)) as u16));
            host_diag_log_set_length(((log_ptr) as *mut core::ffi::c_void), (((2072u64)) as u16));
        }
    }
    if (!(!(log_ptr).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(log_ptr)).version = (((1 as i32)) as u32);
    (*(log_ptr)).cb_cal_data_len = (*(event)).data_len;
    (*(log_ptr)).flags = (*(event)).flags;
    qdf_mem_copy((((((&raw mut (*(log_ptr)).cb_cal_data)) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), (*(log_ptr)).cb_cal_data_len);
    {
        if !(log_ptr).is_null() {
            host_diag_log_submit(((log_ptr) as *mut core::ffi::c_void));
            __qdf_mem_free(((log_ptr) as *mut core::ffi::c_void));
        }
    }
    return (0 as u32);
}

// source line 5121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_cold_boot_cal_event_handler(mut wma_ctx: *mut core::ffi::c_void, mut event_buff: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_PDEV_COLD_BOOT_CAL_DATA_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PDEV_COLD_BOOT_CAL_DATA_EVENTID_param_tlvs);
    let mut event: *mut wmi_cold_boot_cal_data_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_cold_boot_cal_data_fixed_param);
    let mut status: u32 = 0 as u32;
    let mut wma_handle: *mut t_wma_handle = ((wma_ctx) as *mut t_wma_handle);
    if (__wma_validate_handle(wma_handle, ((b"wma_cold_boot_cal_event_handler\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((event_buff) as *mut WMI_PDEV_COLD_BOOT_CAL_DATA_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Cold Boot Cal Event\0".as_ptr()) as *const u8), ((b"wma_cold_boot_cal_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event = (*(param_buf)).fixed_param;
    if (((((*(event)).data_len) > ((*(param_buf)).num_data))) || ((((*(param_buf)).num_data) > ((((2048 as i32)) as u32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Excess data_len:%d, num_data:%d\0".as_ptr()) as *const u8), ((b"wma_cold_boot_cal_event_handler\0".as_ptr()) as *const u8), (*(event)).data_len, (*(param_buf)).num_data);
        return ((22 as i32)).wrapping_neg();
    }
    status = wma_send_cold_boot_cal_data((*(param_buf)).data, event);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cold Boot Cal Diag log not sent\0".as_ptr()) as *const u8), ((b"wma_cold_boot_cal_event_handler\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_latency_level_event_handler(mut wma_ctx: *mut core::ffi::c_void, mut event_buff: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_VDEV_LATENCY_LEVEL_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_LATENCY_LEVEL_EVENTID_param_tlvs);
    let mut pmac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_latency_level_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut event: *mut wmi_vdev_latency_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_latency_event_fixed_param);
    let mut event_data: latency_level_data = core::mem::zeroed::<latency_level_data>();
    let mut multi_client_ll_support: bool = false;
    let mut multi_client_ll_caps: bool = false;
    if (!(!(pmac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL mac handle\0".as_ptr()) as *const u8), ((b"wma_latency_level_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    multi_client_ll_support = ((*((*(pmac)).mlme_cfg)).wlm_config).multi_client_ll_support;
    multi_client_ll_caps = wlan_mlme_get_wlm_multi_client_ll_caps((*(pmac)).psoc);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"multi client ll INI:%d, caps:%d\0".as_ptr()) as *const u8), ((multi_client_ll_support) as i32), ((multi_client_ll_caps) as i32));
    if (((!(multi_client_ll_support))) || ((!(multi_client_ll_caps)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(pmac)).sme).latency_level_event_handler_cb).is_some())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: latency level data handler cb is not registered\0".as_ptr()) as *const u8), ((b"wma_latency_level_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((event_buff) as *mut WMI_VDEV_LATENCY_LEVEL_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid latency level data Event\0".as_ptr()) as *const u8), ((b"wma_latency_level_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event = (*(param_buf)).fixed_param;
    if (!(!(event).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fixed param in latency data Event\0".as_ptr()) as *const u8), ((b"wma_latency_level_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (event_data).vdev_id = (((*(event)).vdev_id) as u8);
    (event_data).latency_level = (*(event)).latency_level;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"received event latency level :%d, vdev_id:%d\0".as_ptr()) as *const u8), (*(event)).latency_level, (*(event)).vdev_id);
    ((((*(pmac)).sme).latency_level_event_handler_cb).unwrap_unchecked())((((((&raw mut (event_data))) as *mut latency_level_data)) as *const latency_level_data), (((*(event)).vdev_id) as u8));
    return (0 as i32);
}

// source line 5212
unsafe extern "C" fn wma_oem_smem_event_handler(mut wma: *mut t_wma_handle, mut pmac: *mut mac_context, mut oem_event_data: *mut oem_data) -> i32 {
    if (!((*(cfg_psoc_get_values((*(wma)).psoc))).__CFG_ENABLE_SMEM_MAILBOX_internal)) {
        {
        }
        return (16 as i32);
    }
    if ((pmo_get_wow_suspend_type((*(wma)).psoc)) == ((0 as u32))) {
        if (((*(pmac)).sme).oem_data_smem_event_handler_cb).is_some() {
            ((((*(pmac)).sme).oem_data_smem_event_handler_cb).unwrap_unchecked())(((oem_event_data) as *const oem_data));
        }
    } else {
        if (((*(pmac)).sme).oem_data_async_event_handler_cb).is_some() {
            ((((*(pmac)).sme).oem_data_async_event_handler_cb).unwrap_unchecked())(((oem_event_data) as *const oem_data));
        }
    }
    return (0 as i32);
}

// source line 5244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_oem_event_handler(mut wma_ctx: *mut core::ffi::c_void, mut event_buff: *mut u8, mut len: u32) -> i32 {
    let mut param_buf: *mut WMI_OEM_DATA_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_OEM_DATA_EVENTID_param_tlvs);
    let mut pmac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_oem_event_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut event: *mut wmi_oem_data_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_oem_data_event_fixed_param);
    let mut oem_event_data: oem_data = core::mem::zeroed::<oem_data>();
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_oem_event_handler\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL wma handle\0".as_ptr()) as *const u8), ((b"wma_oem_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(pmac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL mac handle\0".as_ptr()) as *const u8), ((b"wma_oem_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((event_buff) as *mut WMI_OEM_DATA_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid oem data Event\0".as_ptr()) as *const u8), ((b"wma_oem_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event = (*(param_buf)).fixed_param;
    if (!(!(event).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid fixed param in oem data Event\0".as_ptr()) as *const u8), ((b"wma_oem_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(event)).data_len) > ((*(param_buf)).num_data)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid data len %d num_data %d\0".as_ptr()) as *const u8), ((b"wma_oem_event_handler\0".as_ptr()) as *const u8), (*(event)).data_len, (*(param_buf)).num_data);
        return ((22 as i32)).wrapping_neg();
    }
    (oem_event_data).data_len = (((*(event)).data_len) as u64);
    (oem_event_data).data = (*(param_buf)).data;
    if ((*(param_buf)).num_file_name) != 0 {
        (oem_event_data).file_name = (*(param_buf)).file_name;
        (oem_event_data).file_name_len = (*(param_buf)).num_file_name;
    }
    if (((*(event)).event_cause) == ((0 as u32))) {
        if (((*(pmac)).sme).oem_data_event_handler_cb).is_some() {
            ((((*(pmac)).sme).oem_data_event_handler_cb).unwrap_unchecked())((((((&raw mut (oem_event_data))) as *mut oem_data)) as *const oem_data), ((*(pmac)).sme).oem_data_vdev_id);
        } else {
            if (((*(pmac)).sme).oem_data_async_event_handler_cb).is_some() {
                ((((*(pmac)).sme).oem_data_async_event_handler_cb).unwrap_unchecked())((((((&raw mut (oem_event_data))) as *mut oem_data)) as *const oem_data));
            }
        }
    } else {
        if (((*(event)).event_cause) == ((((1 as i32)) as u32))) {
            if (((*(pmac)).sme).oem_data_event_handler_cb).is_some() {
                ((((*(pmac)).sme).oem_data_event_handler_cb).unwrap_unchecked())((((((&raw mut (oem_event_data))) as *mut oem_data)) as *const oem_data), ((*(pmac)).sme).oem_data_vdev_id);
            }
        } else {
            if (((*(event)).event_cause) == ((((2 as i32)) as u32))) {
                if (((*(pmac)).sme).oem_data_async_event_handler_cb).is_some() {
                    ((((*(pmac)).sme).oem_data_async_event_handler_cb).unwrap_unchecked())((((((&raw mut (oem_event_data))) as *mut oem_data)) as *const oem_data));
                }
            } else {
                if (((*(event)).event_cause) == ((((3 as i32)) as u32))) {
                    if (wma_oem_smem_event_handler(wma, pmac, (((&raw mut (oem_event_data))) as *mut oem_data))) != 0 {
                        return (16 as i32);
                    }
                } else {
                    return (16 as i32);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 5321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_orig_eht_ch_width() -> u32 {
    let mut eht_cap: sDot11fIEeht_cap = core::mem::zeroed::<sDot11fIEeht_cap>();
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut status: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_vht_ch_width: {
        wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_get_orig_eht_ch_width\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if core::hint::unlikely((!(!(wma).is_null()))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma handle is NULL\0".as_ptr()) as *const u8), ((b"wma_get_orig_eht_ch_width\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            break '__lbl_vht_ch_width;
        }
        status = mlme_cfg_get_orig_eht_caps((*(wma)).psoc, (((&raw mut (eht_cap))) as *mut sDot11fIEeht_cap));
        if (((0 as u32)) != (status)) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get eht caps\0".as_ptr()) as *const u8), ((b"wma_get_orig_eht_ch_width\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            break '__lbl_vht_ch_width;
        }
        if (sDot11fIEeht_cap::__bf_get_support_320mhz_6ghz((((&raw mut (eht_cap))) as *const sDot11fIEeht_cap))) != 0 {
            return (((4 as i32)) as u32);
        }
    } // label: vht_ch_width
    return wma_get_vht_ch_width();
    0 as u32
}

// source line 5346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_eht_ch_width() -> u32 {
    let mut eht_cap: sDot11fIEeht_cap = core::mem::zeroed::<sDot11fIEeht_cap>();
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_vht_ch_width: {
        wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_get_eht_ch_width\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if core::hint::unlikely((!(!(wma).is_null()))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma handle is NULL\0".as_ptr()) as *const u8), ((b"wma_get_eht_ch_width\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            break '__lbl_vht_ch_width;
        }
        if (((0 as u32)) != (mlme_cfg_get_eht_caps((*(wma)).psoc, (((&raw mut (eht_cap))) as *mut sDot11fIEeht_cap)))) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get eht caps\0".as_ptr()) as *const u8), ((b"wma_get_eht_ch_width\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            break '__lbl_vht_ch_width;
        }
        if (sDot11fIEeht_cap::__bf_get_support_320mhz_6ghz((((&raw mut (eht_cap))) as *const sDot11fIEeht_cap))) != 0 {
            return (((4 as i32)) as u32);
        }
    } // label: vht_ch_width
    return wma_get_vht_ch_width();
    0 as u32
}

// source line 5370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_reduce_pwr_scan_mode(mut pdev_id: u32, mut param_val: u32) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_send_reduce_pwr_scan_mode\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut pparam: pdev_params = { let mut __init: pdev_params = core::mem::zeroed();
__init.param_id = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        return (((16 as i32)) as u32);
    }
    (pparam).param_id = (((243 as i32)) as u32);
    (pparam).param_value = param_val;
    status = wmi_unified_pdev_param_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (pparam))) as *mut pdev_params), ((pdev_id) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to send reduce power scan mode\0".as_ptr()) as *const u8), ((b"wma_send_reduce_pwr_scan_mode\0".as_ptr()) as *const u8));
    }
    return status;
}

