// ===========================================================================
// LAYER 1: Module Core Logic — wma_eht
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_eht.c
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
    pub static eht_mcs_nss1: [index_eht_data_rate_type; 14] = unsafe { { let mut __init: [index_eht_data_rate_type; 14] = core::mem::zeroed();
__init[0].beacon_rate_index = (0 as u8);
__init[0].supported_eht20_rate[0][0] = (((86 as i32)) as u16);
__init[0].supported_eht20_rate[0][1] = (((81 as i32)) as u16);
__init[0].supported_eht20_rate[0][2] = (((73 as i32)) as u16);
__init[0].supported_eht20_rate[1][0] = (0 as u16);
__init[0].supported_eht40_rate[0][0] = (((172 as i32)) as u16);
__init[0].supported_eht40_rate[0][1] = (((163 as i32)) as u16);
__init[0].supported_eht40_rate[0][2] = (((146 as i32)) as u16);
__init[0].supported_eht40_rate[1][0] = (0 as u16);
__init[0].supported_eht80_rate[0][0] = (((360 as i32)) as u16);
__init[0].supported_eht80_rate[0][1] = (((340 as i32)) as u16);
__init[0].supported_eht80_rate[0][2] = (((306 as i32)) as u16);
__init[0].supported_eht80_rate[1][0] = (0 as u16);
__init[0].supported_eht160_rate[0][0] = (((721 as i32)) as u16);
__init[0].supported_eht160_rate[0][1] = (((681 as i32)) as u16);
__init[0].supported_eht160_rate[0][2] = (((613 as i32)) as u16);
__init[0].supported_eht160_rate[1][0] = (0 as u16);
__init[0].supported_eht320_rate[0][0] = (((1441 as i32)) as u16);
__init[0].supported_eht320_rate[0][1] = (((1361 as i32)) as u16);
__init[0].supported_eht320_rate[0][2] = (((1225 as i32)) as u16);
__init[0].supported_eht320_rate[1][0] = (0 as u16);
__init[1].beacon_rate_index = (((1 as i32)) as u8);
__init[1].supported_eht20_rate[0][0] = (((172 as i32)) as u16);
__init[1].supported_eht20_rate[0][1] = (((163 as i32)) as u16);
__init[1].supported_eht20_rate[0][2] = (((146 as i32)) as u16);
__init[1].supported_eht20_rate[1][0] = (0 as u16);
__init[1].supported_eht40_rate[0][0] = (((344 as i32)) as u16);
__init[1].supported_eht40_rate[0][1] = (((325 as i32)) as u16);
__init[1].supported_eht40_rate[0][2] = (((293 as i32)) as u16);
__init[1].supported_eht40_rate[1][0] = (0 as u16);
__init[1].supported_eht80_rate[0][0] = (((721 as i32)) as u16);
__init[1].supported_eht80_rate[0][1] = (((681 as i32)) as u16);
__init[1].supported_eht80_rate[0][2] = (((613 as i32)) as u16);
__init[1].supported_eht80_rate[1][0] = (0 as u16);
__init[1].supported_eht160_rate[0][0] = (((1441 as i32)) as u16);
__init[1].supported_eht160_rate[0][1] = (((1361 as i32)) as u16);
__init[1].supported_eht160_rate[0][2] = (((1225 as i32)) as u16);
__init[1].supported_eht160_rate[1][0] = (0 as u16);
__init[1].supported_eht320_rate[0][0] = (((2882 as i32)) as u16);
__init[1].supported_eht320_rate[0][1] = (((2722 as i32)) as u16);
__init[1].supported_eht320_rate[0][2] = (((2450 as i32)) as u16);
__init[1].supported_eht320_rate[1][0] = (0 as u16);
__init[2].beacon_rate_index = (((2 as i32)) as u8);
__init[2].supported_eht20_rate[0][0] = (((258 as i32)) as u16);
__init[2].supported_eht20_rate[0][1] = (((244 as i32)) as u16);
__init[2].supported_eht20_rate[0][2] = (((219 as i32)) as u16);
__init[2].supported_eht20_rate[1][0] = (0 as u16);
__init[2].supported_eht40_rate[0][0] = (((516 as i32)) as u16);
__init[2].supported_eht40_rate[0][1] = (((488 as i32)) as u16);
__init[2].supported_eht40_rate[0][2] = (((439 as i32)) as u16);
__init[2].supported_eht40_rate[1][0] = (0 as u16);
__init[2].supported_eht80_rate[0][0] = (((1081 as i32)) as u16);
__init[2].supported_eht80_rate[0][1] = (((1021 as i32)) as u16);
__init[2].supported_eht80_rate[0][2] = (((919 as i32)) as u16);
__init[2].supported_eht80_rate[1][0] = (0 as u16);
__init[2].supported_eht160_rate[0][0] = (((2162 as i32)) as u16);
__init[2].supported_eht160_rate[0][1] = (((2042 as i32)) as u16);
__init[2].supported_eht160_rate[0][2] = (((1838 as i32)) as u16);
__init[2].supported_eht160_rate[1][0] = (0 as u16);
__init[2].supported_eht320_rate[0][0] = (((4324 as i32)) as u16);
__init[2].supported_eht320_rate[0][1] = (((4083 as i32)) as u16);
__init[2].supported_eht320_rate[0][2] = (((3675 as i32)) as u16);
__init[2].supported_eht320_rate[1][0] = (0 as u16);
__init[3].beacon_rate_index = (((3 as i32)) as u8);
__init[3].supported_eht20_rate[0][0] = (((344 as i32)) as u16);
__init[3].supported_eht20_rate[0][1] = (((325 as i32)) as u16);
__init[3].supported_eht20_rate[0][2] = (((293 as i32)) as u16);
__init[3].supported_eht20_rate[1][0] = (0 as u16);
__init[3].supported_eht40_rate[0][0] = (((688 as i32)) as u16);
__init[3].supported_eht40_rate[0][1] = (((650 as i32)) as u16);
__init[3].supported_eht40_rate[0][2] = (((585 as i32)) as u16);
__init[3].supported_eht40_rate[1][0] = (0 as u16);
__init[3].supported_eht80_rate[0][0] = (((1441 as i32)) as u16);
__init[3].supported_eht80_rate[0][1] = (((1361 as i32)) as u16);
__init[3].supported_eht80_rate[0][2] = (((1225 as i32)) as u16);
__init[3].supported_eht80_rate[1][0] = (0 as u16);
__init[3].supported_eht160_rate[0][0] = (((2882 as i32)) as u16);
__init[3].supported_eht160_rate[0][1] = (((2722 as i32)) as u16);
__init[3].supported_eht160_rate[0][2] = (((2450 as i32)) as u16);
__init[3].supported_eht160_rate[1][0] = (0 as u16);
__init[3].supported_eht320_rate[0][0] = (((5765 as i32)) as u16);
__init[3].supported_eht320_rate[0][1] = (((5444 as i32)) as u16);
__init[3].supported_eht320_rate[0][2] = (((4900 as i32)) as u16);
__init[3].supported_eht320_rate[1][0] = (0 as u16);
__init[4].beacon_rate_index = (((4 as i32)) as u8);
__init[4].supported_eht20_rate[0][0] = (((516 as i32)) as u16);
__init[4].supported_eht20_rate[0][1] = (((488 as i32)) as u16);
__init[4].supported_eht20_rate[0][2] = (((439 as i32)) as u16);
__init[4].supported_eht20_rate[1][0] = (0 as u16);
__init[4].supported_eht40_rate[0][0] = (((1032 as i32)) as u16);
__init[4].supported_eht40_rate[0][1] = (((975 as i32)) as u16);
__init[4].supported_eht40_rate[0][2] = (((878 as i32)) as u16);
__init[4].supported_eht40_rate[1][0] = (0 as u16);
__init[4].supported_eht80_rate[0][0] = (((2162 as i32)) as u16);
__init[4].supported_eht80_rate[0][1] = (((2042 as i32)) as u16);
__init[4].supported_eht80_rate[0][2] = (((1838 as i32)) as u16);
__init[4].supported_eht80_rate[1][0] = (0 as u16);
__init[4].supported_eht160_rate[0][0] = (((4324 as i32)) as u16);
__init[4].supported_eht160_rate[0][1] = (((4083 as i32)) as u16);
__init[4].supported_eht160_rate[0][2] = (((3675 as i32)) as u16);
__init[4].supported_eht160_rate[1][0] = (0 as u16);
__init[4].supported_eht320_rate[0][0] = (((8647 as i32)) as u16);
__init[4].supported_eht320_rate[0][1] = (((8167 as i32)) as u16);
__init[4].supported_eht320_rate[0][2] = (((7350 as i32)) as u16);
__init[4].supported_eht320_rate[1][0] = (0 as u16);
__init[5].beacon_rate_index = (((5 as i32)) as u8);
__init[5].supported_eht20_rate[0][0] = (((688 as i32)) as u16);
__init[5].supported_eht20_rate[0][1] = (((650 as i32)) as u16);
__init[5].supported_eht20_rate[0][2] = (((585 as i32)) as u16);
__init[5].supported_eht20_rate[1][0] = (0 as u16);
__init[5].supported_eht40_rate[0][0] = (((1376 as i32)) as u16);
__init[5].supported_eht40_rate[0][1] = (((1300 as i32)) as u16);
__init[5].supported_eht40_rate[0][2] = (((1170 as i32)) as u16);
__init[5].supported_eht40_rate[1][0] = (0 as u16);
__init[5].supported_eht80_rate[0][0] = (((2882 as i32)) as u16);
__init[5].supported_eht80_rate[0][1] = (((2722 as i32)) as u16);
__init[5].supported_eht80_rate[0][2] = (((2450 as i32)) as u16);
__init[5].supported_eht80_rate[1][0] = (0 as u16);
__init[5].supported_eht160_rate[0][0] = (((5765 as i32)) as u16);
__init[5].supported_eht160_rate[0][1] = (((5444 as i32)) as u16);
__init[5].supported_eht160_rate[0][2] = (((4900 as i32)) as u16);
__init[5].supported_eht160_rate[1][0] = (0 as u16);
__init[5].supported_eht320_rate[0][0] = (((11529 as i32)) as u16);
__init[5].supported_eht320_rate[0][1] = (((10889 as i32)) as u16);
__init[5].supported_eht320_rate[0][2] = (((9800 as i32)) as u16);
__init[5].supported_eht320_rate[1][0] = (0 as u16);
__init[6].beacon_rate_index = (((6 as i32)) as u8);
__init[6].supported_eht20_rate[0][0] = (((774 as i32)) as u16);
__init[6].supported_eht20_rate[0][1] = (((731 as i32)) as u16);
__init[6].supported_eht20_rate[0][2] = (((658 as i32)) as u16);
__init[6].supported_eht20_rate[1][0] = (0 as u16);
__init[6].supported_eht40_rate[0][0] = (((1549 as i32)) as u16);
__init[6].supported_eht40_rate[0][1] = (((1463 as i32)) as u16);
__init[6].supported_eht40_rate[0][2] = (((1316 as i32)) as u16);
__init[6].supported_eht40_rate[1][0] = (0 as u16);
__init[6].supported_eht80_rate[0][0] = (((3243 as i32)) as u16);
__init[6].supported_eht80_rate[0][1] = (((3063 as i32)) as u16);
__init[6].supported_eht80_rate[0][2] = (((2756 as i32)) as u16);
__init[6].supported_eht80_rate[1][0] = (0 as u16);
__init[6].supported_eht160_rate[0][0] = (((6485 as i32)) as u16);
__init[6].supported_eht160_rate[0][1] = (((6125 as i32)) as u16);
__init[6].supported_eht160_rate[0][2] = (((5513 as i32)) as u16);
__init[6].supported_eht160_rate[1][0] = (0 as u16);
__init[6].supported_eht320_rate[0][0] = (((12971 as i32)) as u16);
__init[6].supported_eht320_rate[0][1] = (((12250 as i32)) as u16);
__init[6].supported_eht320_rate[0][2] = (((11025 as i32)) as u16);
__init[6].supported_eht320_rate[1][0] = (0 as u16);
__init[7].beacon_rate_index = (((7 as i32)) as u8);
__init[7].supported_eht20_rate[0][0] = (((860 as i32)) as u16);
__init[7].supported_eht20_rate[0][1] = (((813 as i32)) as u16);
__init[7].supported_eht20_rate[0][2] = (((731 as i32)) as u16);
__init[7].supported_eht20_rate[1][0] = (0 as u16);
__init[7].supported_eht40_rate[0][0] = (((1721 as i32)) as u16);
__init[7].supported_eht40_rate[0][1] = (((1625 as i32)) as u16);
__init[7].supported_eht40_rate[0][2] = (((1463 as i32)) as u16);
__init[7].supported_eht40_rate[1][0] = (0 as u16);
__init[7].supported_eht80_rate[0][0] = (((3603 as i32)) as u16);
__init[7].supported_eht80_rate[0][1] = (((3403 as i32)) as u16);
__init[7].supported_eht80_rate[0][2] = (((3063 as i32)) as u16);
__init[7].supported_eht80_rate[1][0] = (0 as u16);
__init[7].supported_eht160_rate[0][0] = (((7206 as i32)) as u16);
__init[7].supported_eht160_rate[0][1] = (((6806 as i32)) as u16);
__init[7].supported_eht160_rate[0][2] = (((6125 as i32)) as u16);
__init[7].supported_eht160_rate[1][0] = (0 as u16);
__init[7].supported_eht320_rate[0][0] = (((14412 as i32)) as u16);
__init[7].supported_eht320_rate[0][1] = (((13611 as i32)) as u16);
__init[7].supported_eht320_rate[0][2] = (((12250 as i32)) as u16);
__init[7].supported_eht320_rate[1][0] = (0 as u16);
__init[8].beacon_rate_index = (((8 as i32)) as u8);
__init[8].supported_eht20_rate[0][0] = (((1032 as i32)) as u16);
__init[8].supported_eht20_rate[0][1] = (((975 as i32)) as u16);
__init[8].supported_eht20_rate[0][2] = (((878 as i32)) as u16);
__init[8].supported_eht20_rate[1][0] = (0 as u16);
__init[8].supported_eht40_rate[0][0] = (((2065 as i32)) as u16);
__init[8].supported_eht40_rate[0][1] = (((1950 as i32)) as u16);
__init[8].supported_eht40_rate[0][2] = (((1755 as i32)) as u16);
__init[8].supported_eht40_rate[1][0] = (0 as u16);
__init[8].supported_eht80_rate[0][0] = (((4324 as i32)) as u16);
__init[8].supported_eht80_rate[0][1] = (((4083 as i32)) as u16);
__init[8].supported_eht80_rate[0][2] = (((3675 as i32)) as u16);
__init[8].supported_eht80_rate[1][0] = (0 as u16);
__init[8].supported_eht160_rate[0][0] = (((8647 as i32)) as u16);
__init[8].supported_eht160_rate[0][1] = (((8167 as i32)) as u16);
__init[8].supported_eht160_rate[0][2] = (((7350 as i32)) as u16);
__init[8].supported_eht160_rate[1][0] = (0 as u16);
__init[8].supported_eht320_rate[0][0] = (((17294 as i32)) as u16);
__init[8].supported_eht320_rate[0][1] = (((16333 as i32)) as u16);
__init[8].supported_eht320_rate[0][2] = (((14700 as i32)) as u16);
__init[8].supported_eht320_rate[1][0] = (0 as u16);
__init[9].beacon_rate_index = (((9 as i32)) as u8);
__init[9].supported_eht20_rate[0][0] = (((1147 as i32)) as u16);
__init[9].supported_eht20_rate[0][1] = (((1083 as i32)) as u16);
__init[9].supported_eht20_rate[0][2] = (((975 as i32)) as u16);
__init[9].supported_eht20_rate[1][0] = (0 as u16);
__init[9].supported_eht40_rate[0][0] = (((2294 as i32)) as u16);
__init[9].supported_eht40_rate[0][1] = (((2167 as i32)) as u16);
__init[9].supported_eht40_rate[0][2] = (((1950 as i32)) as u16);
__init[9].supported_eht40_rate[1][0] = (0 as u16);
__init[9].supported_eht80_rate[0][0] = (((4804 as i32)) as u16);
__init[9].supported_eht80_rate[0][1] = (((4537 as i32)) as u16);
__init[9].supported_eht80_rate[0][2] = (((4083 as i32)) as u16);
__init[9].supported_eht80_rate[1][0] = (0 as u16);
__init[9].supported_eht160_rate[0][0] = (((9608 as i32)) as u16);
__init[9].supported_eht160_rate[0][1] = (((9074 as i32)) as u16);
__init[9].supported_eht160_rate[0][2] = (((8167 as i32)) as u16);
__init[9].supported_eht160_rate[1][0] = (0 as u16);
__init[9].supported_eht320_rate[0][0] = (((19216 as i32)) as u16);
__init[9].supported_eht320_rate[0][1] = (((18148 as i32)) as u16);
__init[9].supported_eht320_rate[0][2] = (((16333 as i32)) as u16);
__init[9].supported_eht320_rate[1][0] = (0 as u16);
__init[10].beacon_rate_index = (((10 as i32)) as u8);
__init[10].supported_eht20_rate[0][0] = (((1290 as i32)) as u16);
__init[10].supported_eht20_rate[0][1] = (((1219 as i32)) as u16);
__init[10].supported_eht20_rate[0][2] = (((1097 as i32)) as u16);
__init[10].supported_eht20_rate[1][0] = (0 as u16);
__init[10].supported_eht40_rate[0][0] = (((2581 as i32)) as u16);
__init[10].supported_eht40_rate[0][1] = (((2438 as i32)) as u16);
__init[10].supported_eht40_rate[0][2] = (((2194 as i32)) as u16);
__init[10].supported_eht40_rate[1][0] = (0 as u16);
__init[10].supported_eht80_rate[0][0] = (((5404 as i32)) as u16);
__init[10].supported_eht80_rate[0][1] = (((5104 as i32)) as u16);
__init[10].supported_eht80_rate[0][2] = (((4594 as i32)) as u16);
__init[10].supported_eht80_rate[1][0] = (0 as u16);
__init[10].supported_eht160_rate[0][0] = (((10809 as i32)) as u16);
__init[10].supported_eht160_rate[0][1] = (((10208 as i32)) as u16);
__init[10].supported_eht160_rate[0][2] = (((9188 as i32)) as u16);
__init[10].supported_eht160_rate[1][0] = (0 as u16);
__init[10].supported_eht320_rate[0][0] = (((21618 as i32)) as u16);
__init[10].supported_eht320_rate[0][1] = (((20417 as i32)) as u16);
__init[10].supported_eht320_rate[0][2] = (((18375 as i32)) as u16);
__init[10].supported_eht320_rate[1][0] = (0 as u16);
__init[11].beacon_rate_index = (((11 as i32)) as u8);
__init[11].supported_eht20_rate[0][0] = (((1434 as i32)) as u16);
__init[11].supported_eht20_rate[0][1] = (((1354 as i32)) as u16);
__init[11].supported_eht20_rate[0][2] = (((1219 as i32)) as u16);
__init[11].supported_eht20_rate[1][0] = (0 as u16);
__init[11].supported_eht40_rate[0][0] = (((2868 as i32)) as u16);
__init[11].supported_eht40_rate[0][1] = (((2708 as i32)) as u16);
__init[11].supported_eht40_rate[0][2] = (((2438 as i32)) as u16);
__init[11].supported_eht40_rate[1][0] = (0 as u16);
__init[11].supported_eht80_rate[0][0] = (((6005 as i32)) as u16);
__init[11].supported_eht80_rate[0][1] = (((5671 as i32)) as u16);
__init[11].supported_eht80_rate[0][2] = (((5104 as i32)) as u16);
__init[11].supported_eht80_rate[1][0] = (0 as u16);
__init[11].supported_eht160_rate[0][0] = (((12010 as i32)) as u16);
__init[11].supported_eht160_rate[0][1] = (((11342 as i32)) as u16);
__init[11].supported_eht160_rate[0][2] = (((10208 as i32)) as u16);
__init[11].supported_eht160_rate[1][0] = (0 as u16);
__init[11].supported_eht320_rate[0][0] = (((24020 as i32)) as u16);
__init[11].supported_eht320_rate[0][1] = (((22685 as i32)) as u16);
__init[11].supported_eht320_rate[0][2] = (((20417 as i32)) as u16);
__init[11].supported_eht320_rate[1][0] = (0 as u16);
__init[12].beacon_rate_index = (((12 as i32)) as u8);
__init[12].supported_eht20_rate[0][0] = (((1549 as i32)) as u16);
__init[12].supported_eht20_rate[0][1] = (((1463 as i32)) as u16);
__init[12].supported_eht20_rate[0][2] = (((1316 as i32)) as u16);
__init[12].supported_eht20_rate[1][0] = (0 as u16);
__init[12].supported_eht40_rate[0][0] = (((3097 as i32)) as u16);
__init[12].supported_eht40_rate[0][1] = (((2925 as i32)) as u16);
__init[12].supported_eht40_rate[0][2] = (((2633 as i32)) as u16);
__init[12].supported_eht40_rate[1][0] = (0 as u16);
__init[12].supported_eht80_rate[0][0] = (((6485 as i32)) as u16);
__init[12].supported_eht80_rate[0][1] = (((6125 as i32)) as u16);
__init[12].supported_eht80_rate[0][2] = (((5513 as i32)) as u16);
__init[12].supported_eht80_rate[1][0] = (0 as u16);
__init[12].supported_eht160_rate[0][0] = (((12971 as i32)) as u16);
__init[12].supported_eht160_rate[0][1] = (((12250 as i32)) as u16);
__init[12].supported_eht160_rate[0][2] = (((11025 as i32)) as u16);
__init[12].supported_eht160_rate[1][0] = (0 as u16);
__init[12].supported_eht320_rate[0][0] = (((25941 as i32)) as u16);
__init[12].supported_eht320_rate[0][1] = (((24500 as i32)) as u16);
__init[12].supported_eht320_rate[0][2] = (((22050 as i32)) as u16);
__init[12].supported_eht320_rate[1][0] = (0 as u16);
__init[13].beacon_rate_index = (((13 as i32)) as u8);
__init[13].supported_eht20_rate[0][0] = (((1721 as i32)) as u16);
__init[13].supported_eht20_rate[0][1] = (((1625 as i32)) as u16);
__init[13].supported_eht20_rate[0][2] = (((1463 as i32)) as u16);
__init[13].supported_eht20_rate[1][0] = (0 as u16);
__init[13].supported_eht40_rate[0][0] = (((3441 as i32)) as u16);
__init[13].supported_eht40_rate[0][1] = (((3250 as i32)) as u16);
__init[13].supported_eht40_rate[0][2] = (((2925 as i32)) as u16);
__init[13].supported_eht40_rate[1][0] = (0 as u16);
__init[13].supported_eht80_rate[0][0] = (((7206 as i32)) as u16);
__init[13].supported_eht80_rate[0][1] = (((6806 as i32)) as u16);
__init[13].supported_eht80_rate[0][2] = (((6125 as i32)) as u16);
__init[13].supported_eht80_rate[1][0] = (0 as u16);
__init[13].supported_eht160_rate[0][0] = (((14412 as i32)) as u16);
__init[13].supported_eht160_rate[0][1] = (((13611 as i32)) as u16);
__init[13].supported_eht160_rate[0][2] = (((12250 as i32)) as u16);
__init[13].supported_eht160_rate[1][0] = (0 as u16);
__init[13].supported_eht320_rate[0][0] = (((28824 as i32)) as u16);
__init[13].supported_eht320_rate[0][1] = (((27222 as i32)) as u16);
__init[13].supported_eht320_rate[0][2] = (((24500 as i32)) as u16);
__init[13].supported_eht320_rate[1][0] = (0 as u16);
__init } };
    pub static eht_mcs_nss2: [index_eht_data_rate_type; 14] = unsafe { { let mut __init: [index_eht_data_rate_type; 14] = core::mem::zeroed();
__init[0].beacon_rate_index = (0 as u8);
__init[0].supported_eht20_rate[0][0] = (((172 as i32)) as u16);
__init[0].supported_eht20_rate[0][1] = (((162 as i32)) as u16);
__init[0].supported_eht20_rate[0][2] = (((146 as i32)) as u16);
__init[0].supported_eht20_rate[1][0] = (0 as u16);
__init[0].supported_eht40_rate[0][0] = (((344 as i32)) as u16);
__init[0].supported_eht40_rate[0][1] = (((326 as i32)) as u16);
__init[0].supported_eht40_rate[0][2] = (((292 as i32)) as u16);
__init[0].supported_eht40_rate[1][0] = (0 as u16);
__init[0].supported_eht80_rate[0][0] = (((720 as i32)) as u16);
__init[0].supported_eht80_rate[0][1] = (((680 as i32)) as u16);
__init[0].supported_eht80_rate[0][2] = (((612 as i32)) as u16);
__init[0].supported_eht80_rate[1][0] = (0 as u16);
__init[0].supported_eht160_rate[0][0] = (((1442 as i32)) as u16);
__init[0].supported_eht160_rate[0][1] = (((1362 as i32)) as u16);
__init[0].supported_eht160_rate[0][2] = (((1226 as i32)) as u16);
__init[0].supported_eht160_rate[1][0] = (0 as u16);
__init[0].supported_eht320_rate[0][0] = (((2882 as i32)) as u16);
__init[0].supported_eht320_rate[0][1] = (((2722 as i32)) as u16);
__init[0].supported_eht320_rate[0][2] = (((2450 as i32)) as u16);
__init[0].supported_eht320_rate[1][0] = (0 as u16);
__init[1].beacon_rate_index = (((1 as i32)) as u8);
__init[1].supported_eht20_rate[0][0] = (((344 as i32)) as u16);
__init[1].supported_eht20_rate[0][1] = (((326 as i32)) as u16);
__init[1].supported_eht20_rate[0][2] = (((292 as i32)) as u16);
__init[1].supported_eht20_rate[1][0] = (0 as u16);
__init[1].supported_eht40_rate[0][0] = (((688 as i32)) as u16);
__init[1].supported_eht40_rate[0][1] = (((650 as i32)) as u16);
__init[1].supported_eht40_rate[0][2] = (((586 as i32)) as u16);
__init[1].supported_eht40_rate[1][0] = (0 as u16);
__init[1].supported_eht80_rate[0][0] = (((1442 as i32)) as u16);
__init[1].supported_eht80_rate[0][1] = (((1362 as i32)) as u16);
__init[1].supported_eht80_rate[0][2] = (((1226 as i32)) as u16);
__init[1].supported_eht80_rate[1][0] = (0 as u16);
__init[1].supported_eht160_rate[0][0] = (((2882 as i32)) as u16);
__init[1].supported_eht160_rate[0][1] = (((2722 as i32)) as u16);
__init[1].supported_eht160_rate[0][2] = (((2450 as i32)) as u16);
__init[1].supported_eht160_rate[1][0] = (0 as u16);
__init[1].supported_eht320_rate[0][0] = (((5764 as i32)) as u16);
__init[1].supported_eht320_rate[0][1] = (((5444 as i32)) as u16);
__init[1].supported_eht320_rate[0][2] = (((4900 as i32)) as u16);
__init[1].supported_eht320_rate[1][0] = (0 as u16);
__init[2].beacon_rate_index = (((2 as i32)) as u8);
__init[2].supported_eht20_rate[0][0] = (((516 as i32)) as u16);
__init[2].supported_eht20_rate[0][1] = (((488 as i32)) as u16);
__init[2].supported_eht20_rate[0][2] = (((438 as i32)) as u16);
__init[2].supported_eht20_rate[1][0] = (0 as u16);
__init[2].supported_eht40_rate[0][0] = (((1032 as i32)) as u16);
__init[2].supported_eht40_rate[0][1] = (((976 as i32)) as u16);
__init[2].supported_eht40_rate[0][2] = (((878 as i32)) as u16);
__init[2].supported_eht40_rate[1][0] = (0 as u16);
__init[2].supported_eht80_rate[0][0] = (((2162 as i32)) as u16);
__init[2].supported_eht80_rate[0][1] = (((2042 as i32)) as u16);
__init[2].supported_eht80_rate[0][2] = (((1838 as i32)) as u16);
__init[2].supported_eht80_rate[1][0] = (0 as u16);
__init[2].supported_eht160_rate[0][0] = (((4324 as i32)) as u16);
__init[2].supported_eht160_rate[0][1] = (((4084 as i32)) as u16);
__init[2].supported_eht160_rate[0][2] = (((3676 as i32)) as u16);
__init[2].supported_eht160_rate[1][0] = (0 as u16);
__init[2].supported_eht320_rate[0][0] = (((8648 as i32)) as u16);
__init[2].supported_eht320_rate[0][1] = (((8166 as i32)) as u16);
__init[2].supported_eht320_rate[0][2] = (((7350 as i32)) as u16);
__init[2].supported_eht320_rate[1][0] = (0 as u16);
__init[3].beacon_rate_index = (((3 as i32)) as u8);
__init[3].supported_eht20_rate[0][0] = (((688 as i32)) as u16);
__init[3].supported_eht20_rate[0][1] = (((650 as i32)) as u16);
__init[3].supported_eht20_rate[0][2] = (((586 as i32)) as u16);
__init[3].supported_eht20_rate[1][0] = (0 as u16);
__init[3].supported_eht40_rate[0][0] = (((1376 as i32)) as u16);
__init[3].supported_eht40_rate[0][1] = (((1300 as i32)) as u16);
__init[3].supported_eht40_rate[0][2] = (((1170 as i32)) as u16);
__init[3].supported_eht40_rate[1][0] = (0 as u16);
__init[3].supported_eht80_rate[0][0] = (((2882 as i32)) as u16);
__init[3].supported_eht80_rate[0][1] = (((2722 as i32)) as u16);
__init[3].supported_eht80_rate[0][2] = (((2450 as i32)) as u16);
__init[3].supported_eht80_rate[1][0] = (0 as u16);
__init[3].supported_eht160_rate[0][0] = (((5764 as i32)) as u16);
__init[3].supported_eht160_rate[0][1] = (((5444 as i32)) as u16);
__init[3].supported_eht160_rate[0][2] = (((4900 as i32)) as u16);
__init[3].supported_eht160_rate[1][0] = (0 as u16);
__init[3].supported_eht320_rate[0][0] = (((11530 as i32)) as u16);
__init[3].supported_eht320_rate[0][1] = (((10888 as i32)) as u16);
__init[3].supported_eht320_rate[0][2] = (((9800 as i32)) as u16);
__init[3].supported_eht320_rate[1][0] = (0 as u16);
__init[4].beacon_rate_index = (((4 as i32)) as u8);
__init[4].supported_eht20_rate[0][0] = (((1032 as i32)) as u16);
__init[4].supported_eht20_rate[0][1] = (((976 as i32)) as u16);
__init[4].supported_eht20_rate[0][2] = (((878 as i32)) as u16);
__init[4].supported_eht20_rate[1][0] = (0 as u16);
__init[4].supported_eht40_rate[0][0] = (((2064 as i32)) as u16);
__init[4].supported_eht40_rate[0][1] = (((1950 as i32)) as u16);
__init[4].supported_eht40_rate[0][2] = (((1756 as i32)) as u16);
__init[4].supported_eht40_rate[1][0] = (0 as u16);
__init[4].supported_eht80_rate[0][0] = (((4324 as i32)) as u16);
__init[4].supported_eht80_rate[0][1] = (((4083 as i32)) as u16);
__init[4].supported_eht80_rate[0][2] = (((36756 as i32)) as u16);
__init[4].supported_eht80_rate[1][0] = (0 as u16);
__init[4].supported_eht160_rate[0][0] = (((8648 as i32)) as u16);
__init[4].supported_eht160_rate[0][1] = (((8166 as i32)) as u16);
__init[4].supported_eht160_rate[0][2] = (((7350 as i32)) as u16);
__init[4].supported_eht160_rate[1][0] = (0 as u16);
__init[4].supported_eht320_rate[0][0] = (((17294 as i32)) as u16);
__init[4].supported_eht320_rate[0][1] = (((16334 as i32)) as u16);
__init[4].supported_eht320_rate[0][2] = (((14700 as i32)) as u16);
__init[4].supported_eht320_rate[1][0] = (0 as u16);
__init[5].beacon_rate_index = (((5 as i32)) as u8);
__init[5].supported_eht20_rate[0][0] = (((1376 as i32)) as u16);
__init[5].supported_eht20_rate[0][1] = (((1300 as i32)) as u16);
__init[5].supported_eht20_rate[0][2] = (((1170 as i32)) as u16);
__init[5].supported_eht20_rate[1][0] = (0 as u16);
__init[5].supported_eht40_rate[0][0] = (((2752 as i32)) as u16);
__init[5].supported_eht40_rate[0][1] = (((2600 as i32)) as u16);
__init[5].supported_eht40_rate[0][2] = (((2340 as i32)) as u16);
__init[5].supported_eht40_rate[1][0] = (0 as u16);
__init[5].supported_eht80_rate[0][0] = (((5764 as i32)) as u16);
__init[5].supported_eht80_rate[0][1] = (((5444 as i32)) as u16);
__init[5].supported_eht80_rate[0][2] = (((4900 as i32)) as u16);
__init[5].supported_eht80_rate[1][0] = (0 as u16);
__init[5].supported_eht160_rate[0][0] = (((11530 as i32)) as u16);
__init[5].supported_eht160_rate[0][1] = (((10888 as i32)) as u16);
__init[5].supported_eht160_rate[0][2] = (((9800 as i32)) as u16);
__init[5].supported_eht160_rate[1][0] = (0 as u16);
__init[5].supported_eht320_rate[0][0] = (((23058 as i32)) as u16);
__init[5].supported_eht320_rate[0][1] = (((21778 as i32)) as u16);
__init[5].supported_eht320_rate[0][2] = (((19600 as i32)) as u16);
__init[5].supported_eht320_rate[1][0] = (0 as u16);
__init[6].beacon_rate_index = (((6 as i32)) as u8);
__init[6].supported_eht20_rate[0][0] = (((1548 as i32)) as u16);
__init[6].supported_eht20_rate[0][1] = (((1462 as i32)) as u16);
__init[6].supported_eht20_rate[0][2] = (((1316 as i32)) as u16);
__init[6].supported_eht20_rate[1][0] = (0 as u16);
__init[6].supported_eht40_rate[0][0] = (((3098 as i32)) as u16);
__init[6].supported_eht40_rate[0][1] = (((2926 as i32)) as u16);
__init[6].supported_eht40_rate[0][2] = (((2632 as i32)) as u16);
__init[6].supported_eht40_rate[1][0] = (0 as u16);
__init[6].supported_eht80_rate[0][0] = (((6486 as i32)) as u16);
__init[6].supported_eht80_rate[0][1] = (((6126 as i32)) as u16);
__init[6].supported_eht80_rate[0][2] = (((5512 as i32)) as u16);
__init[6].supported_eht80_rate[1][0] = (0 as u16);
__init[6].supported_eht160_rate[0][0] = (((12970 as i32)) as u16);
__init[6].supported_eht160_rate[0][1] = (((12250 as i32)) as u16);
__init[6].supported_eht160_rate[0][2] = (((11026 as i32)) as u16);
__init[6].supported_eht160_rate[1][0] = (0 as u16);
__init[6].supported_eht320_rate[0][0] = (((25942 as i32)) as u16);
__init[6].supported_eht320_rate[0][1] = (((24500 as i32)) as u16);
__init[6].supported_eht320_rate[0][2] = (((22050 as i32)) as u16);
__init[6].supported_eht320_rate[1][0] = (0 as u16);
__init[7].beacon_rate_index = (((7 as i32)) as u8);
__init[7].supported_eht20_rate[0][0] = (((1720 as i32)) as u16);
__init[7].supported_eht20_rate[0][1] = (((1626 as i32)) as u16);
__init[7].supported_eht20_rate[0][2] = (((1462 as i32)) as u16);
__init[7].supported_eht20_rate[1][0] = (0 as u16);
__init[7].supported_eht40_rate[0][0] = (((3442 as i32)) as u16);
__init[7].supported_eht40_rate[0][1] = (((3250 as i32)) as u16);
__init[7].supported_eht40_rate[0][2] = (((2926 as i32)) as u16);
__init[7].supported_eht40_rate[1][0] = (0 as u16);
__init[7].supported_eht80_rate[0][0] = (((7206 as i32)) as u16);
__init[7].supported_eht80_rate[0][1] = (((6806 as i32)) as u16);
__init[7].supported_eht80_rate[0][2] = (((61256 as i32)) as u16);
__init[7].supported_eht80_rate[1][0] = (0 as u16);
__init[7].supported_eht160_rate[0][0] = (((14412 as i32)) as u16);
__init[7].supported_eht160_rate[0][1] = (((13612 as i32)) as u16);
__init[7].supported_eht160_rate[0][2] = (((12250 as i32)) as u16);
__init[7].supported_eht160_rate[1][0] = (0 as u16);
__init[7].supported_eht320_rate[0][0] = (((28824 as i32)) as u16);
__init[7].supported_eht320_rate[0][1] = (((27222 as i32)) as u16);
__init[7].supported_eht320_rate[0][2] = (((24500 as i32)) as u16);
__init[7].supported_eht320_rate[1][0] = (0 as u16);
__init[8].beacon_rate_index = (((8 as i32)) as u8);
__init[8].supported_eht20_rate[0][0] = (((2064 as i32)) as u16);
__init[8].supported_eht20_rate[0][1] = (((1950 as i32)) as u16);
__init[8].supported_eht20_rate[0][2] = (((1756 as i32)) as u16);
__init[8].supported_eht20_rate[1][0] = (0 as u16);
__init[8].supported_eht40_rate[0][0] = (((4130 as i32)) as u16);
__init[8].supported_eht40_rate[0][1] = (((3900 as i32)) as u16);
__init[8].supported_eht40_rate[0][2] = (((3510 as i32)) as u16);
__init[8].supported_eht40_rate[1][0] = (0 as u16);
__init[8].supported_eht80_rate[0][0] = (((8648 as i32)) as u16);
__init[8].supported_eht80_rate[0][1] = (((8166 as i32)) as u16);
__init[8].supported_eht80_rate[0][2] = (((7350 as i32)) as u16);
__init[8].supported_eht80_rate[1][0] = (0 as u16);
__init[8].supported_eht160_rate[0][0] = (((17294 as i32)) as u16);
__init[8].supported_eht160_rate[0][1] = (((16334 as i32)) as u16);
__init[8].supported_eht160_rate[0][2] = (((14700 as i32)) as u16);
__init[8].supported_eht160_rate[1][0] = (0 as u16);
__init[8].supported_eht320_rate[0][0] = (((34588 as i32)) as u16);
__init[8].supported_eht320_rate[0][1] = (((32666 as i32)) as u16);
__init[8].supported_eht320_rate[0][2] = (((29400 as i32)) as u16);
__init[8].supported_eht320_rate[1][0] = (0 as u16);
__init[9].beacon_rate_index = (((9 as i32)) as u8);
__init[9].supported_eht20_rate[0][0] = (((2294 as i32)) as u16);
__init[9].supported_eht20_rate[0][1] = (((2166 as i32)) as u16);
__init[9].supported_eht20_rate[0][2] = (((1950 as i32)) as u16);
__init[9].supported_eht20_rate[1][0] = (0 as u16);
__init[9].supported_eht40_rate[0][0] = (((4588 as i32)) as u16);
__init[9].supported_eht40_rate[0][1] = (((4334 as i32)) as u16);
__init[9].supported_eht40_rate[0][2] = (((3900 as i32)) as u16);
__init[9].supported_eht40_rate[1][0] = (0 as u16);
__init[9].supported_eht80_rate[0][0] = (((9608 as i32)) as u16);
__init[9].supported_eht80_rate[0][1] = (((9074 as i32)) as u16);
__init[9].supported_eht80_rate[0][2] = (((8166 as i32)) as u16);
__init[9].supported_eht80_rate[1][0] = (0 as u16);
__init[9].supported_eht160_rate[0][0] = (((19216 as i32)) as u16);
__init[9].supported_eht160_rate[0][1] = (((18148 as i32)) as u16);
__init[9].supported_eht160_rate[0][2] = (((16334 as i32)) as u16);
__init[9].supported_eht160_rate[1][0] = (0 as u16);
__init[9].supported_eht320_rate[0][0] = (((38432 as i32)) as u16);
__init[9].supported_eht320_rate[0][1] = (((36296 as i32)) as u16);
__init[9].supported_eht320_rate[0][2] = (((32666 as i32)) as u16);
__init[9].supported_eht320_rate[1][0] = (0 as u16);
__init[10].beacon_rate_index = (((10 as i32)) as u8);
__init[10].supported_eht20_rate[0][0] = (((2580 as i32)) as u16);
__init[10].supported_eht20_rate[0][1] = (((2438 as i32)) as u16);
__init[10].supported_eht20_rate[0][2] = (((2194 as i32)) as u16);
__init[10].supported_eht20_rate[1][0] = (0 as u16);
__init[10].supported_eht40_rate[0][0] = (((5162 as i32)) as u16);
__init[10].supported_eht40_rate[0][1] = (((4876 as i32)) as u16);
__init[10].supported_eht40_rate[0][2] = (((4388 as i32)) as u16);
__init[10].supported_eht40_rate[1][0] = (0 as u16);
__init[10].supported_eht80_rate[0][0] = (((10808 as i32)) as u16);
__init[10].supported_eht80_rate[0][1] = (((10208 as i32)) as u16);
__init[10].supported_eht80_rate[0][2] = (((9188 as i32)) as u16);
__init[10].supported_eht80_rate[1][0] = (0 as u16);
__init[10].supported_eht160_rate[0][0] = (((21618 as i32)) as u16);
__init[10].supported_eht160_rate[0][1] = (((20416 as i32)) as u16);
__init[10].supported_eht160_rate[0][2] = (((18376 as i32)) as u16);
__init[10].supported_eht160_rate[1][0] = (0 as u16);
__init[10].supported_eht320_rate[0][0] = (((43236 as i32)) as u16);
__init[10].supported_eht320_rate[0][1] = (((40834 as i32)) as u16);
__init[10].supported_eht320_rate[0][2] = (((36750 as i32)) as u16);
__init[10].supported_eht320_rate[1][0] = (0 as u16);
__init[11].beacon_rate_index = (((11 as i32)) as u8);
__init[11].supported_eht20_rate[0][0] = (((2868 as i32)) as u16);
__init[11].supported_eht20_rate[0][1] = (((2708 as i32)) as u16);
__init[11].supported_eht20_rate[0][2] = (((2438 as i32)) as u16);
__init[11].supported_eht20_rate[1][0] = (0 as u16);
__init[11].supported_eht40_rate[0][0] = (((5736 as i32)) as u16);
__init[11].supported_eht40_rate[0][1] = (((5416 as i32)) as u16);
__init[11].supported_eht40_rate[0][2] = (((4876 as i32)) as u16);
__init[11].supported_eht40_rate[1][0] = (0 as u16);
__init[11].supported_eht80_rate[0][0] = (((12010 as i32)) as u16);
__init[11].supported_eht80_rate[0][1] = (((11342 as i32)) as u16);
__init[11].supported_eht80_rate[0][2] = (((10208 as i32)) as u16);
__init[11].supported_eht80_rate[1][0] = (0 as u16);
__init[11].supported_eht160_rate[0][0] = (((24020 as i32)) as u16);
__init[11].supported_eht160_rate[0][1] = (((22686 as i32)) as u16);
__init[11].supported_eht160_rate[0][2] = (((20416 as i32)) as u16);
__init[11].supported_eht160_rate[1][0] = (0 as u16);
__init[11].supported_eht320_rate[0][0] = (((48040 as i32)) as u16);
__init[11].supported_eht320_rate[0][1] = (((45370 as i32)) as u16);
__init[11].supported_eht320_rate[0][2] = (((40834 as i32)) as u16);
__init[11].supported_eht320_rate[1][0] = (0 as u16);
__init[12].beacon_rate_index = (((12 as i32)) as u8);
__init[12].supported_eht20_rate[0][0] = (((3098 as i32)) as u16);
__init[12].supported_eht20_rate[0][1] = (((2926 as i32)) as u16);
__init[12].supported_eht20_rate[0][2] = (((2632 as i32)) as u16);
__init[12].supported_eht20_rate[1][0] = (0 as u16);
__init[12].supported_eht40_rate[0][0] = (((6194 as i32)) as u16);
__init[12].supported_eht40_rate[0][1] = (((5850 as i32)) as u16);
__init[12].supported_eht40_rate[0][2] = (((5266 as i32)) as u16);
__init[12].supported_eht40_rate[1][0] = (0 as u16);
__init[12].supported_eht80_rate[0][0] = (((12970 as i32)) as u16);
__init[12].supported_eht80_rate[0][1] = (((12250 as i32)) as u16);
__init[12].supported_eht80_rate[0][2] = (((11026 as i32)) as u16);
__init[12].supported_eht80_rate[1][0] = (0 as u16);
__init[12].supported_eht160_rate[0][0] = (((25942 as i32)) as u16);
__init[12].supported_eht160_rate[0][1] = (((24500 as i32)) as u16);
__init[12].supported_eht160_rate[0][2] = (((22050 as i32)) as u16);
__init[12].supported_eht160_rate[1][0] = (0 as u16);
__init[12].supported_eht320_rate[0][0] = (((51882 as i32)) as u16);
__init[12].supported_eht320_rate[0][1] = (((49000 as i32)) as u16);
__init[12].supported_eht320_rate[0][2] = (((44100 as i32)) as u16);
__init[12].supported_eht320_rate[1][0] = (0 as u16);
__init[13].beacon_rate_index = (((13 as i32)) as u8);
__init[13].supported_eht20_rate[0][0] = (((3442 as i32)) as u16);
__init[13].supported_eht20_rate[0][1] = (((3250 as i32)) as u16);
__init[13].supported_eht20_rate[0][2] = (((2926 as i32)) as u16);
__init[13].supported_eht20_rate[1][0] = (0 as u16);
__init[13].supported_eht40_rate[0][0] = (((6882 as i32)) as u16);
__init[13].supported_eht40_rate[0][1] = (((6500 as i32)) as u16);
__init[13].supported_eht40_rate[0][2] = (((5850 as i32)) as u16);
__init[13].supported_eht40_rate[1][0] = (0 as u16);
__init[13].supported_eht80_rate[0][0] = (((14412 as i32)) as u16);
__init[13].supported_eht80_rate[0][1] = (((13611 as i32)) as u16);
__init[13].supported_eht80_rate[0][2] = (((12250 as i32)) as u16);
__init[13].supported_eht80_rate[1][0] = (0 as u16);
__init[13].supported_eht160_rate[0][0] = (((28824 as i32)) as u16);
__init[13].supported_eht160_rate[0][1] = (((27222 as i32)) as u16);
__init[13].supported_eht160_rate[0][2] = (((24500 as i32)) as u16);
__init[13].supported_eht160_rate[1][0] = (0 as u16);
__init[13].supported_eht320_rate[0][0] = (((57648 as i32)) as u16);
__init[13].supported_eht320_rate[0][1] = (((54444 as i32)) as u16);
__init[13].supported_eht320_rate[0][2] = (((49000 as i32)) as u16);
__init[13].supported_eht320_rate[1][0] = (0 as u16);
__init } };
}
use __globals::eht_mcs_nss1;
use __globals::eht_mcs_nss2;

// source line 193
unsafe extern "C" fn wma_convert_eht_cap(mut eht_cap: *mut sDot11fIEeht_cap, mut mac_cap: *mut u32, mut phy_cap: *mut u32) {
    (*(eht_cap)).present = (((1 as i32)) as u8);
    sDot11fIEeht_cap::__bf_set_epcs_pri_access(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) & ((1 as u32)))) as u16));
    sDot11fIEeht_cap::__bf_set_eht_om_ctl(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEeht_cap::__bf_set_triggered_txop_sharing_mode1(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEeht_cap::__bf_set_triggered_txop_sharing_mode2(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((3 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEeht_cap::__bf_set_restricted_twt(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((4 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEeht_cap::__bf_set_scs_traffic_desc(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((5 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEeht_cap::__bf_set_max_mpdu_len(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((6 as i32)) as u32))) & ((3 as u32)))) as u16));
    sDot11fIEeht_cap::__bf_set_max_a_mpdu_len_exponent_ext(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEeht_cap::__bf_set_eht_trs_support(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((9 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEeht_cap::__bf_set_txop_return_support_txop_share_m2(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((10 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEeht_cap::__bf_set_two_bqrs_support(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((11 as i32)) as u32))) & ((1 as u32)))) as u16));
    sDot11fIEeht_cap::__bf_set_eht_link_adaptation_support(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((12 as i32)) as u32))) & ((3 as u32)))) as u16));
    sDot11fIEeht_cap::__bf_set_support_320mhz_6ghz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_ru_242tone_wt_20mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_ndp_4x_eht_ltf_3dot2_us_gi(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((3 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_partial_bw_mu_mimo(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((4 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_su_beamformer(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((5 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_su_beamformee(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((6 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_bfee_ss_le_80mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((7 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEeht_cap::__bf_set_bfee_ss_160mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((10 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEeht_cap::__bf_set_bfee_ss_320mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((13 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEeht_cap::__bf_set_num_sounding_dim_le_80mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEeht_cap::__bf_set_num_sounding_dim_160mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((19 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEeht_cap::__bf_set_num_sounding_dim_320mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((22 as i32)) as u32))) & ((7 as u32))));
    sDot11fIEeht_cap::__bf_set_ng_16_su_feedback(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((25 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_ng_16_mu_feedback(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((26 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_cb_sz_4_2_su_feedback(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((27 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_cb_sz_7_5_su_feedback(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((28 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_trig_su_bforming_feedback(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((29 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_trig_mu_bforming_partial_bw_feedback(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((30 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_triggered_cqi_feedback(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((31 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_partial_bw_dl_mu_mimo(((eht_cap) as *mut sDot11fIEeht_cap), (((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_psr_based_sr(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_power_boost_factor(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_eht_mu_ppdu_4x_ltf_0_8_us_gi(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((3 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_max_nc(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((4 as i32)) as u32))) & ((15 as u32))));
    sDot11fIEeht_cap::__bf_set_non_trig_cqi_feedback(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_tx_1024_4096_qam_lt_242_tone_ru(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((9 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_rx_1024_4096_qam_lt_242_tone_ru(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((10 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_ppet_present(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((11 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_common_nominal_pkt_padding(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((12 as i32)) as u32))) & ((3 as u32))));
    sDot11fIEeht_cap::__bf_set_max_num_eht_ltf(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((14 as i32)) as u32))) & ((31 as u32))));
    sDot11fIEeht_cap::__bf_set_mcs_15(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((19 as i32)) as u32))) & ((15 as u32))));
    sDot11fIEeht_cap::__bf_set_eht_dup_6ghz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((23 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_op_sta_rx_ndp_wider_bw_20mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((24 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_non_ofdma_ul_mu_mimo_le_80mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((25 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_non_ofdma_ul_mu_mimo_160mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((26 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_non_ofdma_ul_mu_mimo_320mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((27 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_mu_bformer_le_80mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((28 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_mu_bformer_160mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((29 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_mu_bformer_320mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((30 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_tb_sounding_feedback_rl(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((31 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_rx_1k_qam_in_wider_bw_dl_ofdma(((eht_cap) as *mut sDot11fIEeht_cap), (((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) & ((1 as u32)))) as u8));
    sDot11fIEeht_cap::__bf_set_rx_4k_qam_in_wider_bw_dl_ofdma(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32)))) as u8));
    sDot11fIEeht_cap::__bf_set_limited_cap_support_20mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((1 as u32)))) as u8));
    sDot11fIEeht_cap::__bf_set_triggered_mu_bf_full_bw_fb_and_dl_mumimo(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((3 as i32)) as u32))) & ((1 as u32)))) as u8));
    sDot11fIEeht_cap::__bf_set_mru_support_20mhz(((eht_cap) as *mut sDot11fIEeht_cap), (((((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((4 as i32)) as u32))) & ((1 as u32)))) as u8));
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_eht_update_tgt_services(mut wmi_handle: *mut wmi_unified, mut cfg: *mut wma_tgt_services) {
    if wmi_service_enabled(wmi_handle, (((241 as i32)) as u32)) {
        (*(cfg)).en_11be = ((1 as i32)) != 0;
        wma_set_fw_wlan_feat_caps((((14 as i32)) as u32));
        __qdf_trace_noop((((54 as i32)) as u32), ((b"11be is enabled\0".as_ptr()) as *const u8));
    } else {
        (*(cfg)).en_11be = ((0 as i32)) != 0;
        __qdf_trace_noop((((54 as i32)) as u32), ((b"11be is not enabled\0".as_ptr()) as *const u8));
    }
}

// source line 309
unsafe extern "C" fn wma_update_eht_cap_support_for_320mhz(mut tgt_hdl: *mut target_psoc_info, mut eht_cap: *mut sDot11fIEeht_cap) {
    let mut cap: *mut wlan_psoc_host_mac_phy_caps_ext2 = target_psoc_get_mac_phy_cap_ext2_for_mode(tgt_hdl, (0 as u8));
    if (!(!(cap).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"HW_MODE_SINGLE does not exist\0".as_ptr()) as *const u8));
        return;
    }
    sDot11fIEeht_cap::__bf_set_support_320mhz_6ghz(((eht_cap) as *mut sDot11fIEeht_cap), (((((*((((&raw mut (*(cap)).eht_cap_phy_info_5G)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32))));
    sDot11fIEeht_cap::__bf_set_max_num_eht_ltf(((eht_cap) as *mut sDot11fIEeht_cap), (((((*((((&raw mut (*(cap)).eht_cap_phy_info_5G)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) >> (((14 as i32)) as u32))) & ((31 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Support for 320MHz 0x%01x, max_num_eht_ltf %d\0".as_ptr()) as *const u8), ((sDot11fIEeht_cap::__bf_get_support_320mhz_6ghz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_max_num_eht_ltf(((eht_cap) as *const sDot11fIEeht_cap))) as i32));
}

// source line 330
unsafe extern "C" fn wma_update_eht_20mhz_only_mcs(mut mcs_2g_20: *mut u32, mut eht_cap: *mut sDot11fIEeht_cap) {
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_20_rx_max_nss_for_mcs_0_to_7(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((*(mcs_2g_20))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_20_rx_max_nss_for_mcs_0_to_7(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_20_tx_max_nss_for_mcs_0_to_7(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_2g_20))) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_20_tx_max_nss_for_mcs_0_to_7(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_20_rx_max_nss_for_mcs_8_and_9(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_2g_20))) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_20_rx_max_nss_for_mcs_8_and_9(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_20_tx_max_nss_for_mcs_8_and_9(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_2g_20))) >> (((12 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_20_tx_max_nss_for_mcs_8_and_9(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_20_rx_max_nss_for_mcs_10_and_11(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_2g_20))) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_20_rx_max_nss_for_mcs_10_and_11(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_20_tx_max_nss_for_mcs_10_and_11(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_2g_20))) >> (((20 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_20_tx_max_nss_for_mcs_10_and_11(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_20_rx_max_nss_for_mcs_12_and_13(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_2g_20))) >> (((24 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_20_rx_max_nss_for_mcs_12_and_13(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_20_tx_max_nss_for_mcs_12_and_13(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_2g_20))) >> (((28 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_20_tx_max_nss_for_mcs_12_and_13(__bp, __nv); __nv };
}

// source line 348
unsafe extern "C" fn wma_update_eht_le_80mhz_mcs(mut mcs_le_80: *mut u32, mut eht_cap: *mut sDot11fIEeht_cap) {
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_0_to_9(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((*(mcs_le_80))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_le_80_rx_max_nss_for_mcs_0_to_9(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_0_to_9(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_le_80))) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_le_80_tx_max_nss_for_mcs_0_to_9(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_10_and_11(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_le_80))) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_le_80_rx_max_nss_for_mcs_10_and_11(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_10_and_11(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_le_80))) >> (((12 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_le_80_tx_max_nss_for_mcs_10_and_11(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_12_and_13(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_le_80))) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_le_80_rx_max_nss_for_mcs_12_and_13(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_12_and_13(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_le_80))) >> (((20 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_le_80_tx_max_nss_for_mcs_12_and_13(__bp, __nv); __nv };
}

// source line 365
unsafe extern "C" fn wma_update_eht_160mhz_mcs(mut mcs_160mhz: *mut u32, mut eht_cap: *mut sDot11fIEeht_cap) {
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_160_rx_max_nss_for_mcs_0_to_9(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((*(mcs_160mhz))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_160_rx_max_nss_for_mcs_0_to_9(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_160_tx_max_nss_for_mcs_0_to_9(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_160mhz))) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_160_tx_max_nss_for_mcs_0_to_9(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_160_rx_max_nss_for_mcs_10_and_11(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_160mhz))) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_160_rx_max_nss_for_mcs_10_and_11(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_160_tx_max_nss_for_mcs_10_and_11(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_160mhz))) >> (((12 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_160_tx_max_nss_for_mcs_10_and_11(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_160_rx_max_nss_for_mcs_12_and_13(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_160mhz))) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_160_rx_max_nss_for_mcs_12_and_13(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_160_tx_max_nss_for_mcs_12_and_13(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_160mhz))) >> (((20 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_160_tx_max_nss_for_mcs_12_and_13(__bp, __nv); __nv };
}

// source line 382
unsafe extern "C" fn wma_update_eht_320mhz_mcs(mut mcs_320mhz: *mut u32, mut eht_cap: *mut sDot11fIEeht_cap) {
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_320_rx_max_nss_for_mcs_0_to_9(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((*(mcs_320mhz))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_320_rx_max_nss_for_mcs_0_to_9(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_320_tx_max_nss_for_mcs_0_to_9(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_320mhz))) >> (((4 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_320_tx_max_nss_for_mcs_0_to_9(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_320_rx_max_nss_for_mcs_10_and_11(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_320mhz))) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_320_rx_max_nss_for_mcs_10_and_11(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_320_tx_max_nss_for_mcs_10_and_11(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((*(mcs_320mhz))) >> (((12 as i32)) as u32))) & ((((15 as i32)) as u32))))); sDot11fIEeht_cap::__bf_set_bw_320_tx_max_nss_for_mcs_10_and_11(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_320_rx_max_nss_for_mcs_12_and_13(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((((*(mcs_320mhz))) >> (((16 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u8))); sDot11fIEeht_cap::__bf_set_bw_320_rx_max_nss_for_mcs_12_and_13(__bp, __nv); __nv };
    { let __bp = ((eht_cap) as *mut sDot11fIEeht_cap); let __old = sDot11fIEeht_cap::__bf_get_bw_320_tx_max_nss_for_mcs_12_and_13(__bp as *const sDot11fIEeht_cap); let __nv = (__old | ((((((((*(mcs_320mhz))) >> (((20 as i32)) as u32))) & ((((15 as i32)) as u32)))) as u8))); sDot11fIEeht_cap::__bf_set_bw_320_tx_max_nss_for_mcs_12_and_13(__bp, __nv); __nv };
}

// source line 398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_target_ext_eht_cap(mut tgt_hdl: *mut target_psoc_info, mut tgt_cfg: *mut wma_tgt_cfg) {
    let mut eht_cap: *mut sDot11fIEeht_cap = (((&raw mut (*(tgt_cfg)).eht_cap)) as *mut sDot11fIEeht_cap);
    let mut eht_cap_2g: *mut sDot11fIEeht_cap = (((&raw mut (*(tgt_cfg)).eht_cap_2g)) as *mut sDot11fIEeht_cap);
    let mut eht_cap_5g: *mut sDot11fIEeht_cap = (((&raw mut (*(tgt_cfg)).eht_cap_5g)) as *mut sDot11fIEeht_cap);
    let mut i: i32 = 0 as i32;
    let mut num_hw_modes: i32 = 0 as i32;
    let mut total_mac_phy_cnt: i32 = 0 as i32;
    let mut eht_cap_mac: sDot11fIEeht_cap = core::mem::zeroed::<sDot11fIEeht_cap>();
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps_ext2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps_ext2);
    let mut mac_phy_caps2: *mut wlan_psoc_host_mac_phy_caps_ext2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps_ext2);
    let mut host_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut supported_bands: u32 = 0 as u32;
    let mut mcs_supp: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    qdf_mem_zero(((eht_cap_2g) as *mut core::ffi::c_void), (((92u64)) as u32));
    qdf_mem_zero(((eht_cap_5g) as *mut core::ffi::c_void), (((92u64)) as u32));
    num_hw_modes = target_psoc_get_num_hw_modes(tgt_hdl);
    mac_phy_cap = target_psoc_get_mac_phy_cap_ext2(tgt_hdl);
    host_cap = target_psoc_get_mac_phy_cap(tgt_hdl);
    total_mac_phy_cnt = ((target_psoc_get_total_mac_phy_cnt(tgt_hdl)) as i32);
    if (((!(!(mac_phy_cap).is_null()))) || ((!(!(host_cap).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC PHY capabilities handle\0".as_ptr()) as *const u8), ((b"wma_update_target_ext_eht_cap\0".as_ptr()) as *const u8));
        (*(eht_cap)).present = (0 as u8);
        return;
    }
    if (!((num_hw_modes) != 0)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No extended EHT cap for current SOC\0".as_ptr()) as *const u8), ((b"wma_update_target_ext_eht_cap\0".as_ptr()) as *const u8));
        (*(eht_cap)).present = (0 as u8);
        return;
    }
    if (!(((*(tgt_cfg)).services).en_11be)) {
        qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Target does not support 11BE\0".as_ptr()) as *const u8), ((b"wma_update_target_ext_eht_cap\0".as_ptr()) as *const u8));
        (*(eht_cap)).present = (0 as u8);
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (total_mac_phy_cnt))) { break '__kf_loop_1; }
            supported_bands = ((*(host_cap).wrapping_offset((i) as isize))).supported_bands;
            qdf_mem_zero((((((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((92u64)) as u32));
            mac_phy_caps2 = ((((mac_phy_cap).wrapping_offset((i) as isize))) as *mut wlan_psoc_host_mac_phy_caps_ext2);
            if (((supported_bands) & ((((1 as i32)) as u32)))) != 0 {
                wma_convert_eht_cap((((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap), (((&raw mut (*(mac_phy_caps2)).eht_cap_info_2G)) as *mut u32), (((&raw mut (*(mac_phy_caps2)).eht_cap_phy_info_2G)) as *mut u32));
                mcs_supp = (((((((&raw mut (*(mac_phy_caps2)).eht_supp_mcs_ext_2G)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                wma_update_eht_20mhz_only_mcs(mcs_supp, (((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap));
                mcs_supp = (((((((&raw mut (*(mac_phy_caps2)).eht_supp_mcs_ext_2G)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32);
                wma_update_eht_le_80mhz_mcs(mcs_supp, (((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap));
                qdf_mem_copy(((eht_cap_2g) as *mut core::ffi::c_void), (((((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
            }
            if (((supported_bands) & ((((2 as i32)) as u32)))) != 0 {
                qdf_mem_zero((((((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap)) as *mut core::ffi::c_void), (((92u64)) as u32));
                wma_convert_eht_cap((((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap), (((&raw mut (*(mac_phy_caps2)).eht_cap_info_5G)) as *mut u32), (((&raw mut (*(mac_phy_caps2)).eht_cap_phy_info_5G)) as *mut u32));
                mcs_supp = (((((((&raw mut (*(mac_phy_caps2)).eht_supp_mcs_ext_5G)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32);
                wma_update_eht_20mhz_only_mcs(mcs_supp, (((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap));
                mcs_supp = (((((((&raw mut (*(mac_phy_caps2)).eht_supp_mcs_ext_5G)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32);
                wma_update_eht_le_80mhz_mcs(mcs_supp, (((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap));
                mcs_supp = (((((((&raw mut (*(mac_phy_caps2)).eht_supp_mcs_ext_5G)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32);
                wma_update_eht_160mhz_mcs(mcs_supp, (((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap));
                mcs_supp = (((((((&raw mut (*(mac_phy_caps2)).eht_supp_mcs_ext_5G)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as *mut u32);
                wma_update_eht_320mhz_mcs(mcs_supp, (((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap));
                qdf_mem_copy(((eht_cap_5g) as *mut core::ffi::c_void), (((((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
            }
        }
    }
    qdf_mem_copy(((eht_cap) as *mut core::ffi::c_void), (((((&raw mut (eht_cap_mac))) as *mut sDot11fIEeht_cap)) as *const core::ffi::c_void), (((92u64)) as u32));
    wma_update_eht_cap_support_for_320mhz(tgt_hdl, eht_cap);
    wma_update_eht_cap_support_for_320mhz(tgt_hdl, eht_cap_5g);
    wma_print_eht_cap(eht_cap);
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_update_vdev_eht_ops(mut eht_ops: *mut u32, mut eht_op: *mut sDot11fIEeht_op) {
}

// source line 491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_print_eht_cap(mut eht_cap: *mut sDot11fIEeht_cap) {
    if (!(((*(eht_cap)).present) != 0)) {
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"EHT Caps: EPCS PA 0x%01x OM ctl 0x%01x Triggered TXOP Sharing mode1:0x%01x mode2:0x%01x, Restricted TWT 0x%01x SCS Traffic Desc 0x%01x Max MPDU 0x%01x Max A-MPDU exponent ext: 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEeht_cap::__bf_get_epcs_pri_access(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_eht_om_ctl(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_triggered_txop_sharing_mode1(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_triggered_txop_sharing_mode2(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_restricted_twt(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_scs_traffic_desc(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_max_mpdu_len(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_max_a_mpdu_len_exponent_ext(((eht_cap) as *const sDot11fIEeht_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" TRS supp 0x%01x TXOP return support in TXOP M2 0x%01x Two BQRs supp 0x%01x EHT link adaptation supp 0x%01x 320MHz 6GHz 0x%01x 242-tone RU WT 20 MHz 0x%01x NDP_4x EHT-LTF 3.2 us GI 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEeht_cap::__bf_get_eht_trs_support(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_txop_return_support_txop_share_m2(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_two_bqrs_support(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_eht_link_adaptation_support(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_support_320mhz_6ghz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_ru_242tone_wt_20mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_ndp_4x_eht_ltf_3dot2_us_gi(((eht_cap) as *const sDot11fIEeht_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Partial BW UL MU-MIMO: 0x%01x, SU: Bfer 0x%01x Bfee 0x%01x, Bfee SS: LE 80Mhz 0x%03x  160Mhz 0x%03x 320Mhz 0x%03x, No. of Sounding Dim LE 80Mhz 0x%03x  160Mhz 0x%03x 320Mhz 0x%03x \0".as_ptr()) as *const u8), ((sDot11fIEeht_cap::__bf_get_partial_bw_mu_mimo(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_su_beamformer(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_su_beamformee(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bfee_ss_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bfee_ss_160mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bfee_ss_320mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_num_sounding_dim_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_num_sounding_dim_160mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_num_sounding_dim_320mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Ng 16: SU Feedback 0x%01x, MU Feedback 0x%01x Codebook: 4 2 SU: 0x%01x, 7 5 MU: 0x%01x, Trig SU Bfing fb 0x%01x, MU Bfing partial BW 0x%01x Trig CQI FB 0x%01x, Part BW DL MU-MIMO: 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEeht_cap::__bf_get_ng_16_su_feedback(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_ng_16_mu_feedback(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_cb_sz_4_2_su_feedback(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_cb_sz_7_5_su_feedback(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_trig_su_bforming_feedback(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_trig_mu_bforming_partial_bw_feedback(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_triggered_cqi_feedback(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_partial_bw_dl_mu_mimo(((eht_cap) as *const sDot11fIEeht_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" PSR-Based SR 0x%01x, Power Boost Factor 0x%01x, MU PPDU With 4x EHT-LTF 0.8 us GI 0x%01x Max Nc: 0x%04x, Non-Trig CQI FB 0x%01x, 1024-QAM 4096-QAM < 242-tone RU: TX 0x%01x RX 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEeht_cap::__bf_get_psr_based_sr(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_power_boost_factor(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_eht_mu_ppdu_4x_ltf_0_8_us_gi(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_max_nc(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_non_trig_cqi_feedback(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_tx_1024_4096_qam_lt_242_tone_ru(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_rx_1024_4096_qam_lt_242_tone_ru(((eht_cap) as *const sDot11fIEeht_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" PPE Thresholds 0x%01x, Common Nominal Pkt Padding 0x%02x, Max No. Sup EHT-LTFs 0x%05x, MCS 15 0x%04x, DUP 6 GHz 0x%01x, 20 MHz STA RX NDP With Wider BW 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEeht_cap::__bf_get_ppet_present(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_common_nominal_pkt_padding(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_max_num_eht_ltf(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_mcs_15(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_eht_dup_6ghz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_op_sta_rx_ndp_wider_bw_20mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Non-OFDMA ULMU: LE 80MHz 0x%01x 160MHz 0x%01x 320MHz 0x%01x, MUBfmer: LE 80MHz 0x%01x 160MHz 0x%01x 320MHz 0x%01x, TB sound FBRL 0x%01x, WBDL OFDMA Rx: 1024QAM 0x%01x 4096QAM 0x%01x\0".as_ptr()) as *const u8), ((sDot11fIEeht_cap::__bf_get_non_ofdma_ul_mu_mimo_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_non_ofdma_ul_mu_mimo_160mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_non_ofdma_ul_mu_mimo_320mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_mu_bformer_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_mu_bformer_160mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_mu_bformer_320mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_tb_sounding_feedback_rl(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_rx_1k_qam_in_wider_bw_dl_ofdma(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_rx_4k_qam_in_wider_bw_dl_ofdma(((eht_cap) as *const sDot11fIEeht_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" 20 MHz-Only: Limited Cap 0x%01x Triggered MU Bfing Full BW FB, DL MU-MIMO 0x%01x M-RU Support 0x%01x, EHT MCS: 20MHz::: 0-7: RX: 0x%x TX: 0x%x, 8-9: RX: 0x%x TX: 0x%x\0".as_ptr()) as *const u8), ((sDot11fIEeht_cap::__bf_get_limited_cap_support_20mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_triggered_mu_bf_full_bw_fb_and_dl_mumimo(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_mru_support_20mhz(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_20_rx_max_nss_for_mcs_0_to_7(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_20_tx_max_nss_for_mcs_0_to_7(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_20_rx_max_nss_for_mcs_8_and_9(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_20_tx_max_nss_for_mcs_8_and_9(((eht_cap) as *const sDot11fIEeht_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" 20MHz::: 10-11: RX: 0x%x TX: 0x%x, 12-13: RX: 0x%x TX: 0x%x, 80Mhz LE::: 0-9: RX: 0x%x TX: 0x%x, 10-11: RX: 0x%x TX: 0x%x, 12-13: RX: 0x%x TX: 0x%x\0".as_ptr()) as *const u8), ((sDot11fIEeht_cap::__bf_get_bw_20_rx_max_nss_for_mcs_10_and_11(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_20_tx_max_nss_for_mcs_10_and_11(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_20_rx_max_nss_for_mcs_12_and_13(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_20_tx_max_nss_for_mcs_12_and_13(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_0_to_9(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_0_to_9(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_10_and_11(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_10_and_11(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_le_80_rx_max_nss_for_mcs_12_and_13(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_le_80_tx_max_nss_for_mcs_12_and_13(((eht_cap) as *const sDot11fIEeht_cap))) as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" 160Mhz::: 0-9: RX: 0x%x TX: 0x%x, 10-11: RX: 0x%x TX: 0x%x, 12-13: RX: 0x%x TX: 0x%x, 320Mhz::: 0-9: RX: 0x%x TX: 0x%x, 10-11: RX: 0x%x TX: 0x%x, 12-13: RX: 0x%x TX: 0x%x\0".as_ptr()) as *const u8), ((sDot11fIEeht_cap::__bf_get_bw_160_rx_max_nss_for_mcs_0_to_9(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_160_tx_max_nss_for_mcs_0_to_9(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_160_rx_max_nss_for_mcs_10_and_11(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_160_tx_max_nss_for_mcs_10_and_11(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_160_rx_max_nss_for_mcs_12_and_13(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_160_tx_max_nss_for_mcs_12_and_13(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_320_rx_max_nss_for_mcs_0_to_9(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_320_tx_max_nss_for_mcs_0_to_9(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_320_rx_max_nss_for_mcs_10_and_11(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_320_tx_max_nss_for_mcs_10_and_11(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_320_rx_max_nss_for_mcs_12_and_13(((eht_cap) as *const sDot11fIEeht_cap))) as i32), ((sDot11fIEeht_cap::__bf_get_bw_320_tx_max_nss_for_mcs_12_and_13(((eht_cap) as *const sDot11fIEeht_cap))) as i32));
}

// source line 582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_print_eht_phy_cap(mut phy_cap: *mut u32) {
    __qdf_trace_noop((((54 as i32)) as u32), ((b"EHT PHY Cap: 320 MHz In 6 GHz 0x%01x, 242-tone RU In BW Wider Than 20 MHz 0x%01x, NDP With 4x EHT-LTF And 3.2 us GI 0x%01x, Partial BW UL MU-MIMO 0x%01x\0".as_ptr()) as *const u8), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((3 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((4 as i32)) as u32))) & ((1 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" SU: Bfmer 0x%01x Bfmee 0x%01x, Bfmee SS: LE 80MHz 0x%03x 160MHz 0x%03x 320MHz 0x%03x, No. of Sounding Dim: LE 80MHz 0x%03x 160MHz 0x%03x 320MHz 0x%03x\0".as_ptr()) as *const u8), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((5 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((6 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((7 as i32)) as u32))) & ((7 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((10 as i32)) as u32))) & ((7 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((13 as i32)) as u32))) & ((7 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((7 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((19 as i32)) as u32))) & ((7 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((22 as i32)) as u32))) & ((7 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Ng 16 FB: SU 0x%01x MU 0x%01x, Codebook Size: 42 SU FB 0x%01x 75 MU FB: 0x%01x, Trigg SU Bfming FB 0x%01x, MU Bfming Partial BW FB 0x%01x\0".as_ptr()) as *const u8), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((25 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((26 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((27 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((28 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((29 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((30 as i32)) as u32))) & ((1 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Triggered CQI FB 0x%01x, Partial BW DL MU-MIMO 0x%01x, PSR-Based SR 0x%01x, Power Boost Factor 0x%01x, MU PPDU 4x EHT-LTF 0.8 us GI 0x%01x\0".as_ptr()) as *const u8), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((31 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((0 as i32)) as isize))) >> (((30 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((3 as i32)) as u32))) & ((1 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Max Nc 0x%04x, Non-Triggered CQI FB 0x%01x, 1024-QAM 4096-QAM < 242-tone RU: TX 0x%01x RX 0x%01x, PPE Thresholds 0x%01x, Common Nominal Packet Padding 0x%02x\0".as_ptr()) as *const u8), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((4 as i32)) as u32))) & ((15 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((9 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((10 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((11 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((12 as i32)) as u32))) & ((3 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Max No. Supp LTFs 0x%05x, MCS 15 0x%04x, EHT DUP 6 GHz 0x%01x, 20MHz STA RX NDP Wider BW 0x%01x, Non-OFDMA UL MU-MIMO: LE 80MHz 0x%01x 160 MHz 0x%01x 320Mhz 0x%01x\0".as_ptr()) as *const u8), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((14 as i32)) as u32))) & ((31 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((19 as i32)) as u32))) & ((15 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((23 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((24 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((25 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((26 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((27 as i32)) as u32))) & ((1 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" MUBfmer: LE 80MHz 0x%01x 160MHz 0x%01x 320Mhz 0x%01x, TB sound FBRL 0x%01x, WBW DLOFDMA Rx: 1024QAM 0x%01x 4096QAM 0x%01x, 20MHz: Lim Cap 0x%01x Trig MUBfing BWFB DLMU 0x%01x M-RU 0x%01x\0".as_ptr()) as *const u8), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((28 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((29 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((30 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((1 as i32)) as isize))) >> (((31 as i32)) as u32))) & ((1 as u32))), (((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((3 as i32)) as u32))) & ((1 as u32))), (((((*(phy_cap).wrapping_offset(((2 as i32)) as isize))) >> (((4 as i32)) as u32))) & ((1 as u32))));
}

// source line 638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_print_eht_mac_cap(mut mac_cap: *mut u32) {
    __qdf_trace_noop((((54 as i32)) as u32), ((b"EHT MAC Cap: EPCS Priority Access: 0x%01x OM Control: 0x%01x, Trig TXOP Sharing: mode1 0x%01x mode2 0x%01x, Restricted TWT 0x%01x SCS Traffic Desc 0x%01x\0".as_ptr()) as *const u8), (((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) & ((1 as u32))), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((1 as i32)) as u32))) & ((1 as u32))), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((2 as i32)) as u32))) & ((1 as u32))), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((3 as i32)) as u32))) & ((1 as u32))), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((4 as i32)) as u32))) & ((1 as u32))), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((5 as i32)) as u32))) & ((1 as u32))));
    __qdf_trace_noop((((54 as i32)) as u32), ((b" Max MPDU len 0x%01x, Max A-MPDU Len Exponent Ext 0x%01x EHT TRS 0x%01x, OP In TXOP Sharing Mode2 0x%01x, Two BQRs 0x%01x, EHT Link Adaptation 0x%01x\0".as_ptr()) as *const u8), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((6 as i32)) as u32))) & ((3 as u32))), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((1 as u32))), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((9 as i32)) as u32))) & ((1 as u32))), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((10 as i32)) as u32))) & ((1 as u32))), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((11 as i32)) as u32))) & ((1 as u32))), (((((*(mac_cap).wrapping_offset(((0 as i32)) as isize))) >> (((12 as i32)) as u32))) & ((3 as u32))));
}

// source line 656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_print_eht_op(mut eht_ops: *mut sDot11fIEeht_op) {
}

// source line 660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_populate_peer_eht_cap(mut peer: *mut peer_assoc_params, mut params: *mut tAddStaParams, mut pdev: *mut wlan_objmgr_pdev) {
    let mut eht_cap: *mut sDot11fIEeht_cap = (((&raw mut (*(params)).eht_config)) as *mut sDot11fIEeht_cap);
    let mut phy_cap: *mut u32 = (((&raw mut (*(peer)).peer_eht_cap_phyinfo)) as *mut u32);
    let mut mac_cap: *mut u32 = (((&raw mut (*(peer)).peer_eht_cap_macinfo)) as *mut u32);
    let mut rates: *mut supported_rates = (core::ptr::null_mut::<core::ffi::c_void>() as *mut supported_rates);
    let mut ch_width: u32 = 0 as u32;
    let mut max_ch_width: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    if (!((*(params)).eht_capable)) {
        return;
    }
    (*(peer)).eht_flag = ((1 as i32)) != 0;
    peer_assoc_params::__bf_set_qos_flag(((peer) as *mut peer_assoc_params), (((1 as i32)) as u32));
    {
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_epcs_pri_access(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_eht_om_ctl(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_triggered_txop_sharing_mode1(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_triggered_txop_sharing_mode2(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_restricted_twt(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_scs_traffic_desc(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((192 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_max_mpdu_len(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((3 as u32)))) << (((6 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((256 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_max_a_mpdu_len_exponent_ext(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((512 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_eht_trs_support(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((9 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1024 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_txop_return_support_txop_share_m2(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((10 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2048 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_two_bqrs_support(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((11 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((12288 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((mac_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_eht_link_adaptation_support(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((3 as u32)))) << (((12 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_support_320mhz_6ghz(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_ru_242tone_wt_20mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_ndp_4x_eht_ltf_3dot2_us_gi(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_partial_bw_mu_mimo(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((32 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_su_beamformer(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((5 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((64 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_su_beamformee(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((6 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((896 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_bfee_ss_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((7 as u32)))) << (((7 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((7168 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_bfee_ss_160mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((7 as u32)))) << (((10 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((57344 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_bfee_ss_320mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((7 as u32)))) << (((13 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((458752 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_num_sounding_dim_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((7 as u32)))) << (((16 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((3670016 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_num_sounding_dim_160mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((7 as u32)))) << (((19 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((29360128 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_num_sounding_dim_320mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((7 as u32)))) << (((22 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((33554432 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_ng_16_su_feedback(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((25 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((67108864 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_ng_16_mu_feedback(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((26 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((134217728 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_cb_sz_4_2_su_feedback(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((27 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((268435456 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_cb_sz_7_5_su_feedback(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((28 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((536870912 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_trig_su_bforming_feedback(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((29 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1073741824 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_trig_mu_bforming_partial_bw_feedback(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((30 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_triggered_cqi_feedback(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((31 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((sDot11fIEeht_cap::__bf_get_partial_bw_dl_mu_mimo(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_psr_based_sr(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_power_boost_factor(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_eht_mu_ppdu_4x_ltf_0_8_us_gi(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((240 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_max_nc(((eht_cap) as *const sDot11fIEeht_cap))) & ((15 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((256 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_non_trig_cqi_feedback(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((8 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((512 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_tx_1024_4096_qam_lt_242_tone_ru(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((9 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1024 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_rx_1024_4096_qam_lt_242_tone_ru(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((10 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2048 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_ppet_present(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((11 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((12288 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_common_nominal_pkt_padding(((eht_cap) as *const sDot11fIEeht_cap))) & ((3 as u32)))) << (((12 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((507904 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_max_num_eht_ltf(((eht_cap) as *const sDot11fIEeht_cap))) & ((31 as u32)))) << (((14 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((7864320 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_mcs_15(((eht_cap) as *const sDot11fIEeht_cap))) & ((15 as u32)))) << (((19 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8388608 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_eht_dup_6ghz(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((23 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16777216 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_op_sta_rx_ndp_wider_bw_20mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((24 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((33554432 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_non_ofdma_ul_mu_mimo_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((25 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((67108864 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_non_ofdma_ul_mu_mimo_160mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((26 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((134217728 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_non_ofdma_ul_mu_mimo_320mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((27 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((268435456 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_mu_bformer_le_80mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((28 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((536870912 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_mu_bformer_160mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((29 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1073741824 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_mu_bformer_320mhz(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((30 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2147483648 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_tb_sounding_feedback_rl(((eht_cap) as *const sDot11fIEeht_cap))) & ((1 as u32)))) << (((31 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((1 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((sDot11fIEeht_cap::__bf_get_rx_1k_qam_in_wider_bw_dl_ofdma(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32))))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((2 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_rx_4k_qam_in_wider_bw_dl_ofdma(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((1 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((4 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_limited_cap_support_20mhz(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((2 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((8 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_triggered_mu_bf_full_bw_fb_and_dl_mumimo(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((3 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    {
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((!((16 as u32))))); *__lp = __nv; __nv };
        { let __lp = (((phy_cap).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((sDot11fIEeht_cap::__bf_get_mru_support_20mhz(((eht_cap) as *const sDot11fIEeht_cap))) as u32)) & ((1 as u32)))) << (((4 as i32)) as u32)))); *__lp = __nv; __nv };
    }
    (*(peer)).peer_eht_mcs_count = (0 as u32);
    rates = (((&raw mut (*(params)).supportedRates)) as *mut supported_rates);
    ch_width = (*(params)).ch_width;
    freq = wlan_get_operation_chan_freq_vdev_id(pdev, (((*(peer)).vdev_id) as u8));
    max_ch_width = wlan_mlme_get_max_curr_bw(pdev, freq, ch_width);
    if ((((ch_width) == ((((2 as i32)) as u32)))) && (((max_ch_width) >= ((((3 as i32)) as u32))))) {
        ch_width = (((3 as i32)) as u32);
    }
    let __kf_sw_s_1: usize = match ((ch_width) as i128) {
        7 => 0,
        3 => 1,
        2 => 2,
        1 => 3,
        0 => 4,
        _ => 5,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            { let __lp = ((&raw mut (*(peer)).peer_eht_mcs_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((supported_rates::__bf_get_bw_320_rx_max_nss_for_mcs_0_to_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((supported_rates::__bf_get_bw_320_tx_max_nss_for_mcs_0_to_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((240 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_320_rx_max_nss_for_mcs_0_to_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((240 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_320_tx_max_nss_for_mcs_0_to_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3840 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_320_rx_max_nss_for_mcs_10_and_11(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3840 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_320_tx_max_nss_for_mcs_10_and_11(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((61440 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_320_rx_max_nss_for_mcs_12_and_13(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((61440 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_320_tx_max_nss_for_mcs_12_and_13(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
        }
        if __kf_sw_s_1 <= 1 {
            { let __lp = ((&raw mut (*(peer)).peer_eht_mcs_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((supported_rates::__bf_get_bw_160_rx_max_nss_for_mcs_0_to_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((supported_rates::__bf_get_bw_160_tx_max_nss_for_mcs_0_to_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((240 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_160_rx_max_nss_for_mcs_0_to_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((240 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_160_tx_max_nss_for_mcs_0_to_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3840 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_160_rx_max_nss_for_mcs_10_and_11(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3840 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_160_rx_max_nss_for_mcs_10_and_11(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((61440 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_160_rx_max_nss_for_mcs_12_and_13(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((61440 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_160_tx_max_nss_for_mcs_12_and_13(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
        }
        if __kf_sw_s_1 <= 3 {
            { let __lp = ((&raw mut (*(peer)).peer_eht_mcs_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((supported_rates::__bf_get_bw_le_80_rx_max_nss_for_mcs_0_to_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((supported_rates::__bf_get_bw_le_80_tx_max_nss_for_mcs_0_to_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((240 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_le_80_rx_max_nss_for_mcs_0_to_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((240 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_le_80_tx_max_nss_for_mcs_0_to_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3840 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_le_80_rx_max_nss_for_mcs_10_and_11(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3840 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_le_80_tx_max_nss_for_mcs_10_and_11(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((61440 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_le_80_rx_max_nss_for_mcs_12_and_13(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((61440 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_le_80_rx_max_nss_for_mcs_12_and_13(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            { let __lp = ((&raw mut (*(peer)).peer_eht_mcs_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((supported_rates::__bf_get_bw_20_rx_max_nss_for_mcs_0_to_7(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((supported_rates::__bf_get_bw_20_tx_max_nss_for_mcs_0_to_7(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((240 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_20_rx_max_nss_for_mcs_8_and_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((240 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_20_tx_max_nss_for_mcs_8_and_9(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3840 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_20_rx_max_nss_for_mcs_10_and_11(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((3840 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_20_tx_max_nss_for_mcs_10_and_11(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((61440 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_rx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_20_rx_max_nss_for_mcs_12_and_13(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            {
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((61440 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(peer)).peer_eht_tx_mcs_set)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((supported_rates::__bf_get_bw_20_tx_max_nss_for_mcs_12_and_13(((rates) as *const supported_rates))) as i32)) & ((15 as i32)))) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            break '__kf_sw_1;
        }
    }
    wma_print_eht_cap(eht_cap);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Peer EHT Capabilities:\0".as_ptr()) as *const u8));
    wma_print_eht_phy_cap(phy_cap);
    wma_print_eht_mac_cap(mac_cap);
}

// source line 878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_set_eht_bss_params(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut eht_info: *mut vdev_mlme_eht_ops_info) {
    if (!(((*(eht_info)).eht_ops) != 0)) {
        return;
    }
}

// source line 885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_eht_capabilities(mut eht_cap: *mut eht_capability) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_get_eht_capabilities\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*(eht_cap)).phy_cap)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(wma_handle)).eht_cap).phy_cap)) as *mut [u32; 3])) as *const core::ffi::c_void), (((3 as i32)) as u32));
    (*(eht_cap)).mac_cap = ((*(wma_handle)).eht_cap).mac_cap;
    return (0 as u32);
}

// source line 900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_peer_assoc_params_bw_320(mut params: *mut peer_assoc_params, mut ch_width: u32) {
    if ((ch_width) == ((((7 as i32)) as u32))) {
        peer_assoc_params::__bf_set_bw_320(((params) as *mut peer_assoc_params), (((1 as i32)) as u32));
    }
}

// source line 907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_eht_txbf_cfg(mut mac: *mut mac_context, mut vdev_id: u8) {
    wma_set_eht_txbf_params(vdev_id, (sDot11fIEeht_cap::__bf_get_su_beamformer((((&raw mut ((*((*(mac)).mlme_cfg)).eht_caps).dot11_eht_cap)) as *const sDot11fIEeht_cap))) != 0, (sDot11fIEeht_cap::__bf_get_su_beamformee((((&raw mut ((*((*(mac)).mlme_cfg)).eht_caps).dot11_eht_cap)) as *const sDot11fIEeht_cap))) != 0, (((((((sDot11fIEeht_cap::__bf_get_mu_bformer_le_80mhz((((&raw mut ((*((*(mac)).mlme_cfg)).eht_caps).dot11_eht_cap)) as *const sDot11fIEeht_cap))) as i32)) != 0) || ((((sDot11fIEeht_cap::__bf_get_mu_bformer_160mhz((((&raw mut ((*((*(mac)).mlme_cfg)).eht_caps).dot11_eht_cap)) as *const sDot11fIEeht_cap))) as i32)) != 0))) || ((((sDot11fIEeht_cap::__bf_get_mu_bformer_320mhz((((&raw mut ((*((*(mac)).mlme_cfg)).eht_caps).dot11_eht_cap)) as *const sDot11fIEeht_cap))) as i32)) != 0)));
}

// source line 917
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_eht_txbf_params(mut vdev_id: u8, mut su_bfer: bool, mut su_bfee: bool, mut mu_bfer: bool) {
    let mut ehtmu_mode: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_eht_txbf_params\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    if su_bfer {
        { let __old = ehtmu_mode; let __nv = (__old & ((!((2 as u32))))); ehtmu_mode = __nv; __nv };
        { let __old = ehtmu_mode; let __nv = (__old | ((2 as u32))); ehtmu_mode = __nv; __nv };
    }
    if su_bfee {
        {
            { let __old = ehtmu_mode; let __nv = (__old & ((!((1 as u32))))); ehtmu_mode = __nv; __nv };
            { let __old = ehtmu_mode; let __nv = (__old | ((1 as u32))); ehtmu_mode = __nv; __nv };
        }
        {
            { let __old = ehtmu_mode; let __nv = (__old & ((!((4 as u32))))); ehtmu_mode = __nv; __nv };
            { let __old = ehtmu_mode; let __nv = (__old | ((4 as u32))); ehtmu_mode = __nv; __nv };
        }
    }
    if mu_bfer {
        { let __old = ehtmu_mode; let __nv = (__old & ((!((8 as u32))))); ehtmu_mode = __nv; __nv };
        { let __old = ehtmu_mode; let __nv = (__old | ((8 as u32))); ehtmu_mode = __nv; __nv };
    }
    {
        { let __old = ehtmu_mode; let __nv = (__old & ((!((16 as u32))))); ehtmu_mode = __nv; __nv };
        { let __old = ehtmu_mode; let __nv = (__old | ((16 as u32))); ehtmu_mode = __nv; __nv };
    }
    {
        { let __old = ehtmu_mode; let __nv = (__old & ((!((32 as u32))))); ehtmu_mode = __nv; __nv };
        { let __old = ehtmu_mode; let __nv = (__old | ((32 as u32))); ehtmu_mode = __nv; __nv };
    }
    status = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((32773 as i32)) as u32), ehtmu_mode);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"set EHTMU_MODE (ehtmu_mode = 0x%x)\0".as_ptr()) as *const u8), ehtmu_mode);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set EHTMU_MODE(status = %d)\0".as_ptr()) as *const u8), ((b"wma_set_eht_txbf_params\0".as_ptr()) as *const u8), status);
    }
}

// source line 947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_bss_rate_flags_eht(mut rate_flags: *mut u32, mut add_bss: *mut bss_params) -> u32 {
    if (!((*(add_bss)).eht_capable)) {
        return (((11 as i32)) as u32);
    }
    { let __lp = (rate_flags) as *mut u32; let __old = *__lp; let __nv = (__old | (wma_get_eht_rate_flags((*(add_bss)).ch_width))); *__lp = __nv; __nv };
    __qdf_trace_noop((((54 as i32)) as u32), ((b"ehe_capable %d rate_flags 0x%x\0".as_ptr()) as *const u8), (((*(add_bss)).eht_capable) as i32), (*(rate_flags)));
    return (0 as u32);
}

// source line 960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_bss_eht_capable(mut add_bss: *mut bss_params) -> bool {
    return (*(add_bss)).eht_capable;
}

// source line 965
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_eht_rate_flags(mut ch_width: u32) -> u32 {
    let mut rate_flags: u32 = (0 as u32);
    if ((ch_width) == ((((7 as i32)) as u32))) {
        { let __old = rate_flags; let __nv = (__old | ((((253952 as i32)) as u32))); rate_flags = __nv; __nv };
    } else {
        if ((((ch_width) == ((((3 as i32)) as u32)))) || (((ch_width) == ((((4 as i32)) as u32))))) {
            { let __old = rate_flags; let __nv = (__old | ((((122880 as i32)) as u32))); rate_flags = __nv; __nv };
        } else {
            if ((ch_width) == ((((2 as i32)) as u32))) {
                { let __old = rate_flags; let __nv = (__old | ((((57344 as i32)) as u32))); rate_flags = __nv; __nv };
            } else {
                if (ch_width) != 0 {
                    { let __old = rate_flags; let __nv = (__old | ((((24576 as i32)) as u32))); rate_flags = __nv; __nv };
                } else {
                    { let __old = rate_flags; let __nv = (__old | ((((8192 as i32)) as u32))); rate_flags = __nv; __nv };
                }
            }
        }
    }
    return rate_flags;
}

// source line 985
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_match_eht_rate(mut raw_rate: u16, mut rate_flags: u32, mut nss: *mut u8, mut dcm: *mut u8, mut guard_interval: *mut u32, mut mcs_rate_flag: *mut u32, mut p_index: *mut u8) -> u16 {
    let mut index: u8 = 0 as u8;
    let mut dcm_index_max: u8 = 0 as u8;
    let mut dcm_index: u8 = 0 as u8;
    let mut match_rate: u16 = 0 as u16;
    let mut nss1_rate: *const u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u16);
    let mut nss2_rate: *const u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u16);
    '__lbl_rate_found: {
        dcm_index_max = (((1 as i32)) as u8);
        match_rate = (0 as u16);
        (*(p_index)) = (0 as u8);
        if (!((((rate_flags) & ((((253952 as i32)) as u32)))) != 0)) {
            return (0 as u16);
        }
        {
            index = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
                if !(((((index) as u64)) < ((14 as u64)))) { break '__kf_loop_1; }
                dcm_index_max = (((if ((((((((((index) as i32)) == ((0 as i32)))) || (((((index) as i32)) == ((1 as i32)))))) || (((((index) as i32)) == ((3 as i32)))))) || (((((index) as i32)) == ((4 as i32))))) { (2 as i32) } else { (1 as i32) })) as u8);
                {
                    dcm_index = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = dcm_index; let __nv = (__old).wrapping_add(1); dcm_index = __nv; __old }; }
                        if !(((((dcm_index) as i32)) < (((dcm_index_max) as i32)))) { break '__kf_loop_2; }
                        if (((rate_flags) & ((((131072 as i32)) as u32)))) != 0 {
                            nss1_rate = (((((((((((&raw const ((*((((&raw const (eht_mcs_nss1))) as *const index_eht_data_rate_type)).wrapping_offset((index) as isize))).supported_eht320_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            nss2_rate = (((((((((((&raw const ((*((((&raw const (eht_mcs_nss2))) as *const index_eht_data_rate_type)).wrapping_offset((index) as isize))).supported_eht320_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            match_rate = wma_mcs_rate_match(raw_rate, ((1 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                            if (match_rate) != 0 {
                                break '__lbl_rate_found;
                            }
                        }
                        if (((rate_flags) & ((((65536 as i32)) as u32)))) != 0 {
                            nss1_rate = (((((((((((&raw const ((*((((&raw const (eht_mcs_nss1))) as *const index_eht_data_rate_type)).wrapping_offset((index) as isize))).supported_eht160_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            nss2_rate = (((((((((((&raw const ((*((((&raw const (eht_mcs_nss2))) as *const index_eht_data_rate_type)).wrapping_offset((index) as isize))).supported_eht160_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            match_rate = wma_mcs_rate_match(raw_rate, ((1 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                            if (match_rate) != 0 {
                                break '__lbl_rate_found;
                            }
                        }
                        if (((rate_flags) & ((((98304 as i32)) as u32)))) != 0 {
                            nss1_rate = (((((((((((&raw const ((*((((&raw const (eht_mcs_nss1))) as *const index_eht_data_rate_type)).wrapping_offset((index) as isize))).supported_eht80_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            nss2_rate = (((((((((((&raw const ((*((((&raw const (eht_mcs_nss2))) as *const index_eht_data_rate_type)).wrapping_offset((index) as isize))).supported_eht80_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            match_rate = wma_mcs_rate_match(raw_rate, ((1 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                            if (match_rate) != 0 {
                                { let __lp = (mcs_rate_flag) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((65536 as i32)))) as u32))); *__lp = __nv; __nv };
                                break '__lbl_rate_found;
                            }
                        }
                        if (((rate_flags) & ((((114688 as i32)) as u32)))) != 0 {
                            nss1_rate = (((((((((((&raw const ((*((((&raw const (eht_mcs_nss1))) as *const index_eht_data_rate_type)).wrapping_offset((index) as isize))).supported_eht40_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            nss2_rate = (((((((((((&raw const ((*((((&raw const (eht_mcs_nss2))) as *const index_eht_data_rate_type)).wrapping_offset((index) as isize))).supported_eht40_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            match_rate = wma_mcs_rate_match(raw_rate, ((1 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                            if (match_rate) != 0 {
                                { let __lp = (mcs_rate_flag) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((98304 as i32)))) as u32))); *__lp = __nv; __nv };
                                break '__lbl_rate_found;
                            }
                        }
                        if (((rate_flags) & ((((122880 as i32)) as u32)))) != 0 {
                            nss1_rate = (((((((((((&raw const ((*((((&raw const (eht_mcs_nss1))) as *const index_eht_data_rate_type)).wrapping_offset((index) as isize))).supported_eht20_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            nss2_rate = (((((((((((&raw const ((*((((&raw const (eht_mcs_nss2))) as *const index_eht_data_rate_type)).wrapping_offset((index) as isize))).supported_eht20_rate)) as *const [u16; 3])).wrapping_offset((dcm_index) as isize))) as *const u16)).wrapping_offset(((0 as i32)) as isize))) as *const u16);
                            match_rate = wma_mcs_rate_match(raw_rate, ((1 as i32)) != 0, nss1_rate, nss2_rate, nss, guard_interval);
                            if (match_rate) != 0 {
                                { let __lp = (mcs_rate_flag) as *mut u32; let __old = *__lp; let __nv = (__old & ((((8192 as i32)) as u32))); *__lp = __nv; __nv };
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

// source line 1090
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_eht_txbf_vdev_params(mut mac: *mut mac_context, mut mode: *mut u32) -> u32 {
    let mut ehtmu_mode: u32 = (0 as u32);
    let mut su_bfer: bool = (sDot11fIEeht_cap::__bf_get_su_beamformer((((&raw mut ((*((*(mac)).mlme_cfg)).eht_caps).dot11_eht_cap)) as *const sDot11fIEeht_cap))) != 0;
    let mut su_bfee: bool = (sDot11fIEeht_cap::__bf_get_su_beamformee((((&raw mut ((*((*(mac)).mlme_cfg)).eht_caps).dot11_eht_cap)) as *const sDot11fIEeht_cap))) != 0;
    let mut mu_bfer: bool = (((((((sDot11fIEeht_cap::__bf_get_mu_bformer_le_80mhz((((&raw mut ((*((*(mac)).mlme_cfg)).eht_caps).dot11_eht_cap)) as *const sDot11fIEeht_cap))) as i32)) != 0) || ((((sDot11fIEeht_cap::__bf_get_mu_bformer_160mhz((((&raw mut ((*((*(mac)).mlme_cfg)).eht_caps).dot11_eht_cap)) as *const sDot11fIEeht_cap))) as i32)) != 0))) || ((((sDot11fIEeht_cap::__bf_get_mu_bformer_320mhz((((&raw mut ((*((*(mac)).mlme_cfg)).eht_caps).dot11_eht_cap)) as *const sDot11fIEeht_cap))) as i32)) != 0));
    if su_bfer {
        { let __old = ehtmu_mode; let __nv = (__old & ((!((2 as u32))))); ehtmu_mode = __nv; __nv };
        { let __old = ehtmu_mode; let __nv = (__old | ((2 as u32))); ehtmu_mode = __nv; __nv };
    }
    if su_bfee {
        {
            { let __old = ehtmu_mode; let __nv = (__old & ((!((1 as u32))))); ehtmu_mode = __nv; __nv };
            { let __old = ehtmu_mode; let __nv = (__old | ((1 as u32))); ehtmu_mode = __nv; __nv };
        }
        {
            { let __old = ehtmu_mode; let __nv = (__old & ((!((4 as u32))))); ehtmu_mode = __nv; __nv };
            { let __old = ehtmu_mode; let __nv = (__old | ((4 as u32))); ehtmu_mode = __nv; __nv };
        }
    }
    if mu_bfer {
        { let __old = ehtmu_mode; let __nv = (__old & ((!((8 as u32))))); ehtmu_mode = __nv; __nv };
        { let __old = ehtmu_mode; let __nv = (__old | ((8 as u32))); ehtmu_mode = __nv; __nv };
    }
    {
        { let __old = ehtmu_mode; let __nv = (__old & ((!((16 as u32))))); ehtmu_mode = __nv; __nv };
        { let __old = ehtmu_mode; let __nv = (__old | ((16 as u32))); ehtmu_mode = __nv; __nv };
    }
    {
        { let __old = ehtmu_mode; let __nv = (__old & ((!((32 as u32))))); ehtmu_mode = __nv; __nv };
        { let __old = ehtmu_mode; let __nv = (__old | ((32 as u32))); ehtmu_mode = __nv; __nv };
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"set EHTMU_MODE (ehtmu_mode = 0x%x)\0".as_ptr()) as *const u8), ehtmu_mode);
    (*(mode)) = ehtmu_mode;
    return (0 as u32);
}

// source line 1119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_set_listen_interval(mut vdev_id: u8, mut val: u8) {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_vdev_set_listen_interval\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut status: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma handle is null\0".as_ptr()) as *const u8), ((b"wma_vdev_set_listen_interval\0".as_ptr()) as *const u8));
        return;
    }
    status = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((4 as i32)) as u32), ((val) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set Listen interval for vdev: %d\0".as_ptr()) as *const u8), ((b"wma_vdev_set_listen_interval\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
}

